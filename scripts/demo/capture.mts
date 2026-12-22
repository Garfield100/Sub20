// Records the demo's story from the window itself: the mock backend in the system's browser, headless,
// driven like a person would (a game clip too large for Discord, the two handles, Compress, the result,
// Copy). Time is the page's fake clock (Playwright's), stepped a frame at a time with a screenshot at
// twice the pixels after each step, so the mock's encode, the pointer and every frame keep one pace
// however long a screenshot takes. Then the chat beat, drawn by chat.html in the site's own palette and
// fonts. No screen is captured: every frame is the page's own.
//
//   node scripts/demo/capture.mts OUT
//
// writes OUT/<layout>/ for each of the site's layouts (wide: the hero's 1440x540, narrow: the phone's 560x600):
//   window/*.jpg and window.json   the story's frames, a frame every 1/30 s, with the moments it passes (beats)
//   poster.png                     the first frame, as a still (the site's window.webp or window-narrow.webp)
//   chat/*.jpg and chat.json       the chat beat on the site's ground
// cut.mts turns those into the site's demo, and readme.mts into the README's.
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Locator, Page } from "playwright-core";
import { start, stop, open } from "../../e2e/harness.mts";

export const LAYOUTS = {
  wide: { width: 1440, height: 540 },
  narrow: { width: 560, height: 600 },
  /** The desktop app's smallest window, for the README, whose column is 838px wide. */
  readme: { width: 900, height: 620 },
} as const;
export type Layout = keyof typeof LAYOUTS;
/** The screens' pixel ratio: the site shows the window at up to 1120px, so 2x covers a 2x display. */
export const SCALE = 2;
/** Frames a second, recorded and cut. */
export const FPS = 30;

export interface Box { x: number; y: number; width: number; height: number }
export interface Recording {
  /** Seconds since the recording started, one per frame, and the frame's file. */
  frames: { t: number; file: string }[];
  /** The story's moments, in seconds since the recording started. */
  beats: Record<string, number>;
  /** Where things were, in CSS pixels, for the camera. */
  boxes: Record<string, Box>;
  /** What the result row said, for the chat beat. */
  result?: { name: string; size: string; thumb: string };
  end: number;
}

/** The page's clock, stopped, and a frame taken each time it is moved on by 1/FPS s. */
export async function recorder(page: Page, dir: string) {
  mkdirSync(dir, { recursive: true });
  await page.clock.install();
  await page.clock.pauseAt(Date.now() + 1000);
  const frames: { t: number; file: string }[] = [];
  const frame = async () => {
    await page.clock.runFor(1000 / FPS);
    const file = join(dir, `${String(frames.length).padStart(5, "0")}.jpg`);
    await page.screenshot({ path: file, type: "jpeg", quality: 94 });
    frames.push({ t: frames.length / FPS, file });
  };
  return {
    frames,
    /** Seconds recorded so far. */
    now: () => frames.length / FPS,
    frame,
    /** `seconds` of frames. */
    async hold(seconds: number) {
      for (let i = Math.round(seconds * FPS); i > 0; i--) await frame();
    },
    /** Frames until `ready` holds, `most` seconds at most. */
    async until(ready: () => Promise<boolean>, most: number) {
      for (let i = Math.round(most * FPS); i > 0; i--) {
        if (await ready()) return;
        await frame();
      }
      throw new Error("timed out while recording");
    },
  };
}
export type Recorder = Awaited<ReturnType<typeof recorder>>;

/** A pointer drawn in the page, since a headless browser draws none: it follows the mouse's events. */
export async function drawPointer(page: Page) {
  await page.evaluate(() => {
    const pointer = document.createElement("div");
    pointer.id = "demo-pointer";
    pointer.innerHTML = `<svg width="22" height="28" viewBox="0 0 22 28" aria-hidden="true"><path d="M2 2 L2 22 L7.5 17 L11 25.5 L14.6 24 L11.2 15.8 L18.5 15.8 Z" fill="#fff" stroke="#111" stroke-width="1.6" stroke-linejoin="round"/></svg>`;
    Object.assign(pointer.style, {
      position: "fixed", left: "0", top: "0", zIndex: "99999", pointerEvents: "none", opacity: "0",
      transformOrigin: "2px 2px", filter: "drop-shadow(0 1px 2px rgb(0 0 0 / .45))",
    });
    document.body.append(pointer);
    addEventListener("pointermove", (e) => (pointer.style.translate = `${e.clientX - 2}px ${e.clientY - 2}px`), true);
    addEventListener("pointerdown", () => (pointer.style.scale = "0.88"), true);
    addEventListener("pointerup", () => (pointer.style.scale = "1"), true);
  });
}

