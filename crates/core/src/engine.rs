//! The job queue: runs FFmpeg, reports progress, and makes sure the result
//! fits.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::sync::{mpsc, oneshot, watch, Notify};

use crate::command::{self, EncodeArgs, Lead, Pass};
use crate::cut::{self, Cut};
use crate::encoders::{self, Encoder};
use crate::error::{Error, IoContext, Result};
use crate::ffmpeg::Tools;
use crate::hardware::{self, Report};
use crate::history::{self, Entry, History};
use crate::job::{EncodeOptions, JobEvent, JobId, JobResult, JobSpec, Origin, Phase, Stopped, Track, Trim};
use crate::output;
use crate::plan::{self, lower_bitrate, Plan, SIZE_RETRIES};
use crate::probe::{self, Held, MediaInfo};
use crate::progress::{Eta, Reader};
use crate::settings::{patiently, SettingsStore};

/// Receives everything the engine has to say. The desktop shell forwards
/// these to the window; tests collect them.
pub trait EventSink: Send + Sync + 'static {
    fn emit(&self, event: JobEvent);
}

impl<F: Fn(JobEvent) + Send + Sync + 'static> EventSink for F {
    fn emit(&self, event: JobEvent) {
        self(event)
    }
}

/// Lets a fixed number of jobs run at once, first come first served.
struct Gate {
    state: Mutex<GateState>,
    changed: Notify,
}

#[derive(Default)]
struct GateState {
    running: usize,
    waiting: VecDeque<u64>,
    next_ticket: u64,
}

struct Permit<'a>(&'a Gate);

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        self.0.state.lock().expect("gate lock").running -= 1;
        self.0.changed.notify_waiters();
    }
}

impl Gate {
    /// Takes a place in line. Called when a job is submitted, so jobs run in
    /// the order they were handed over rather than the order their tasks
    /// happen to be scheduled.
    fn line_up(&self) -> u64 {
        let mut state = self.state.lock().expect("gate lock");
        state.next_ticket += 1;
        let ticket = state.next_ticket;
        state.waiting.push_back(ticket);
        ticket
    }

    async fn enter(
        &self,
        ticket: u64,
        limit: impl Fn() -> usize,
        cancel: &mut watch::Receiver<bool>,
    ) -> Result<Permit<'_>> {
        loop {
            let changed = self.changed.notified();
            tokio::pin!(changed);
            // Register before checking, so a release in between is not missed.
            changed.as_mut().enable();
            {
                let mut state = self.state.lock().expect("gate lock");
                if state.waiting.front() == Some(&ticket) && state.running < limit().max(1) {
                    state.waiting.pop_front();
                    state.running += 1;
                    drop(state);
                    // Let the next in line check too, in case there is room.
                    self.changed.notify_waiters();
                    return Ok(Permit(self));
                }
            }
            tokio::select! {
                _ = &mut changed => {}
                _ = canceled(cancel) => {
                    self.state.lock().expect("gate lock").waiting.retain(|t| *t != ticket);
                    self.changed.notify_waiters();
                    return Err(Error::Canceled);
                }
            }
        }
    }
}

/// Resolves once the job has been canceled.
async fn canceled(cancel: &mut watch::Receiver<bool>) {
    loop {
        if *cancel.borrow() {
            return;
        }
        if cancel.changed().await.is_err() {
            // The sender is gone; nobody can cancel any more.
            std::future::pending::<()>().await;
        }
    }
}

/// Moves a file to the system's bin. The one way an original ever goes.
type Bin = Box<dyn Fn(&Path) -> std::io::Result<()> + Send + Sync>;

/// Why a waiter got no result.
#[derive(Clone, Debug, thiserror::Error)]
#[error("{message}")]
pub struct Failure {
    /// What the window shows, or [`CANCELED`].
    pub message: String,
    /// The same video can work later (`advice::passes`).
    pub passes: bool,
}

type Outcome = std::result::Result<JobResult, Failure>;
type Waiter = oneshot::Sender<Outcome>;

struct Inner {
    settings: Arc<SettingsStore>,
    history: Arc<History>,
    sink: Arc<dyn EventSink>,
    bundled: Vec<PathBuf>,
    work_dir: PathBuf,
    tools: RwLock<Option<Tools>>,
    report: tokio::sync::Mutex<Option<Arc<Report>>>,
    /// Queued and running jobs: who asked for each, and how to stop it.
    jobs: Mutex<HashMap<JobId, (Origin, watch::Sender<bool>)>>,
    gate: Gate,
    bin: Bin,
}

/// The engine. Cheap to clone; all clones share one queue.
#[derive(Clone)]
pub struct Engine {
    inner: Arc<Inner>,
}

impl Engine {
    /// * `data_dir` holds `settings.json` and `history.json`.
    /// * `work_dir` is scratch space for two-pass statistics.
    /// * `bundled` lists folders that may hold an FFmpeg shipped with the app.
    pub fn new(data_dir: &Path, work_dir: &Path, bundled: Vec<PathBuf>, sink: Arc<dyn EventSink>) -> Engine {
        let bin = |file: &Path| trash::delete(file).map_err(std::io::Error::other);
        Engine::with_bin(data_dir, work_dir, bundled, sink, Box::new(bin))
    }

    /// [`Engine::new`] with the bin given, so tests can use a fake one.
    #[doc(hidden)]
    pub fn with_bin(
        data_dir: &Path,
        work_dir: &Path,
        bundled: Vec<PathBuf>,
        sink: Arc<dyn EventSink>,
        bin: Bin,
    ) -> Engine {
        let settings = Arc::new(SettingsStore::open(data_dir.join("settings.json")));
        let history = Arc::new(History::open(data_dir.join("history.json")));
        let _ = history.prune(settings.get().history_keep_days);
        Engine {
            inner: Arc::new(Inner {
                settings,
                history,
                sink,
                bundled,
                work_dir: work_dir.to_path_buf(),
                tools: RwLock::new(None),
                report: tokio::sync::Mutex::new(None),
                jobs: Mutex::new(HashMap::new()),
                gate: Gate { state: Mutex::new(GateState::default()), changed: Notify::new() },
                bin,
            }),
        }
    }

    pub(crate) fn to_bin(&self, file: &Path) -> std::io::Result<()> {
        (self.inner.bin)(file)
    }

    pub fn settings(&self) -> &Arc<SettingsStore> {
        &self.inner.settings
    }

    pub fn history(&self) -> &Arc<History> {
        &self.inner.history
    }

    /// Renames a finished file to what was typed, keeping its extension,
    /// and points its history entry at the new name.
    pub fn rename_result(&self, path: &Path, typed: &str) -> Result<PathBuf> {
        let renamed = output::rename(path, typed)?;
        if let Err(e) = self.inner.history.retarget(path, &renamed) {
            log::warn!("could not update history: {e}");
        }
        Ok(renamed)
    }

    /// Where a cut of a finished result may start: its keyframes, or none
    /// when it can start anywhere (MP4, through an edit list; see [`cut`]).
    pub async fn keyframes(&self, path: &Path) -> Result<Vec<f64>> {
        if cut::starts_anywhere(path) {
            return Ok(Vec::new());
        }
        cut::keyframes(&self.tools()?, path).await
    }

    /// Cuts a finished result to `start..end` (seconds into it) by copying
    /// its packets. In Matroska the start moves back to a keyframe. The cut takes the
    /// result's name and the uncut file goes to the bin; if the bin refuses,
    /// both stay. The history entry follows the cut.
    pub async fn cut_result(&self, path: &Path, start: f64, end: f64) -> Result<Cut> {
        self.cut_result_with(path, start, end, |file| self.to_bin(file)).await
    }

