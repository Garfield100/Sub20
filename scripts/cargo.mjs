// Runs cargo with the given arguments, for `npm run check:rust`.
// On Windows it defaults CARGO_TARGET_DIR to %LOCALAPPDATA%\sub20-target, so every worktree shares one
// build outside the repo (a committed .cargo/config.toml can't name a per-user folder). A set
// CARGO_TARGET_DIR wins. The shell embeds dist/ at compile time, so it is built first when missing.
//
// Worktrees sharing that folder write the same file names (cargo's hash ignores the workspace path),
// and cargo's own lock is let go before `cargo test` runs the binaries, so one worktree could link
// over another's test binary while it runs (LNK1104, or worse, test the other's code). Each cargo
// call here therefore holds a lock of its own on the shared folder for its whole run. Taking turns
// isn't enough either: cargo compares dates, so a build from another worktree newer than this one's
// files counts as fresh, and its tests would run here. When the worktree changes, Sub20's own crates
// are cleaned first; the dependencies, which take the minutes, stay shared.
// shortcut: a cargo run without this script (`npx tauri build`) on the shared folder isn't noticed; give it a folder of its own.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** The target folder cargo should use, or undefined for cargo's own default. */
export function targetDir(env, platform) {
  if (env.CARGO_TARGET_DIR) return env.CARGO_TARGET_DIR;
  if (platform === "win32" && env.LOCALAPPDATA) return join(env.LOCALAPPDATA, "sub20-target");
}

function alive(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch (e) {
    return e.code !== "ESRCH";
  }
}

// A lock older than this is taken over even with a live pid: Windows reuses pids, and a holder may
// have died before writing its pid. A cold check:rust takes minutes, not an hour.
const STALE_MS = 60 * 60 * 1000;

const readPid = (folder) => {
  try {
    return readFileSync(join(folder, "pid"), "utf8");
  } catch {
    return "";
  }
};

/**
 * Takes `<dir>/sub20-cargo.lock` (a folder, made atomically) for this process, waiting while a live
 * process holds it and taking it over from a dead or stale one. `onWait` is told the holder once,
 * when waiting starts. Returns the seconds waited, or -1 on timeout.
 * @param {(holder: string) => void} [onWait]
 */
export function lock(dir, timeoutMs = Infinity, onWait = () => {}) {
  const path = join(dir, "sub20-cargo.lock");
  const start = Date.now();
  let told = false;
  mkdirSync(dir, { recursive: true });
  for (;;) {
    try {
      mkdirSync(path);
      writeFileSync(join(path, "pid"), String(process.pid));
      return (Date.now() - start) / 1000;
    } catch (e) {
      if (e.code !== "EEXIST") throw e;
    }
    const seen = readPid(path); // "" while the holder is between mkdir and write: held
    let age;
    try {
      age = Date.now() - statSync(path).mtimeMs;
    } catch {
      continue; // let go meanwhile
    }
    if ((Number(seen) > 0 && !alive(Number(seen))) || age > STALE_MS) {
      const stale = `${path}.stale-${process.pid}`;
      try {
        renameSync(path, stale);
        // Another waiter may have taken it over and locked it again since we read it: give that back.
        // shortcut: the give-back fails if a third process locked in between; fine for a few worktrees.
        if (readPid(stale) === seen) rmSync(stale, { recursive: true, force: true });
        else renameSync(stale, path);
      } catch {}
      continue;
    }
    if (!told) {
      onWait(`pid ${seen || "unknown"}; if no cargo is running, delete ${path}`);
      told = true;
    }
    if (Date.now() - start > timeoutMs) return -1;
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 250);
  }
}

export function unlock(dir) {
  const path = join(dir, "sub20-cargo.lock");
  try {
    if (Number(readFileSync(join(path, "pid"), "utf8")) === process.pid) rmSync(path, { recursive: true, force: true });
  } catch {}
}

/** Whether another worktree than `here` built in `dir` last, as far as is known. */
export function builtElsewhere(dir, here) {
  try {
    return readFileSync(join(dir, "sub20-worktree.txt"), "utf8") !== here;
  } catch {
    return true;
  }
}

/** Notes that `here` builds in `dir` from now on. */
export function noteWorktree(dir, here) {
  writeFileSync(join(dir, "sub20-worktree.txt"), here);
}

function run(cmd, args, env) {
  const r = spawnSync(cmd, args, { stdio: "inherit", env });
  if (r.error) throw r.error;
  if (r.status !== 0) process.exit(r.status ?? 1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const args = process.argv.slice(2);
  const env = { ...process.env };
  const dir = targetDir(env, process.platform);
  if (dir) env.CARGO_TARGET_DIR = dir;
  // shortcut: runs `vite build` directly (npm is npm.cmd on Windows and needs a shell), so it
  // drifts if package.json's `build` gains a step; call npm then.
  if (!existsSync("dist/index.html")) run(process.execPath, ["node_modules/vite/bin/vite.js", "build"], env);
  // fmt builds nothing; with no target folder of ours (CI, Linux) each checkout has its own.
  if (dir && args[0] !== "fmt") {
    process.on("exit", () => unlock(dir));
    const waited = lock(dir, Infinity, (holder) => console.error(`cargo.mjs: waiting for another worktree's cargo (${holder})`));
    if (waited >= 1) console.error(`cargo.mjs: waited ${Math.round(waited)} s for another worktree's cargo`);
    const here = fileURLToPath(new URL("..", import.meta.url));
    if (builtElsewhere(dir, here)) {
      console.error("cargo.mjs: another worktree built here last, so Sub20's crates are built again");
      const ours = ["sub20", "sub20-core", "sub20-plan-wasm"].flatMap((name) => ["-p", name]);
      const locked = args.filter((arg) => arg === "--locked");
      for (const profile of ["dev", "release"]) run("cargo", ["clean", "--quiet", "--profile", profile, ...ours, ...locked], env);
      noteWorktree(dir, here);
    }
  }
  run("cargo", args, env);
}