const ease = (t: number) => (t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2);
type Point = { x: number; y: number };

/** Moves the mouse from `from` to `to` over `seconds`, eased, a step a frame. */
export async function glide(page: Page, rec: Recorder, from: Point, to: Point, seconds: number): Promise<Point> {
  const steps = Math.max(1, Math.round(seconds * FPS));
  for (let i = 1; i <= steps; i++) {
    const k = ease(i / steps);
    await page.mouse.move(from.x + (to.x - from.x) * k, from.y + (to.y - from.y) * k);
    await rec.frame();
  }
  return to;
}

async function click(page: Page, rec: Recorder) {
  await page.mouse.down();
  await rec.hold(0.1);
  await page.mouse.up();
}

export const centre = (b: Box): Point => ({ x: b.x + b.width / 2, y: b.y + b.height / 2 });

export async function box(locator: Locator): Promise<Box> {
  const b = await locator.boundingBox();
  if (!b) throw new Error(`nothing to measure: ${locator}`);
  return b;
}

/** Every filmstrip frame on the stage has arrived. */
export const filled = (page: Page) => page.evaluate(() => {
  const imgs = [...document.querySelectorAll<HTMLImageElement>(".timeline img")];
  return imgs.length > 0 && imgs.every((i) => i.complete && i.naturalWidth > 0);
});

export const expectFilled = async (page: Page) => {
  for (let left = 600; !(await filled(page)); left--) {
    if (left === 0) throw new Error("the filmstrip did not fill in 30 s");
    await page.waitForTimeout(50);
  }
};

/** Leaves the game clip alone on the bench, of the demo's three. */
export async function onlyTheGameClip(page: Page) {
  for (const name of ["harbour-drone-take3.mov", "birthday-candles.mp4"]) {
    await page.getByRole("button", { name: `Remove ${name}` }).click();
  }
}