    /// [`Engine::cut_result`] with the bin given, so tests can use a fake one.
    #[doc(hidden)]
    pub async fn cut_result_with(
        &self,
        path: &Path,
        start: f64,
        end: f64,
        to_bin: impl Fn(&Path) -> std::io::Result<()>,
    ) -> Result<Cut> {
        let tools = self.tools()?;
        let info = probe::probe(&tools, path).await?;
        let keys = if info.has_video && !cut::starts_anywhere(path) {
            cut::keyframes(&tools, path).await?
        } else {
            Vec::new()
        };
        let (start, end) = cut::window(&keys, start, end, info.duration)?;

        let dir = path.parent().ok_or_else(|| Error::Invalid(format!("{} has no folder", path.display())))?;
        let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let extension = path.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
        let id = uuid::Uuid::new_v4().to_string();
        let partial = output::partial_path(dir, &stem, &id, &extension);
        let _cleanup = Cleanup::begin(&partial, self.inner.work_dir.join(&id))?;
        cut::copy(&tools, path, start, end, &partial).await?;

        let size_bytes = std::fs::metadata(&partial).ctx("could not read the cut file")?.len();
        let duration = probe::probe(&tools, &partial).await.map(|i| i.duration).unwrap_or(end - start);
        let placed = output::place(&partial, dir, &stem, &extension, Some(path), to_bin)?;
        let note = (!placed.replaced).then(|| {
            format!(
                "The uncut file could not go to the {}, so both were kept.",
                if cfg!(windows) { "Recycle Bin" } else { "bin" }
            )
        });
        let cut = Cut { output: placed.path, size_bytes, duration, start, note };
        if let Err(e) = self.inner.history.cut(path, &cut) {
            log::warn!("could not update history: {e}");
        }
        Ok(cut)
    }

    /// FFmpeg and FFprobe, located once and remembered.
    pub fn tools(&self) -> Result<Tools> {
        if let Some(tools) = self.inner.tools.read().expect("tools lock").clone() {
            return Ok(tools);
        }
        let folder = self.inner.settings.get().ffmpeg_folder;
        let tools = Tools::locate(folder.as_deref(), &self.inner.bundled)?;
        *self.inner.tools.write().expect("tools lock") = Some(tools.clone());
        Ok(tools)
    }

    /// Forgets the located FFmpeg and the encoder tests. Call after the
    /// FFmpeg folder setting changes.
    pub async fn forget_tools(&self) {
        *self.inner.tools.write().expect("tools lock") = None;
        *self.inner.report.lock().await = None;
    }

    /// Wakes queued jobs so they notice a changed parallel-jobs setting.
    pub fn settings_changed(&self) {
        self.inner.gate.changed.notify_waiters();
    }

    /// Which encoders work here. The first call runs the tests; later calls
    /// return the remembered answer unless `refresh` is set.
    pub async fn hardware(&self, refresh: bool) -> Result<Arc<Report>> {
        let mut slot = self.inner.report.lock().await;
        if let (Some(report), false) = (slot.as_ref(), refresh) {
            return Ok(report.clone());
        }
        let tools = self.tools()?;
        let (report, answered) = hardware::detect(&tools).await;
        let report = Arc::new(report);
        // An FFmpeg that didn't answer makes encoders or the HDR filters look
        // missing; that is not worth remembering, so an older report stays, or
        // the next call asks again.
        if answered {
            *slot = Some(report.clone());
        }
        Ok(report)
    }

    /// What a job would do, without doing it: the plan as the encoder the job
    /// would pick carries it out. Never waits for the encoder test; while that
    /// runs the plan is the one every encoder starts from, and the window asks
    /// again once it has the report.
    pub fn estimate(&self, info: &MediaInfo, trim: Option<Trim>, options: &EncodeOptions) -> Result<Plan> {
        let planned = plan::plan(info, trim, options)?;
        let Some(report) = self.inner.report.try_lock().ok().and_then(|slot| slot.clone()) else { return Ok(planned) };
        let disabled = self.inner.settings.get().disabled_encoders.into_iter().collect();
        Ok(match choose_encoder(&report, options, &disabled) {
            Ok((encoder, _)) => planned.for_encoder(encoder, info),
            Err(_) => planned, // The job itself says why.
        })
    }

    pub async fn probe(&self, path: &Path) -> Result<MediaInfo> {
        probe::probe(&self.tools()?, path).await
    }

    /// Number of jobs queued or running.
    pub fn active(&self) -> usize {
        self.inner.jobs.lock().expect("jobs lock").len()
    }

    /// Number of jobs the user asked for, queued or running; the watch's are
    /// left out. Closing to the tray asks only about these (plan 7).
    pub fn active_manual(&self) -> usize {
        self.inner.jobs.lock().expect("jobs lock").values().filter(|(origin, _)| *origin == Origin::Manual).count()
    }

    /// Adds a job to the queue and returns its id straight away.
    pub fn submit(&self, spec: JobSpec) -> JobId {
        self.start(spec, None)
    }

    /// Adds a job and also returns a receiver for its outcome.
    pub fn submit_and_wait(&self, spec: JobSpec) -> (JobId, oneshot::Receiver<Outcome>) {
        let (tx, rx) = oneshot::channel();
        (self.start(spec, Some(tx)), rx)
    }

