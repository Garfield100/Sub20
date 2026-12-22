// Makes the README's pictures from the window itself: the mock backend at the desktop app's smallest
// window (900x620), headless, with invented clips. Nothing is drawn onto the app but the pointer, which a
// headless browser leaves out, and the demo's last beat is chat.html, as on the site.
//
//   node scripts/demo/readme.mts TEMP
//
// writes docs/demo.gif (and demo-narrow.gif for phones, demo.webp for people who ask for less motion),
// and docs/img/: trim.gif and one still per feature. TEMP holds the frames. Needs `cd site && npm ci`.
// Each GIF plays twice and stops.
import { spawnSync } from "node:child_process";
import { mkdirSync, rmSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import type { Page } from "playwright-core";
import { open, start, stop } from "../../e2e/harness.mts";
import { box, centre, drawPointer, expectFilled, FPS, glide, LAYOUTS, onlyTheGameClip, record, recorder, SCALE, type Box } from "./capture.mts";
import { compose, sharp } from "./cut.mts";

const docs = resolve(import.meta.dirname, "../../docs");
const WINDOW = LAYOUTS.readme;
/** The GIFs' pixels to a CSS pixel: sharper on a high-density screen than 1, and a third smaller than 2. */
const SHARP = 1.5;
/** Every feature picture is this wide, so they line up down the page and stay readable on a phone. */
const WIDTH = 620;
/** Where the stage starts, right of the clip list, for the trim and paste pictures. */
const STAGE = 272;

/** The filmstrip arrives a frame at a time: wait for the ones there, then for the rest. */
const settle = async (page: Page) => {
  await expectFilled(page);
  await page.waitForTimeout(1500);
};

/** A GIF with a palette of its own, played twice. `input` is what comes before the filter. */
function gif(input: string[], filter: string, fps: number, out: string) {
  const palette = `fps=${fps},${filter},split[a][b];[a]palettegen=max_colors=256:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle`;
  const run = spawnSync("ffmpeg", ["-v", "error", "-y", ...input, "-filter_complex", palette, "-loop", "1", out], { encoding: "utf8" });
  if (run.status !== 0) throw new Error(run.stderr);
  report(out);
}
const report = (file: string) => console.log(`${file}: ${(statSync(file).size / 1024).toFixed(0)} KiB`);

/** Part of the window as a still, at twice the pixels. */
async function still(page: Page, name: string, clip: Box) {
  const out = join(docs, "img", `${name}.webp`);
  await sharp(await page.screenshot({ clip })).webp({ quality: 88 }).toFile(out);
  report(out);
}

async function demo(temp: string) {
  await record(temp, ["readme", "narrow"]);
  for (const [layout, name] of [["readme", "demo"], ["narrow", "demo-narrow"]] as const) {
    const { width, height } = LAYOUTS[layout];
    const { lossless } = await compose(temp, temp, layout, width * SHARP, height * SHARP);
    // The last frame is held, so the GIF rests on the finished fade and not a step before it.
    gif(["-i", lossless], "tpad=stop=6:stop_mode=clone", 12, join(docs, `${name}.gif`));
  }
  const poster = join(docs, "demo.webp");
  await sharp(join(temp, "readme", "poster.png")).webp({ quality: 88 }).toFile(poster);
  report(poster);
}

/** Both handles dragged in on the drone clip, the row under them saying what comes out. */
async function trim(temp: string) {
  const { page } = await open("?clips", WINDOW, "dark", undefined, SCALE);
  await settle(page);
  const start = await box(page.getByRole("slider", { name: "Start of the part to keep" }));
  const end = await box(page.getByRole("slider", { name: "End of the part to keep" }));
  const rail = end.x - start.x;
  let at = { x: 580, y: 300 };
  await page.mouse.move(at.x, at.y);
  await drawPointer(page);
  await page.evaluate(() => (document.getElementById("demo-pointer")!.style.opacity = "1"));
  const dir = join(temp, "trim");
  rmSync(dir, { recursive: true, force: true });
  const rec = await recorder(page, dir);
  await rec.hold(0.6);
  for (const [handle, by] of [[start, 0.3], [end, -0.25]] as const) {
    const from = centre(handle);
    at = await glide(page, rec, at, from, 0.5);
    await page.mouse.down();
    at = await glide(page, rec, at, { x: from.x + rail * by, y: from.y }, 1.1);
    await page.mouse.up();
    await rec.hold(0.3);
  }
  await rec.hold(1.4);
  await page.close();
  const crop = `crop=${WIDTH * SCALE}:${440 * SCALE}:${STAGE * SCALE}:${104 * SCALE},scale=${WIDTH * SHARP}:-2:flags=lanczos`;
  gif(["-framerate", String(FPS), "-i", join(dir, "%05d.jpg")], crop, 15, join(docs, "img", "trim.gif"));
}

async function stills() {
  // The size picker over the window's foot, with one clip: Compress is short then, and stays out of the picture.
  let { page } = await open("?clips", WINDOW, "dark", undefined, SCALE);
  await onlyTheGameClip(page);
  await settle(page);
  await page.getByRole("button", { name: /20\s*MB/ }).first().click();
  await page.waitForTimeout(400);
  await still(page, "sizes", { x: 0, y: 290, width: WIDTH, height: 330 });
  await page.close();

  // Three videos under way: one done, two compressing, the game clip shown.
  ({ page } = await open("?clips", WINDOW, "dark", undefined, SCALE));
  await settle(page);
  await page.getByText(/^clutch-1v/).first().click();
  await page.getByRole("button", { name: /^Compress/ }).click();
  await page.getByText("1 of 3 done").waitFor({ timeout: 60_000 });
  await page.waitForTimeout(300);
  await still(page, "several", { x: 0, y: 36, width: WIDTH, height: 240 });

  // The finished clip, ready to copy or drag.
  await page.getByRole("button", { name: /^Copy/ }).waitFor({ timeout: 60_000 });
  await settle(page);
  await still(page, "paste", { x: STAGE, y: 362, width: WIDTH, height: 180 });
  await page.close();

  // The folder watch, on, in Settings, over the clip it has just found.
  ({ page } = await open("?watch", { width: 900, height: 900 }, "dark", undefined, SCALE));
  await page.getByLabel("Start time").waitFor({ timeout: 60_000 });
  await settle(page);
  await page.getByRole("button", { name: /Settings/ }).click();
  const heading = page.getByRole("heading", { name: "Folder watch" });
  await heading.evaluate((e) => e.scrollIntoView({ block: "start" }));
  await page.waitForTimeout(400);
  const top = await box(heading);
  const folder = await box(page.getByRole("button", { name: "Change" }).first());
  await still(page, "watch", { x: WINDOW.width - WIDTH, y: top.y - 14, width: WIDTH, height: folder.y + folder.height + 14 - (top.y - 14) });
  await page.close();
}

const temp = process.argv[2];
if (!temp) throw new Error("usage: node scripts/demo/readme.mts TEMP");
mkdirSync(join(docs, "img"), { recursive: true });
await start();
try {
  await stills();
  await trim(temp);
  await demo(temp);
} finally {
  await stop();
}