/** The story, recorded at one layout. */
async function story(layout: Layout, out: string): Promise<Recording> {
  const size = LAYOUTS[layout];
  const { page, errors } = await open(layout === "readme" ? "?clips" : "?clips&frame=native", size, "dark", undefined, SCALE);
  await page.getByLabel("Start time").waitFor();
  await onlyTheGameClip(page);
  await expectFilled(page);
  const rest = { x: size.width * 0.62, y: size.height * 0.55 };
  await page.mouse.move(rest.x, rest.y);
  await drawPointer(page);
  await page.waitForTimeout(600);
  await page.screenshot({ path: join(out, "poster.png") });

  const rec = await recorder(page, join(out, "window"));
  const beats: Record<string, number> = {};
  const boxes: Record<string, Box> = {};
  const mark = (name: string) => (beats[name] = rec.now());
  const startHandle = page.getByRole("slider", { name: "Start of the part to keep" });
  const endHandle = page.getByRole("slider", { name: "End of the part to keep" });
  boxes.timeline = await box(page.locator(".timeline").first());
  const rail = boxes.timeline.width;

  await rec.hold(1.3);
  mark("hold");
  for (let i = 1; i <= 9; i++) {
    await page.evaluate((o) => (document.getElementById("demo-pointer")!.style.opacity = String(o)), i / 9);
    await rec.frame();
  }
  let at = rest;
  // The start handle: a sixth of the way in.
  const s = centre(await box(startHandle));
  at = await glide(page, rec, at, s, 0.7);
  mark("drag1");
  await page.mouse.down();
  at = await glide(page, rec, at, { x: s.x + rail * 0.17, y: s.y }, 1.0);
  await page.mouse.up();
  mark("drag1End");
  await rec.hold(0.35);
  // The end handle: a fifth of the way back.
  const e = centre(await box(endHandle));
  at = await glide(page, rec, at, e, 0.7);
  mark("drag2");
  await page.mouse.down();
  at = await glide(page, rec, at, { x: e.x - rail * 0.21, y: e.y }, 1.0);
  await page.mouse.up();
  mark("drag2End");
  await rec.hold(0.9);
  // Compress.
  const compress = page.getByRole("button", { name: /^Compress/ });
  boxes.compress = await box(compress);
  at = await glide(page, rec, at, centre(boxes.compress), 0.8);
  await rec.hold(0.15);
  mark("compress");
  await click(page, rec);
  // Off the button, which becomes Cancel all: the hand rests over the picture while it encodes.
  await rec.hold(0.25);
  at = await glide(page, rec, at, { x: size.width * 0.7, y: size.height * 0.36 }, 0.8);
  const copy = page.getByRole("button", { name: /^Copy/ });
  await rec.until(() => copy.isVisible(), 30);
  mark("done");
  // The result's filmstrip arrives frame by frame; let it fill.
  await rec.until(() => filled(page), 15);
  await rec.hold(0.5);
  mark("filled");
  boxes.result = await box(page.locator(".result").first());
  boxes.copy = await box(copy);
  at = await glide(page, rec, at, centre(boxes.copy), 0.8);
  await rec.hold(0.15);
  mark("copy");
  await click(page, rec);
  await rec.hold(1.1);
  mark("end");
  const result = await page.evaluate(() => ({
    name: document.querySelector(".result .file .name")!.textContent!.trim(),
    size: document.querySelector(".result .file .size strong")!.textContent!.trim(),
    thumb: (document.querySelector(".result .file .thumb img") as HTMLImageElement).src,
  }));
  if (errors.length) throw new Error(`the window reported errors: ${errors.join("; ")}`);
  await page.close();
  return { frames: rec.frames, beats, boxes, result, end: rec.now() };
}

/** The chat beat: the clip arriving as an attachment, drawn by chat.html. */
async function chat(layout: Layout, out: string, result: NonNullable<Recording["result"]>): Promise<Recording> {
  const size = LAYOUTS[layout];
  const missing: string[] = [];
  const { page, errors } = await open("scripts/demo/chat.html", size, "dark", (p) => {
    p.on("response", (r) => r.status() >= 400 && missing.push(r.url()));
    return Promise.resolve();
  }, SCALE);
  await page.waitForFunction(() => document.fonts.status === "loaded" && (window as { ready?: boolean }).ready === true);
  if (missing.length) throw new Error(`chat.html could not load ${missing.join(", ")}`);
  await page.evaluate(({ result, layout }) => (window as unknown as { set: (r: unknown, l: string) => Promise<void> }).set(result, layout), { result, layout });
  const rec = await recorder(page, join(out, "chat"));
  await rec.hold(0.2);
  const beats = { arrive: rec.now() };
  await page.evaluate(() => (window as unknown as { arrive: () => void }).arrive());
  await rec.hold(2.6);
  if (errors.length) throw new Error(`chat.html reported errors: ${errors.join("; ")}`);
  await page.close();
  return { frames: rec.frames, beats, boxes: {}, end: rec.now() };
}

/** Records the story and its chat beat into ROOT/<layout>/ for each layout, between start() and stop(). */
export async function record(root: string, layouts: Layout[]) {
  for (const layout of layouts) {
    const out = join(root, layout);
    rmSync(out, { recursive: true, force: true });
    mkdirSync(out, { recursive: true });
    const recording = await story(layout, out);
    writeFileSync(join(out, "window.json"), JSON.stringify(recording, null, 1));
    writeFileSync(join(out, "chat.json"), JSON.stringify(await chat(layout, out, recording.result!), null, 1));
    console.log(`${layout}: ${recording.frames.length} frames, ${recording.end.toFixed(1)} s; the result ${recording.result!.name}, ${recording.result!.size}`);
  }
}

if (import.meta.main) {
  const root = process.argv[2];
  if (!root) throw new Error("usage: node scripts/demo/capture.mts OUT");
  await start();
  try {
    await record(root, ["wide", "narrow"]);
  } finally {
    await stop();
  }
}