    fn start(&self, spec: JobSpec, waiter: Option<Waiter>) -> JobId {
        let id: JobId = uuid::Uuid::new_v4().simple().to_string();
        let (cancel_tx, cancel_rx) = watch::channel(false);
        self.inner.jobs.lock().expect("jobs lock").insert(id.clone(), (spec.origin, cancel_tx));
        self.inner.sink.emit(JobEvent::Queued { id: id.clone(), input: spec.input.clone(), origin: spec.origin });

        let ticket = self.inner.gate.line_up();
        let engine = self.clone();
        let job_id = id.clone();
        tokio::spawn(async move {
            let outcome = engine.run(&job_id, &spec, ticket, cancel_rx).await;
            engine.inner.jobs.lock().expect("jobs lock").remove(&job_id);
            let reply = match outcome {
                Ok(result) => {
                    engine.record(&job_id, &spec, &result);
                    engine.inner.sink.emit(JobEvent::Done { id: job_id, result: result.clone() });
                    Ok(result)
                }
                Err(Error::Canceled) => {
                    engine.inner.sink.emit(JobEvent::Canceled { id: job_id });
                    Err(Failure { message: CANCELED.to_string(), passes: true })
                }
                Err(error) => {
                    let out_dir = match &spec.output_dir {
                        Some(dir) => dir.clone(),
                        None => spec.input.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from(".")),
                    };
                    let at = crate::advice::Situation { input: &spec.input, out_dir: &out_dir };
                    let failure = Failure {
                        message: crate::advice::explain(&error, &at),
                        passes: crate::advice::passes(&error, &at),
                    };
                    engine.inner.sink.emit(JobEvent::Failed { id: job_id, error: failure.message.clone() });
                    Err(failure)
                }
            };
            if let Some(waiter) = waiter {
                let _ = waiter.send(reply);
            }
        });
        id
    }

    /// Stops a job, queued or running. Its partial output is removed.
    pub fn cancel(&self, id: &str) -> bool {
        match self.inner.jobs.lock().expect("jobs lock").get(id) {
            Some((_, cancel)) => cancel.send(true).is_ok(),
            None => false,
        }
    }

    pub fn cancel_all(&self) {
        for (_, cancel) in self.inner.jobs.lock().expect("jobs lock").values() {
            let _ = cancel.send(true);
        }
    }

    /// Cancels every job and waits until each has stopped and removed its
    /// partial file (a job leaves `active` only after its `Cleanup` ran),
    /// for at most `patience`. Quitting and updating call it, so no
    /// `.part.` file is left beside the user's videos. Says whether all stopped.
    pub async fn stop_all(&self, patience: std::time::Duration) -> bool {
        let deadline = Instant::now() + patience;
        loop {
            // Again on every look: the watch may start a job meanwhile.
            self.cancel_all();
            let left = self.active();
            if left == 0 {
                return true;
            }
            if Instant::now() >= deadline {
                log::warn!("{left} job(s) still stopping after {} s; a partial file may be left", patience.as_secs());
                return false;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    }

    fn record(&self, id: &str, spec: &JobSpec, result: &JobResult) {
        let settings = self.inner.settings.get();
        if !settings.history_enabled {
            return;
        }
        let entry = Entry {
            id: id.to_string(),
            finished_at: history::now(),
            input: spec.input.clone(),
            trimmed: spec.trim.is_some(),
            origin: spec.origin,
            result: result.clone(),
        };
        if let Err(e) = self.inner.history.add(entry) {
            log::warn!("could not save history: {e}");
        }
    }

    fn parallel_limit(&self) -> usize {
        match self.inner.settings.get().parallel_jobs {
            0 => {
                let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
                (cores / 8).clamp(1, 3)
            }
            n => n as usize,
        }
    }

    fn log(&self, id: &str, line: impl Into<String>) {
        self.inner.sink.emit(JobEvent::Log { id: id.to_string(), line: line.into() });
    }

    async fn run(&self, id: &str, spec: &JobSpec, ticket: u64, mut cancel: watch::Receiver<bool>) -> Result<JobResult> {
        let _permit = self.inner.gate.enter(ticket, || self.parallel_limit(), &mut cancel).await?;
        let started = Instant::now();
        let sink = &self.inner.sink;
        let tools = self.tools()?;

        sink.emit(JobEvent::Progress {
            id: id.to_string(),
            phase: Phase::Analyzing,
            percent: 0.0,
            speed: None,
            eta_seconds: None,
            out_bytes: 0,
        });
        let input = absolute(&spec.input)?;
        let info = probe::probe(&tools, &input).await?;
        let planned = plan::plan(&info, spec.trim, &spec.options)?;
        for note in &planned.notes {
            self.log(id, note.clone());
        }

        // Pick the encoder.
        let report = self.hardware(false).await?;
        let disabled: HashSet<String> = self.inner.settings.get().disabled_encoders.into_iter().collect();
        let (mut encoder, mut fell_back_from) = if spec.options.audio_only {
            (encoders::find("libx264").expect("catalog"), None)
        } else {
            let choice = choose_encoder(&report, &spec.options, &disabled)?;
            if let Some((from, reason)) = &choice.1 {
                sink.emit(JobEvent::Fallback {
                    id: id.to_string(),
                    from: from.clone(),
                    to: choice.0.name.to_string(),
                    reason: reason.clone(),
                });
            }
            (choice.0, choice.1.map(|(from, _)| from))
        };

        // The plan the window shows. From here on its picture is what counts: a step down
        // replaces it (`plan::smaller`), and each encoder's bitrate comes from `start_at`.
        let mut plan = planned.for_encoder(encoder, &info);

        // Where things go.
        let extension = command::extension(&plan, &spec.options);
        let out_dir = match &spec.output_dir {
            Some(dir) => absolute(dir)?,
            None => input.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from(".")),
        };
        std::fs::create_dir_all(&out_dir).ctx(format!("could not create {}", out_dir.display()))?;
        let stem = input.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "video".into());
        let partial = output::partial_path(&out_dir, &stem, id, extension);
        let scratch = self.inner.work_dir.join(id);
        let _cleanup = Cleanup::begin(&partial, scratch.clone())?;

        sink.emit(JobEvent::Started {
            id: id.to_string(),
            encoder: if spec.options.audio_only {
                plan.audio.map(|a| a.encoder()).unwrap_or("aac").to_string()
            } else {
                encoder.name.to_string()
            },
            hardware: !spec.options.audio_only && encoder.family.is_hardware(),
            video_kbps: plan.video_kbps,
            width: plan.width,
            height: plan.height,
        });

        // HDR becomes ordinary colour, or the result plays grey in Discord.
        let tone_map = info.hdr.is_some() && report.tone_map && !spec.options.audio_only;
        if let (Some(hdr), false) = (info.hdr, spec.options.audio_only) {
            self.log(
                id,
                if tone_map {
                    format!("The source is {}: converted to ordinary colour (SDR) so it doesn't look grey.", hdr.label())
                } else {
                    format!(
                        "The source is {}, but this FFmpeg has no zscale filter, so the result may look grey. A full FFmpeg build fixes this.",
                        hdr.label()
                    )
                },
            );
        }
        // What an encoder's tries start from (`plan::first_try`).
        let start_at = |encoder: Encoder| {
            let shown = planned.for_encoder(encoder, &info).video_kbps;
            if shown < planned.video_kbps {
                self.log(id, format!("The source needs no more than {shown} kbps here, so it doesn't fill the size."));
            }
            plan::first_try(&planned, encoder, &info, command::uses_two_passes(encoder, &spec.options))
        };
        // Only automatic resolution steps down, never under its smallest: Original and a
        // fixed size promise the picture they name.
        let step_floor = spec.options.auto_resolution.then_some(spec.options.min_auto_height);
        let mut video_kbps = start_at(encoder);
        let mut stepped_down = false;
        let mut hardware_decode = spec.options.hardware_decode;
        let mut attempts = 0u32;
        let mut size_retries = 0u32;
        let mut previous_size: Option<u64> = None;
        let mut cq_pending = spec.options.cq.filter(|_| planned.target_bytes.is_some() && !spec.options.audio_only);
        let lead = match info.mpeg_clock.filter(|_| plan.trimmed && plan.start > 0.0) {
            // Sound needs no keyframe, only the clock.
            Some(clock) if spec.options.audio_only => Some(Lead { seconds: plan.start.min(0.5), clock }),
            Some(clock) => tokio::select! {
                lead = probe::lead(&tools, &input, plan.start) => lead.or(Some(Lead { seconds: plan.start, clock })),
                _ = canceled(&mut cancel) => return Err(Error::Canceled),
            },
            None => None,
        };
        let (size, reached, result_cq) = loop {
            attempts += 1;
            let cq = cq_pending.filter(|_| command::supports_cq(encoder));
            if cq_pending.is_some() && cq.is_none() {
                self.log(
                    id,
                    format!("{} has no confirmed constant-quality mode; using normal size fitting.", encoder.name),
                );
                cq_pending = None;
            }
            if let Some(quality) = cq {
                self.log(
                    id,
                    format!("Trying constant quality (CQ {quality}) first; normal size fitting is the fallback."),
                );
            }
            let passes: &[Pass] =
                if cq.is_none() && !spec.options.audio_only && command::uses_two_passes(encoder, &spec.options) {
                    &[Pass::First, Pass::Second]
                } else {
                    &[Pass::Single]
                };
            // CQ has no bitrate to hold its size near the target. Stop at the
            // target, or at the lower expected size when the source cap applied.
            let cq_source_capped = cq.is_some() && plan.video_kbps < planned.video_kbps;
            let cq_ceiling = cq.and_then(|_| {
                plan.target_bytes.map(|target| if cq_source_capped { plan.expected_bytes.min(target) } else { target })
            });
            let mut failure = None;
            let mut reached = 0.0;
            let mut observed_bytes = 0;
            let mut ceiling_exceeded = false;
            for (index, pass) in passes.iter().enumerate() {
                let args = command::build(&EncodeArgs {
                    input: &input,
                    output: &partial,
                    info: &info,
                    plan: &plan,
                    options: &spec.options,
                    encoder,
                    device: report.device(encoder.name),
                    video_kbps,
                    cq,
                    hardware_decode,
                    lead,
                    pass: *pass,
                    tone_map,
                });
                self.log(id, command::display(&tools.ffmpeg, &args));
                let span = Span {
                    phase: if *pass == Pass::First { Phase::Analysis } else { Phase::Encoding },
                    from: index as f64 / passes.len() as f64 * 100.0,
                    to: (index + 1) as f64 / passes.len() as f64 * 100.0,
                };
                match self
                    .run_ffmpeg(id, &tools, args, &scratch, &plan, span, cq_ceiling, spec.origin, &mut cancel)
                    .await
                {
                    Ok(outcome) => {
                        reached = outcome.reached;
                        observed_bytes = observed_bytes.max(outcome.observed_bytes);
                        ceiling_exceeded |= outcome.ceiling_exceeded;
                        if outcome.ceiling_exceeded {
                            break;
                        }
                    }
                    Err(Error::Canceled) => return Err(Error::Canceled),
                    Err(e) => {
                        failure = Some(e);
                        break;
                    }
                }
            }

            if let Some(error) = failure {
                attempts -= 1;
                let _ = std::fs::remove_file(&partial);
                if crate::advice::not_the_encoders(
                    &error,
                    &crate::advice::Situation { input: &input, out_dir: &out_dir },
                ) {
                    return Err(error);
                }
                if cq.is_some() {
                    cq_pending = None;
                    video_kbps = start_at(encoder);
                    size_retries = 0;
                    previous_size = None;
                    self.log(id, format!("Constant-quality encoding failed ({error}). Trying normal size fitting."));
                    continue;
                }
                if hardware_decode {
                    hardware_decode = false;
                    self.log(id, format!("Hardware decoding failed ({error}). Decoding on the CPU instead."));
                    continue;
                }
                let cpu = report.cpu(encoder.codec).filter(|cpu| cpu.name != encoder.name);
                match cpu {
                    Some(cpu) if encoder.family.is_hardware() && !spec.options.audio_only => {
                        sink.emit(JobEvent::Fallback {
                            id: id.to_string(),
                            from: encoder.name.to_string(),
                            to: cpu.name.to_string(),
                            reason: error.to_string(),
                        });
                        fell_back_from.get_or_insert_with(|| encoder.name.to_string());
                        // After a step down the CPU starts over at the planned picture, as on a floor.
                        if stepped_down {
                            plan = planned.for_encoder(cpu, &info);
                            size_retries = 0;
                            previous_size = None;
                        }
                        if size_retries == 0 {
                            video_kbps = start_at(cpu);
                        }
                        encoder = cpu;
                        continue;
                    }
                    _ => return Err(error),
                }
            }

            let size = std::fs::metadata(&partial).map(|m| m.len()).unwrap_or(0);
            if size == 0 && !ceiling_exceeded {
                if cq.is_some() {
                    cq_pending = None;
                    video_kbps = start_at(encoder);
                    size_retries = 0;
                    previous_size = None;
                    self.log(id, "Constant-quality encoding wrote no output. Trying normal size fitting.");
                    continue;
                }
                return Err(Error::Encode("FFmpeg finished but wrote no output".into()));
            }
            let Some(target) = plan.target_bytes else { break (size, reached, cq.is_some()) };
            if let Some(ceiling) = cq_ceiling.filter(|limit| ceiling_exceeded || size > *limit) {
                // A stopped attempt is a miss even if the partial file's metadata
                // has not caught up with FFmpeg's last progress tick.
                let measured = if ceiling_exceeded { size.max(observed_bytes) } else { size };
                let target_over_percent = (measured as f64 / target as f64 - 1.0) * 100.0;
                // Windows can keep a killed FFmpeg's output locked for a moment, and the
                // fallback writes to the same path. The wait sleeps, so it gets its own thread.
                let stopped = partial.clone();
                let _ = tokio::task::spawn_blocking(move || patiently(|| std::fs::remove_file(&stopped))).await;
                cq_pending = None;
                video_kbps = start_at(encoder);
                size_retries = 0;
                previous_size = None;
                if ceiling_exceeded {
                    self.log(
                        id,
                        format!("Constant-quality attempt exceeded its {ceiling}-byte ceiling, so FFmpeg was stopped."),
                    );
                }
                if cq_source_capped {
                    self.log(
                        id,
                        format!(
                            "Constant-quality result was larger than the source needs ({measured} bytes against a {ceiling}-byte ceiling). Trying normal size fitting."
                        ),
                    );
                } else {
                    let over_percent = (measured as f64 / ceiling as f64 - 1.0) * 100.0;
                    self.log(
                        id,
                        format!(
                            "Constant-quality result was {over_percent:.1}% over the limit. Trying normal size fitting."
                        ),
                    );
                }
                sink.emit(JobEvent::Retry {
                    id: id.to_string(),
                    attempt: attempts,
                    over_percent: target_over_percent.max(0.0),
                    video_kbps,
                });
                continue;
            }
            if size <= target || spec.options.audio_only {
                break (size, reached, cq.is_some());
            }
            let over_percent = (size as f64 / target as f64 - 1.0) * 100.0;
            let _ = std::fs::remove_file(&partial);
            let attempt = Attempt {
                hardware: encoder.family.is_hardware(),
                size_retries,
                video_kbps,
                size,
                previous_size,
                target,
                duration: plan.duration,
                can_step_down: !stepped_down && step_floor.and_then(|floor| plan::smaller(&plan, floor)).is_some(),
            };
            match when_over(&attempt) {
                Over::Retry(lower) => {
                    size_retries += 1;
                    video_kbps = lower;
                    previous_size = Some(size);
                    sink.emit(JobEvent::Retry { id: id.to_string(), attempt: size_retries, over_percent, video_kbps });
                }
                Over::StepDown => {
                    let from = (plan.width, plan.height);
                    plan = step_floor
                        .and_then(|floor| plan::smaller(&plan, floor))
                        .expect("can_step_down said there is a smaller picture");
                    self.log(
                        id,
                        format!(
                            "{} could not get under the limit at {}×{} ({over_percent:.1}% over). Trying {}×{} on the same encoder before the CPU.",
                            encoder.name, from.0, from.1, plan.width, plan.height
                        ),
                    );
                    stepped_down = true;
                    // The bitrate the floored try had: on NVENC the smaller picture reached it.
                    size_retries = 0;
                    previous_size = None;
                    sink.emit(JobEvent::Retry { id: id.to_string(), attempt: attempts, over_percent, video_kbps });
                }
                Over::UseCpu => {
                    // Hardware encoders have a bitrate floor (h264_nvenc will
                    // not go much under 600 kbps at 720p30) and drift over
                    // their target; the CPU encoders hit it.
                    let Some(cpu) = report.cpu(encoder.codec).filter(|cpu| cpu.name != encoder.name) else {
                        return Err(over_limit(over_percent, attempts));
                    };
                    let reason = format!("{} could not get under the limit ({over_percent:.1}% over)", encoder.name);
                    self.log(id, format!("{reason}. Encoding on the CPU instead."));
                    sink.emit(JobEvent::Fallback {
                        id: id.to_string(),
                        from: encoder.name.to_string(),
                        to: cpu.name.to_string(),
                        reason,
                    });
                    fell_back_from.get_or_insert_with(|| encoder.name.to_string());
                    encoder = cpu;
                    // The CPU hits low targets, so it encodes the planned picture.
                    plan = planned.for_encoder(encoder, &info);
                    video_kbps = start_at(encoder);
                    size_retries = 0;
                    previous_size = None;
                }
                Over::GiveUp => return Err(over_limit(over_percent, attempts)),
            }
        };

        // FFmpeg reports success on a source that gives out early (a copy or a download that
        // stopped, a picture that dies under its sound).
        let Measured { reached, lost, stopped } = tokio::select! {
            measured = measure(&tools, &input, &partial, &info, &plan, &spec.options, reached) => measured,
            _ = canceled(&mut cancel) => return Err(Error::Canceled),
        };
        if reached <= 0.0 {
            return Err(Error::Unreadable(input, "nothing in the part to compress could be read".into()));
        }
        let short_of = lost.then_some(plan.duration);
        if short_of.is_some() {
            let planned = plan.duration;
            let what = match stopped {
                Some(Stopped { track: Track::Picture, at }) => {
                    format!("The picture stops early: it has {at:.1} s of {planned:.1} s")
                }
                Some(Stopped { track: Track::Sound, at }) => {
                    format!("The sound stops early: it has {at:.1} s of {planned:.1} s")
                }
                None if clearly_short(reached, planned) => {
                    format!("The result ends early: it has {reached:.1} s of {planned:.1} s")
                }
                None => "The source has no new picture where the trim begins, so the result may begin with a later one"
                    .into(),
            };
            self.log(id, format!("{what}. The original is kept."));
        }
        let replace = spec.replace_original && short_of.is_none();

        // Publish under the final name.
        sink.emit(JobEvent::Progress {
            id: id.to_string(),
            phase: Phase::Finalizing,
            percent: 100.0,
            speed: None,
            eta_seconds: Some(0.0),
            out_bytes: size,
        });
        // A typed name wins; replacing keeps the original's name; else name-20mb.
        let default_stem = if replace { stem.clone() } else { output_stem(&stem, &plan, &spec.options) };
        let final_stem =
            spec.output_name.as_deref().and_then(|typed| output::clean_name(typed, extension)).unwrap_or(default_stem);
        let original = replace.then_some(input.as_path());
        let placed = output::place(&partial, &out_dir, &final_stem, extension, original, |file| self.to_bin(file))?;
        if let Some(note) = &placed.note {
            self.log(id, note.clone());
        }
        let output = placed.path;
        // CQ has no requested bitrate to report; use the finished file's
        // average, subtracting the planned audio rate. Container overhead is
        // included, so this is an approximation rather than a probe result.
        let result_video_kbps = if result_cq {
            let duration = if short_of.is_some() { reached } else { plan.duration };
            (size as f64 * 8.0 / 1000.0 / duration.max(0.1) - f64::from(plan.audio_kbps)).max(0.0).round() as u32
        } else {
            video_kbps
        };

        Ok(JobResult {
            output,
            size_bytes: size,
            original_bytes: info.size_bytes,
            duration: if clearly_short(reached, plan.duration) { reached } else { plan.duration },
            short_of,
            stopped,
            width: plan.width,
            height: plan.height,
            video_kbps: result_video_kbps,
            audio_kbps: plan.audio_kbps,
            encoder: if spec.options.audio_only {
                plan.audio.map(|a| a.encoder()).unwrap_or("aac").to_string()
            } else {
                encoder.name.to_string()
            },
            hardware: !spec.options.audio_only && encoder.family.is_hardware(),
            fell_back_from,
            attempts,
            elapsed_seconds: started.elapsed().as_secs_f64(),
            target_mb: plan.target_bytes.map(|_| spec.options.target_mb),
            replaced_original: placed.replaced,
        })
    }

    /// Runs FFmpeg and returns its progress. When `ceiling` is set, a progress
    /// tick over it stops the process and reports a miss instead of an error.
    #[allow(clippy::too_many_arguments)]
    async fn run_ffmpeg(
        &self,
        id: &str,
        tools: &Tools,
        args: Vec<std::ffi::OsString>,
        cwd: &Path,
        plan: &Plan,
        span: Span,
        ceiling: Option<u64>,
        origin: Origin,
        cancel: &mut watch::Receiver<bool>,
    ) -> Result<FfmpegOutcome> {
        let mut cmd = tools.ffmpeg();
        // The watch's clips give way to whatever the user is doing.
        if origin == Origin::Watch {
            crate::ffmpeg::lower_priority(&mut cmd);
        }
        cmd.args(&args).current_dir(cwd).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = cmd.spawn().map_err(|e| Error::io("could not start FFmpeg", e))?;
        let stdout = child.stdout.take().expect("piped stdout");
        let stderr = child.stderr.take().expect("piped stderr");

        let (tx, mut rx) = mpsc::channel::<(bool, String)>(256);
        tokio::spawn(forward_lines(stdout, false, tx.clone()));
        tokio::spawn(forward_lines(stderr, true, tx));

        let mut reader = Reader::default();
        let mut eta = Eta::default();
        let mut reached = 0.0;
        let mut observed_bytes = 0;
        let mut recent: VecDeque<String> = VecDeque::new();
        // Both the log and the message of a failure come from these lines.
        let mut without_tags = crate::ffmpeg::WithoutTags::default();
        loop {
            tokio::select! {
                line = rx.recv() => match line {
                    Some((false, line)) => {
                        let Some(tick) = reader.line(&line) else { continue };
                        reached = tick.out_time;
                        observed_bytes = observed_bytes.max(tick.total_size);
                        if ceiling.is_some_and(|limit| tick.total_size > limit) {
                            crate::ffmpeg::kill_tree(&mut child).await;
                            let _ = child.wait().await;
                            return Ok(FfmpegOutcome {
                                reached,
                                observed_bytes,
                                ceiling_exceeded: true,
                            });
                        }
                        let fraction = (tick.out_time / plan.duration).clamp(0.0, 1.0);
                        let remaining = (plan.duration - tick.out_time).max(0.0);
                        self.inner.sink.emit(JobEvent::Progress {
                            id: id.to_string(),
                            phase: span.phase,
                            // Leave the last sliver for the container finalize.
                            percent: (span.from + (span.to - span.from) * fraction).min(99.5),
                            speed: tick.speed,
                            eta_seconds: eta.update(tick.speed, remaining),
                            out_bytes: tick.total_size,
                        });
                    }
                    Some((true, line)) => {
                        let Some(line) = without_tags.line(&line) else { continue };
                        if recent.len() == 12 {
                            recent.pop_front();
                        }
                        recent.push_back(line.clone());
                        self.log(id, line);
                    }
                    None => break,
                },
                _ = canceled(cancel) => {
                    crate::ffmpeg::kill_tree(&mut child).await;
                    return Err(Error::Canceled);
                }
            }
        }
        let status = tokio::select! {
            status = child.wait() => status.map_err(|e| Error::io("FFmpeg did not finish", e))?,
            _ = canceled(cancel) => {
                crate::ffmpeg::kill_tree(&mut child).await;
                return Err(Error::Canceled);
            }
        };
        if status.success() {
            Ok(FfmpegOutcome { reached, observed_bytes, ceiling_exceeded: false })
        } else {
            let lines: Vec<String> = recent.into_iter().collect();
            Err(Error::Encode(explain(&lines)))
        }
    }
}

