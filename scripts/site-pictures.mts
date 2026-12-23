// Takes every picture of the app the site shows (site/src/assets/img/, drawn by Shot.astro) from the
// window itself: the mock backend, headless, with invented clips. A picture that still looks the same
// keeps its file, so `git status` afterwards lists what the app changed. No screen is captured.
//
//   node scripts/site-pictures.mts          needs `npm ci` here and in site/
//
// Look at what changed before committing it. The site's CSS cuts plan and done by position, and the words
// beside the pictures and their alt texts repeat what they show. window and window-narrow are the first
// frame of the hero's demo too: when one changes, record the demo again (scripts/demo/).
// Not taken here: site/public/share.jpg, which is composed by hand, and empty.webp, which no page shows.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import type { Page } from "playwright-core";
import { open, start, stop } from "../e2e/harness.mts";
import { box, expectFilled, LAYOUTS, onlyTheGameClip, SCALE, type Box } from "./demo/capture.mts";
import { sharp } from "./demo/cut.mts";

const IMG = resolve(import.meta.dirname, "../site/src/assets/img");

interface Picture {
  size: { width: number; height: number };
  /** Added to `?frame=native`, the frame without Windows's buttons. */
  query?: string;
  /** Brings the window to what the picture shows. */
  pose?: (page: Page) => Promise<unknown>;
  /** The part to keep, in CSS pixels; the whole window without it. */
  crop?: (page: Page) => Promise<Box>;
}

const compress = (page: Page) => page.getByRole("button", { name: /^Compress/ }).first().click();
const gameClip = (page: Page) => page.getByRole("button", { name: /clutch/ }).first().click();

/** The hero's window, posed as capture.mts poses the demo's first frame. */
const hero = (size: Picture["size"]): Picture => ({
  size,
  pose: async (page) => {
    await onlyTheGameClip(page);
    await expectFilled(page);
    await page.mouse.move(size.width * 0.62, size.height * 0.55);
  },
});

/** The size picker, without the focus ring its field opens with. */
async function picker(page: Page) {
  await page.getByRole("button", { name: /20\s*MB/ }).first().click();
  await page.locator(".picker input").blur();
}

/** The first clip at 42%, on a stopped clock, so the bar stands at the same place each time. */
async function at42(page: Page) {
  await page.clock.install();
  await page.clock.pauseAt(Date.now() + 1000);
  await compress(page);
  for (let left = 100; !/\b42%/.test((await page.locator(".status").textContent()) ?? ""); left--) {
    if (left === 0) throw new Error("the encode never showed 42%");
    await page.clock.runFor(160);
  }
}

/** Options with its last toggles in view. */
async function toggles(page: Page) {
  await page.locator("button.options").click();
  await page.locator("details", { has: page.locator(".toggles") }).evaluateAll((all) => all.forEach((d) => ((d as HTMLDetailsElement).open = true)));
}

/** History, once the watched folder's first clip is done. */
async function watched(page: Page) {
  await page.getByRole("button", { name: "History", exact: true }).click();
  await page.getByText(/^1 clip done/).waitFor({ timeout: 60_000 });
}

/** A crop of `width` by `height` whose corner is `dx`, `dy` from the corner of `selector`. */
const from = (selector: string, dx: number, dy: number, width: number, height: number) => async (page: Page) => {
  const { x, y } = await box(page.locator(selector).first());
  return { x: x + dx, y: y + dy, width, height };
};

