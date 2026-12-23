// Builds the planner for WebAssembly (crates/plan-wasm) and puts it where
// Sub20 Lite loads it from: src/lib/web/plan.wasm (not committed). Needs the
// target once: `rustup target add wasm32-unknown-unknown`.

import { execFileSync } from "node:child_process";
import { copyFileSync, statSync, utimesSync } from "node:fs";
import { join } from "node:path";

// Always this checkout's own folder: in one shared between worktrees, another's planner can count as fresh.
execFileSync("cargo", ["build", "-p", "sub20-plan-wasm", "--release", "--target", "wasm32-unknown-unknown", "--target-dir", "target"], {
  stdio: "inherit",
});
const built = join("target", "wasm32-unknown-unknown", "release", "sub20_plan_wasm.wasm");
const placed = join("src", "lib", "web", "plan.wasm");
copyFileSync(built, placed);
// The copy keeps the date of a build that had nothing to do, and the planner spec goes by it.
utimesSync(placed, new Date(), new Date());
console.log(`${placed}: ${Math.round(statSync(placed).size / 1024)} KB`);