/// The useful result of one FFmpeg run, including a deliberate ceiling stop.
#[derive(Clone, Copy, Debug)]
struct FfmpegOutcome {
    reached: f64,
    observed_bytes: u64,
    ceiling_exceeded: bool,
}

/// The slice of the progress bar one FFmpeg run fills.
#[derive(Clone, Copy)]
struct Span {
    phase: Phase,
    from: f64,
    to: f64,
}

/// Removes the partial output and scratch folder however the job ends.
struct Cleanup {
    partial: PathBuf,
    scratch: PathBuf,
}

impl Cleanup {
    /// Makes the scratch folder and notes the partial's path in it, for the
    /// next start if this one never gets to clean up.
    fn begin(partial: &Path, scratch: PathBuf) -> Result<Cleanup> {
        std::fs::create_dir_all(&scratch).ctx("could not create a scratch folder")?;
        if let Err(e) = output::record_partial(&scratch, partial) {
            log::warn!("could not note the unfinished file: {e}");
        }
        Ok(Cleanup { partial: partial.to_path_buf(), scratch })
    }
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        output::discard(&self.partial, &self.scratch);
    }
}

/// What a waiter hears for a canceled job (`Engine::submit_and_wait`).
pub const CANCELED: &str = "canceled";

/// How long quitting or updating waits for jobs to stop: the kill (`taskkill`
/// gets five seconds), then `Cleanup`'s two removals at about five each at worst.
pub const STOP_PATIENCE: std::time::Duration = std::time::Duration::from_secs(16);