const PICTURES: Record<string, Picture> = {
  window: hero(LAYOUTS.wide),
  "window-narrow": hero(LAYOUTS.narrow),
  size: { size: { width: 1180, height: 780 }, pose: picker, crop: from(".choices", -10, -10, 310, 243) },
  "size-narrow": { size: { width: 360, height: 700 }, pose: picker, crop: from(".choices", -7, -7, 304, 144) },
  running: { size: { width: 900, height: 640 }, pose: at42, crop: from(".bracket", -24, -170, 604, 310) },
  "running-narrow": { size: { width: 360, height: 700 }, pose: at42, crop: async (page) => ({ x: 0, y: (await box(page.locator(".bracket"))).y - 4, width: 360, height: 173 }) },
  watch: { size: { width: 1180, height: 780 }, query: "&watch=compress", pose: watched, crop: from(".sheet h2", -14, -6, 416, 183) },
  "watch-narrow": { size: { width: 340, height: 700 }, query: "&watch=compress", pose: watched, crop: from(".watch", -14, -3, 316, 128) },
  mix: { size: { width: 1180, height: 1700 }, pose: toggles, crop: from(".toggles", -12, -13, 416, 130) },
  "mix-narrow": { size: { width: 340, height: 1900 }, pose: toggles, crop: from(".toggles", -12, -13, 316, 130) },
  // Sub20 Lite on a phone, posed by the mock: Lite itself has no clips of its own to show.
  phone: { size: { width: 375, height: 812 }, query: "&clips&can=lite", pose: (page) => page.mouse.move(5, 300) },
  plan: {
    size: { width: 1180, height: 780 },
    pose: gameClip,
    crop: async (page) => {
      const { x, y, height } = await page.locator(".plan li").first().evaluate((li) => {
        const words = document.createRange();
        words.selectNodeContents(li);
        const { x, y, height } = words.getBoundingClientRect();
        return { x, y, height };
      });
      return { x, y: Math.round(y + height / 2 - 18), width: 378, height: 36 };
    },
  },
  done: {
    size: { width: 1180, height: 780 },
    pose: async (page) => {
      await gameClip(page);
      await compress(page);
      await page.locator(".result .file").waitFor({ timeout: 60_000 });
      await page.mouse.move(5, 5);
      await expectFilled(page);
    },
    crop: from(".result .file", -12, -8, 485, 90),
  },
};

async function take({ size, query = "&clips", pose, crop }: Picture): Promise<Buffer> {
  const { page, errors } = await open(`?frame=native${query}`, size, "dark", undefined, SCALE);
  if (query.includes("clips")) {
    await page.getByLabel("Start time").waitFor();
    await expectFilled(page);
  }
  // Before these have loaded the window is in the system's font, and laid out by it.
  const faces = await page.evaluate(async () => {
    const found = await Promise.all(["Hanken Grotesk Variable", "Bricolage Grotesque Variable"].map((name) => document.fonts.load(`16px "${name}"`)));
    return found.map((list) => list.length);
  });
  if (faces.includes(0)) throw new Error("the app's fonts have other names now (src/main.ts)");
  await pose?.(page);
  await page.waitForTimeout(1000); // transitions, and the clip names fitted to the font
  const shot = await page.screenshot({ clip: await crop?.(page) });
  if (errors.length) throw new Error(`the window reported errors: ${errors.join("; ")}`);
  await page.close();
  return sharp(shot).webp({ quality: 92, effort: 6 }).toBuffer();
}

/** How far two pictures of one size differ, 0 to 255: the most a colour does once every 8 by 8 pixels are one,
 *  which evens out what compressing them changed. */
async function apart(a: Buffer, b: Buffer): Promise<number> {
  const { width, height } = await sharp(a).metadata();
  const other = await sharp(b).metadata();
  if (other.width !== width || other.height !== height) throw new Error(`it is ${other.width}x${other.height} now, not ${width}x${height}: the site's CSS goes by its size. Delete the file to take it at the new one`);
  const [was, now] = await Promise.all([a, b].map((file) => sharp(file).removeAlpha().resize(Math.round(width / 8), Math.round(height / 8), { fit: "fill" }).raw().toBuffer()));
  return was.reduce((most, value, i) => Math.max(most, Math.abs(value - now[i])), 0);
}
// Measured: at most 6 for the same picture at another quality, and from 14 for one digit or a slightly lighter grey.
// shortcut: a change under this keeps the old file; delete the file first to have it taken anyway.
const SAME = 8;

await start();
try {
  await Promise.all(Object.entries(PICTURES).map(async ([name, picture]) => {
    const file = join(IMG, `${name}.webp`);
    try {
      const now = await take(picture);
      const by = existsSync(file) ? await apart(readFileSync(file), now) : 255;
      if (by >= SAME) writeFileSync(file, now);
      console.log(`${name}: ${by >= SAME ? "changed" : "the same"} (${by} of 255)`);
    } catch (error) {
      throw new Error(`${name}: ${error instanceof Error ? error.message : error}`, { cause: error });
    }
  }));
} finally {
  await stop();
}