/// Reads a pipe line by line, tolerating bytes that are not UTF-8.
async fn forward_lines(pipe: impl AsyncRead + Unpin, is_log: bool, tx: mpsc::Sender<(bool, String)>) {
    let mut reader = BufReader::new(pipe);
    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        match reader.read_until(b'\n', &mut buffer).await {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                let text = String::from_utf8_lossy(&buffer);
                // FFmpeg redraws some lines with carriage returns.
                for piece in text.split(['\r', '\n']) {
                    let piece = piece.trim_end();
                    if !piece.is_empty() && tx.send((is_log, piece.to_string())).await.is_err() {
                        return;
                    }
                }
            }
        }
    }
}

/// Picks the most telling line from FFmpeg's last words.
fn explain(lines: &[String]) -> String {
    // FFmpeg always ends with this; the cause is a line or two above.
    let useful: Vec<&String> = lines.iter().filter(|l| !l.contains("Conversion failed")).collect();
    let telling = useful.iter().rev().find(|line| {
        let lower = line.to_lowercase();
        ["error", "invalid", "failed", "cannot", "could not", "no such", "not found", "unsupported", "denied"]
            .iter()
            .any(|word| lower.contains(word))
    });
    match telling.or(useful.last()) {
        Some(line) => line.trim().to_string(),
        None => "no details were given".to_string(),
    }
}

fn absolute(path: &Path) -> Result<PathBuf> {
    std::path::absolute(path).ctx(format!("could not resolve {}", path.display()))
}

/// The encoder for a job, and what it replaced if the requested one is out.
fn choose_encoder(
    report: &Report,
    options: &EncodeOptions,
    disabled: &HashSet<String>,
) -> Result<(Encoder, Option<(String, String)>)> {
    if let Some(name) = &options.encoder {
        let wanted =
            encoders::find(name).ok_or_else(|| Error::Invalid(format!("{name} is not an encoder this app knows")))?;
        if report.works(name) {
            return Ok((wanted, None));
        }
        let reason = report
            .status(name)
            .and_then(|s| s.detail.clone())
            .unwrap_or_else(|| "it is not available on this machine".into());
        return match report.cpu(wanted.codec).filter(|cpu| cpu.name != wanted.name) {
            Some(cpu) => Ok((cpu, Some((name.clone(), reason)))),
            None => Err(Error::Invalid(format!(
                "{} does not work on this machine ({reason}) and there is no CPU encoder to fall back on",
                encoders::describe(name)
            ))),
        };
    }
    report.best(options.codec, disabled).or_else(|| report.cpu(options.codec)).map(|e| (e, None)).ok_or_else(|| {
        Error::Invalid(format!(
            "No {} encoder works on this machine. This FFmpeg build may not include one.",
            options.codec.label()
        ))
    })
}

/// Whether an encode of `seconds` is clearly shorter than planned. Stated
/// lengths are a little off (under 0.05 s in the recordings in `record.md`,
/// "Stated lengths"); a long one is allowed more, never over five seconds.
fn clearly_short(seconds: f64, planned: f64) -> bool {
    planned - seconds > (planned * 0.01).clamp(0.5, 5.0)
}

/// What a finished file holds of what was planned.
struct Measured {
    /// Seconds in the longest track.
    reached: f64,
    /// The source gave out under a track, or has a gap where the trim begins
    /// or ends, so the result lacks something, or may.
    lost: bool,
    /// The track that stops, when the result as a whole doesn't end early.
    stopped: Option<Stopped>,
}

/// Compares where each kept track of the finished file ends with the plan, and
/// asks the source about one that ends clearly before it. The file is asked
/// every time (under 0.1 s at 20 MB): FFmpeg's own count, `out_time`, is the
/// longest track's, runs seconds behind on a slow clip, and can end at zero on
/// one of a few frames. It stands in for the length if the file can't be
/// asked; nothing is then known to have been kept.
async fn measure(
    tools: &Tools,
    input: &Path,
    made: &Path,
    info: &MediaInfo,
    plan: &Plan,
    options: &EncodeOptions,
    out_time: f64,
) -> Measured {
    let trimmed = !options.audio_only && plan.trimmed && plan.start > 0.0;
    // In whole milliseconds, as FFmpeg is given it: a frame from before that is dropped.
    let start = (plan.start * 1000.0).round() / 1000.0;
    let (ends, empty) =
        tokio::join!(probe::ends(tools, made), async { trimmed && !begins_with_a_frame(tools, input, start).await });
    let reached = ends.as_ref().map_or(out_time, |ends| ends.picture.max(ends.sound));
    let ends = ends.unwrap_or_default();
    // Frames that are listed and can't be read leave the result's picture late. FFmpeg can put
    // the first one a frame later than it is.
    let late = ends.begins > 0.5 + 1.0 / info.fps.unwrap_or(1.0).max(1.0);
    let opens = trimmed && (empty || late) && {
        let first = probe::frames(tools, input, 0.0, 1).await.and_then(|at| at.first().copied());
        first.map_or(true, |at| at < start)
    };
    let mut lost = Vec::new();
    if !options.audio_only {
        lost.push((Track::Picture, ends.picture));
    }
    if plan.audio.is_some() {
        lost.push((Track::Sound, ends.sound));
    }
    // The shortest trim is within the allowance, so a track with nothing in it counts by itself.
    let ends_before = |end: f64, length: f64| end <= 0.0 || clearly_short(end, length);
    lost.retain(|(_, end)| ends_before(*end, plan.duration));
    if let Some(first) = lost.iter().map(|(_, end)| *end).reduce(f64::min) {
        let mut sound = info.sound_tracks();
        if !options.mix_audio {
            sound.truncate(1);
        }
        // From a second before, since FLV can't seek past its last frame, to ten after the
        // part kept, in case a track's packets lie behind the others'. No answer counts as lost.
        let (from, until) = (first - 1.0, plan.duration + 10.0);
        let source = probe::held(tools, input, &sound, plan.start, from, until).await.unwrap_or_default();
        let closes = ends_in_a_gap(&source, plan.duration);
        lost.retain(|(track, end)| closes || gave_out(&source, plan.duration, *track, *end));
    }
    // With the track that ends the result whole, it doesn't end early: the other stops.
    let whole = !clearly_short(reached, plan.duration);
    let stopped = lost
        .first()
        .filter(|_| whole || lost.iter().all(|(_, end)| ends_before(*end, reached)))
        .map(|&(track, at)| Stopped { track, at });
    Measured { reached, lost: !lost.is_empty() || opens, stopped }
}

/// Whether the source shows a new picture within half a second of a trim's
/// start. Without one the screen stands still there or frames are missing,
/// which look the same in most files, and FFmpeg begins with the next picture
/// either way: 6.1 even fills the time with it, so the result looks whole and
/// only the source can tell. No answer counts as none.
// shortcut: frames that are listed and can't be read show only as a late picture in the result, which FFmpeg 6.1 fills; count the decoder's errors if Sub20 without its own FFmpeg is used on damaged clips.
async fn begins_with_a_frame(tools: &Tools, input: &Path, start: f64) -> bool {
    // One question settles it for most clips. The keyframe can be further back than it lists.
    let near = probe::frames(tools, input, start - 1.0, 600).await;
    if near.is_some_and(|at| at.iter().any(|at| comes_soon(at - start))) {
        return true;
    }
    probe::held(tools, input, &[], start, -1.0, 10.0).await.is_ok_and(|source| !is_open(&source))
}

/// Whether a frame shown `at` seconds into a trim is there from its start, or
/// as good as. One from before it is dropped, however close; the rest is for
/// rounding.
fn comes_soon(at: f64) -> bool {
    (-0.00001..=0.5).contains(&at)
}

/// Whether no frame comes soon after the start of a trim, by what lies around
/// it. Not by where the source says that its picture ends: that can be wrong
/// (`gave_out`), and FFmpeg 6.1 then shows a picture from after the trim.
fn is_open(source: &Held) -> bool {
    !source.packets.iter().any(|p| p.track == Some(Track::Picture) && comes_soon(p.start))
}

/// Whether a track that ends early does so in a gap of its source, which goes
/// on after the part kept. Not if another track goes on through the gap, even
/// one that isn't kept, or if the last frame says that it is held that long:
/// then it is a still. One without either looks the same as missing frames.
fn ends_in_a_gap(source: &Held, planned: f64) -> bool {
    let resumes = source.packets.iter().any(|p| p.track.is_some() && p.start >= planned);
    let bridged = source
        .packets
        .iter()
        .filter(|p| p.start < planned)
        .any(|p| !clearly_short(p.start, planned) || p.track.is_some() && !clearly_short(p.end, planned));
    resumes && !bridged
}

/// Whether the source gave out where a track of the result ends, `end` seconds
/// in. It did if it goes on with that track in the part kept, and a result with
/// no picture at all always counts. Otherwise it didn't if the track runs to
/// the end the source states for it, or if the source plainly goes on without
/// it. A long packet from before (a held frame, a subtitle, a timecode) is no
/// proof of that: a file that was cut off has those too.
// shortcut: only where the part kept begins and ends is looked at, so frames that can't be read in its middle aren't noticed, nor a picture that is decoded as garbage, nor one of several mixed sound tracks that dies under the others; compare what was decoded with what was listed if one turns up.
// shortcut: a file cut off within a second of the end of the part kept can lack up to that much of one track unsaid, since FFmpeg reads the other up to a second ahead; trust the length an MP4 states if one turns up.
fn gave_out(source: &Held, planned: f64, track: Track, end: f64) -> bool {
    let stated = match track {
        Track::Picture => source.picture,
        Track::Sound => source.sound,
    };
    let own = || source.packets.iter().filter(|p| p.track == Some(track));
    let goes_on = if end > 0.0 {
        own().any(|p| p.start < planned && clearly_short(end, p.start))
    } else if track == Track::Sound {
        own().any(|p| p.start < planned && p.end > 0.1)
    } else {
        // None of the picture was kept, and a result without one never replaces the original, not
        // even where the picture is over by then or begins later. What the source says can't
        // settle it: an MP4 with B-frames and one frame after a still of 35 s was seen to state
        // that its picture ends as the still begins.
        true
    };
    let as_stated = stated.end.is_some_and(|stated| own().any(|p| !clearly_short(p.end, stated.min(planned))));
    let without_it = source.packets.iter().any(|p| !clearly_short(p.start, planned));
    goes_on || !(as_stated || without_it)
}

/// An encode that came out over the size limit.
struct Attempt {
    hardware: bool,
    /// Lower-bitrate retries already made on this encoder.
    size_retries: u32,
    video_kbps: u32,
    size: u64,
    /// The size of the previous try on this encoder, if this was a retry.
    previous_size: Option<u64>,
    target: u64,
    duration: f64,
    /// A smaller picture is left to try on this hardware encoder (`plan::smaller`), once per job.
    can_step_down: bool,
}

#[derive(Debug, PartialEq)]
enum Over {
    /// Encode again at this video bitrate.
    Retry(u32),
    /// Start again on the same hardware encoder at the next smaller picture.
    StepDown,
    /// Start again on the CPU encoder for the same codec.
    UseCpu,
    /// Stop without saving anything.
    GiveUp,
}

/// What to do when a result is over the limit. The limit is strict: an
/// over-limit file is never saved, so this ends in a retry, a switch to
/// the CPU, or an error.
fn when_over(a: &Attempt) -> Over {
    // A hardware encoder out of road tries a smaller picture before the CPU,
    // which keeps the planned picture but took 24.7 s against 18.2 s at 720p
    // on the floor case measured (h264_nvenc, `record.md`).
    let out_of_road = match (a.hardware, a.can_step_down) {
        (true, true) => Over::StepDown,
        (true, false) => Over::UseCpu,
        (false, _) => Over::GiveUp,
    };
    // A lower bitrate that barely shrank the file means the encoder is at
    // its floor; more retries would only waste time.
    if a.hardware && a.previous_size.is_some_and(|previous| a.size as f64 >= previous as f64 * 0.95) {
        return out_of_road;
    }
    if a.size_retries >= SIZE_RETRIES {
        return out_of_road;
    }
    let lower = lower_bitrate(a.video_kbps, a.size, a.target, a.duration);
    if lower >= a.video_kbps {
        return out_of_road;
    }
    Over::Retry(lower)
}

fn over_limit(over_percent: f64, attempts: u32) -> Error {
    Error::OverLimit(format!(
        "Could not get under the size limit: still {over_percent:.1}% over after {attempts} tries, so nothing was saved. \
         Pick a larger size, keep a shorter part, or choose a lower resolution."
    ))
}

/// `clip` → `clip-10mb`, `clip-2500k` or `clip-audio`.
fn output_stem(stem: &str, plan: &Plan, options: &EncodeOptions) -> String {
    if options.audio_only {
        format!("{stem}-audio")
    } else if plan.target_bytes.is_some() {
        format!("{stem}-{}mb", plan::trim_number(options.target_mb))
    } else {
        format!("{stem}-{}k", plan.video_kbps)
    }
}

/// True for names this app produced, so the folder watch leaves them alone.
pub fn looks_generated(stem: &str) -> bool {
    // Strip a numeric "-2" style suffix added to avoid a name clash.
    let base = match stem.rsplit_once('-') {
        Some((head, tail)) if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) => head,
        _ => stem,
    };
    let Some((_, tail)) = base.rsplit_once('-') else { return false };
    if tail == "audio" {
        return true;
    }
    let number = |text: &str| !text.is_empty() && text.chars().all(|c| c.is_ascii_digit() || c == '.');
    tail.strip_suffix("mb").is_some_and(number) || tail.strip_suffix('k').is_some_and(number)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::{Packet, Stated};

    #[test]
    fn generated_names() {
        for name in ["clip-10mb", "clip-9.7mb", "clip-10mb-2", "clip-2500k", "clip-audio", "a-b-8mb-13"] {
            assert!(looks_generated(name), "{name}");
        }
        for name in ["clip", "clip-final", "10mb", "clip-mb", "holiday-2", "clip-10mbps", "audio"] {
            assert!(!looks_generated(name), "{name}");
        }
    }

    #[test]
    fn free_names_do_not_collide() {
        let dir = tempfile::tempdir().unwrap();
        let first = output::free_name(dir.path(), "clip-10mb", "mp4");
        assert_eq!(first.file_name().unwrap(), "clip-10mb.mp4");
        std::fs::write(&first, b"x").unwrap();
        let second = output::free_name(dir.path(), "clip-10mb", "mp4");
        assert_eq!(second.file_name().unwrap(), "clip-10mb-2.mp4");
    }

    #[tokio::test]
    async fn an_encoder_report_is_remembered_only_when_ffmpeg_gave_its_lists() {
        // This FFmpeg answers `-version`, `-encoders` and `-filters` from files of those names,
        // fails when the file isn't there, and encodes anything.
        let (name, script) = if cfg!(windows) {
            ("ffmpeg.cmd", "@if \"%3\"==\"-y\" exit /b 0\r\n@type \"%~dp0%3\"\r\n")
        } else {
            ("ffmpeg", "#!/bin/sh\n[ \"$3\" = -y ] || cat \"${0%/*}/$3\"\n")
        };
        let dir = tempfile::tempdir().unwrap();
        let answer = |question: &str, text: &str| std::fs::write(dir.path().join(question), text).unwrap();
        let ffmpeg = dir.path().join(name);
        std::fs::write(&ffmpeg, script).unwrap();
        #[cfg(unix)]
        std::fs::set_permissions(&ffmpeg, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        let engine = Engine::new(&dir.path().join("data"), &dir.path().join("work"), Vec::new(), Arc::new(|_| {}));
        *engine.inner.tools.write().unwrap() = Some(Tools { ffprobe: ffmpeg.clone(), ffmpeg });

        answer("-version", "ffmpeg version 9.0\n");
        let report = engine.hardware(false).await.unwrap();
        assert!(report.ffmpeg_version.is_some() && !report.works("libx264"), "it runs, but gave no list");
        answer("-encoders", " V....D libx264  H.264\n");
        let report = engine.hardware(false).await.unwrap();
        assert!(report.works("libx264") && !report.tone_map, "asked again for the encoders");
        answer("-filters", " .S zscale  V->V  Resize\n .. tonemap  V->V  Tone map\n");
        let whole = engine.hardware(false).await.unwrap();
        assert!(whole.works("libx264") && whole.tone_map, "asked again for the filters");
        assert!(Arc::ptr_eq(&whole, &engine.hardware(false).await.unwrap()), "a whole answer is remembered");

        std::fs::remove_file(dir.path().join("-encoders")).unwrap();
        assert!(!engine.hardware(true).await.unwrap().works("libx264"));
        assert!(Arc::ptr_eq(&whole, &engine.hardware(false).await.unwrap()), "and outlives a test that got no list");
        answer("-encoders", " V....D libx264  H.264\n");
        answer("-filters", " .. scale  V->V  Scale\n");
        let plain = engine.hardware(true).await.unwrap();
        assert!(!plain.tone_map);
        assert!(Arc::ptr_eq(&plain, &engine.hardware(false).await.unwrap()), "having no HDR filters is an answer too");
    }

    #[test]
    fn a_length_a_little_off_is_not_a_short_result() {
        assert!(!clearly_short(19.6, 20.0));
        assert!(clearly_short(19.0, 20.0));
        // An hour stated two seconds long is off by a little, a minute isn't.
        assert!(!clearly_short(3598.0, 3600.0));
        assert!(clearly_short(3540.0, 3600.0));
        assert!(clearly_short(0.0, 0.8));
        assert!(!clearly_short(21.0, 20.0), "longer is not short");
    }

    #[test]
    fn a_gap_is_told_from_a_picture_that_goes_on() {
        let packet = |track, start: f64, end: f64| Packet { track, stream: 0, start, end };
        let picture = |start: f64| packet(Some(Track::Picture), start, start + 0.033);
        let opens = |packets: &[Packet]| is_open(&Held { packets: packets.to_vec(), ..Held::default() });
        assert!(opens(&[picture(-2.0), picture(0.51)]) && opens(&[]));
        // A frame from just before the start is dropped, however close.
        assert!(opens(&[picture(-0.0003), picture(4.0)]));
        for next in [0.0, 0.3, 0.5] {
            assert!(!opens(&[picture(-2.0), picture(next)]), "{next}");
        }
        assert!(opens(&[picture(-2.0), packet(Some(Track::Sound), 0.0, 0.02)]), "sound is no picture");

        let ends = |packets: &[Packet]| ends_in_a_gap(&Held { packets: packets.to_vec(), ..Held::default() }, 4.0);
        assert!(ends(&[picture(1.4), picture(6.0)]));
        assert!(!ends(&[picture(1.4)]), "nothing follows: `gave_out` answers for that");
        assert!(!ends(&[picture(1.4), packet(None, 3.8, 3.9), picture(6.0)]), "a sound that isn't kept goes on");
        assert!(!ends(&[packet(Some(Track::Picture), 1.4, 6.0), picture(6.0)]), "it says it is held");
        assert!(ends(&[picture(1.4), packet(None, 0.0, 12.0), picture(6.0)]), "a timecode spans every hole");
    }

    #[test]
    fn a_track_that_ends_early_is_judged_by_the_source() {
        // Twelve seconds are kept, and the result's picture ends at five.
        let packet = |track, start: f64, end: f64| Packet { track, stream: 0, start, end };
        let run =
            |track, until: u32| (0..until * 4).map(move |n| packet(track, f64::from(n) / 4.0, f64::from(n + 1) / 4.0));
        let (picture, sound) = (Some(Track::Picture), Some(Track::Sound));
        let source = |end, packets| Held { picture: Stated { end }, packets, ..Held::default() };
        let lost = |end, packets: Vec<Packet>| gave_out(&source(end, packets), 12.0, Track::Picture, 5.0);

        assert!(lost(Some(12.0), run(picture, 12).chain(run(sound, 12)).collect()), "the picture goes on there");
        assert!(!lost(Some(5.0), run(picture, 5).chain(run(sound, 12)).collect()), "it ends there, the sound goes on");
        assert!(!lost(None, run(picture, 5).chain(run(sound, 12)).collect()), "nor need its length be stated");
        assert!(!lost(Some(5.0), run(picture, 5).collect()), "all it states is there");
        assert!(lost(Some(12.0), run(picture, 5).chain(run(sound, 5)).collect()), "the file ends there");
        assert!(lost(None, run(picture, 5).chain(run(sound, 5)).collect()), "and says nothing of it");
        assert!(lost(None, Vec::new()), "the source gave no answer");
        // A timecode or a subtitle that spans the clip is listed before a cut-off file gives out.
        let spanning = packet(None, 0.0, 12.0);
        assert!(lost(Some(12.0), run(picture, 5).chain([spanning]).collect()));
        let held = packet(picture, 5.0, 12.0);
        assert!(!lost(Some(12.0), run(picture, 5).chain([held]).collect()), "its last frame is held");
        // What the trim leaves out isn't missed, but shows that the source goes on.
        assert!(!lost(Some(20.0), run(picture, 5).chain([packet(picture, 14.0, 15.0)]).collect()));

        // None of the sound was kept. A hole in it is silence, and FFprobe gives a track it hasn't
        // met yet the file's start and end.
        let silent = |packets: Vec<Packet>| {
            let stated = Stated { end: Some(20.0) };
            gave_out(&Held { sound: stated, packets, ..Held::default() }, 12.0, Track::Sound, 0.0)
        };
        assert!(silent(run(picture, 12).chain(run(sound, 12)).collect()), "it holds some");
        assert!(!silent(run(picture, 12).chain([packet(sound, 14.0, 14.1)]).collect()), "it begins later");
        assert!(!silent(run(picture, 12).chain([packet(sound, -1.0, -0.9)]).collect()), "it was over by then");

        // None of the picture was kept, which counts whatever the source says.
        let none = |end, frame| {
            let packets = run(sound, 12).chain([frame]).collect();
            gave_out(&source(end, packets), 12.0, Track::Picture, 0.0)
        };
        assert!(none(Some(12.0), packet(picture, -1.0, -0.9)), "it states some");
        assert!(none(Some(20.0), packet(picture, 14.0, 15.0)), "it begins later");
        assert!(none(Some(-1.0), packet(picture, -2.0, -1.0)), "it was over by then, or so the source says");
    }

    #[test]
    fn retry_bitrate_always_drops_enough() {
        // 10% over on a 60 s clip at 1300 kbps.
        let lower = lower_bitrate(1300, 11_000_000, 10_000_000, 60.0);
        assert!(lower < 1300 * 10 / 11, "{lower}");
        // A big overshoot scales proportionally.
        let lower = lower_bitrate(2000, 25_000_000, 10_000_000, 60.0);
        assert!((16..=800).contains(&lower), "{lower}");
        // Never below the floor.
        assert_eq!(lower_bitrate(20, 2_000_000, 100_000, 5.0), 16);
    }

    fn over(hardware: bool, size_retries: u32, size: u64, previous_size: Option<u64>) -> Over {
        when_over(&attempt(hardware, size_retries, size, previous_size))
    }

    #[test]
    fn a_small_miss_is_retried_lower() {
        assert!(matches!(over(false, 0, 10_500_000, None), Over::Retry(kbps) if kbps < 1000));
        assert!(matches!(over(true, 0, 10_500_000, None), Over::Retry(kbps) if kbps < 1000));
    }

    #[test]
    fn hardware_at_its_floor_moves_to_the_cpu_at_once() {
        // The retry asked for less but the file barely shrank (h264_nvenc on
        // a busy 720p clip at ~300 kbps).
        assert_eq!(over(true, 1, 18_500_000, Some(18_700_000)), Over::UseCpu);
        // A retry that did shrink the file gets another go.
        assert!(matches!(over(true, 1, 10_400_000, Some(12_000_000)), Over::Retry(_)));
    }

    #[test]
    fn hardware_out_of_road_steps_down_once_before_the_cpu() {
        let step = |a: Attempt| when_over(&Attempt { can_step_down: true, ..a });
        // At its floor, and out of retries, a hardware encoder tries a smaller picture...
        assert_eq!(step(attempt(true, 1, 18_500_000, Some(18_700_000))), Over::StepDown);
        assert_eq!(step(attempt(true, SIZE_RETRIES, 10_100_000, Some(11_000_000))), Over::StepDown);
        // ...but a retry that shrank the file still comes first, and the CPU never steps down.
        assert!(matches!(step(attempt(true, 1, 10_400_000, Some(12_000_000))), Over::Retry(_)));
        assert_eq!(step(attempt(false, SIZE_RETRIES, 10_100_000, Some(11_000_000))), Over::GiveUp);
        // Once stepped down (or with no smaller picture), the CPU is next.
        assert_eq!(over(true, 1, 18_500_000, Some(18_700_000)), Over::UseCpu);
    }

    #[test]
    fn out_of_retries_never_keeps_the_file() {
        assert_eq!(over(true, SIZE_RETRIES, 10_100_000, Some(11_000_000)), Over::UseCpu);
        assert_eq!(over(false, SIZE_RETRIES, 10_100_000, Some(11_000_000)), Over::GiveUp);
    }

    #[test]
    fn a_bitrate_that_cannot_drop_ends_the_tries() {
        let at_floor = |hardware| when_over(&Attempt { video_kbps: 16, ..attempt(hardware, 0, 10_500_000, None) });
        assert_eq!(at_floor(false), Over::GiveUp);
        assert_eq!(at_floor(true), Over::UseCpu);
    }

    fn attempt(hardware: bool, size_retries: u32, size: u64, previous_size: Option<u64>) -> Attempt {
        Attempt {
            hardware,
            size_retries,
            video_kbps: 1000,
            size,
            previous_size,
            target: 10_000_000,
            duration: 60.0,
            can_step_down: false,
        }
    }

    #[test]
    fn explains_with_the_telling_line() {
        let lines = vec![
            "Stream mapping:".to_string(),
            "[h264_nvenc @ 0x1] Cannot load libcuda.so.1".to_string(),
            "Conversion failed!".to_string(),
        ];
        assert_eq!(explain(&lines), "[h264_nvenc @ 0x1] Cannot load libcuda.so.1");
        assert_eq!(explain(&[]), "no details were given");
    }
    #[test]
    fn cleanup_removes_the_partial_file_and_scratch_folder() {
        let dir = tempfile::tempdir().unwrap();
        let partial = dir.path().join(".clip.1a2b.part.mp4");
        let scratch = dir.path().join("scratch");
        let cleanup = Cleanup::begin(&partial, scratch.clone()).unwrap();
        std::fs::write(&partial, b"half a video").unwrap();
        std::fs::create_dir_all(scratch.join("pass")).unwrap();
        std::fs::write(scratch.join("pass").join("x264_2pass.log"), b"stats").unwrap();
        let kept = dir.path().join("clip.mp4");
        std::fs::write(&kept, b"the source").unwrap();
        drop(cleanup);
        assert!(!partial.exists() && !scratch.exists());
        assert!(kept.exists(), "only the job's own files go");

        // A job that never wrote anything ends without waiting.
        let started = std::time::Instant::now();
        drop(Cleanup::begin(&partial, scratch).unwrap());
        assert!(started.elapsed() < std::time::Duration::from_secs(1));
    }
}
