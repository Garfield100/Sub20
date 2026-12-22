// The accessibility pass: axe-core (MPL-2.0, a test-only dev dependency, never shipped or edited)
// injected into the window on the mock, WCAG 2.x A and AA plus axe's best practices, in each state and both schemes.
// Known violations are listed with their reason, so only new ones fail.
import { after, before, test } from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import type { Page } from "playwright-core";
import { open, start, stop } from "./harness.mts";

const engine = createRequire(import.meta.url).resolve("axe-core/axe.min.js");
const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"];

before(start, { timeout: 120_000 });
after(stop);

/** Each state: its query, and how to get there once the window is up. */
const STATES: [string, string, (page: Page) => Promise<unknown>][] = [
  ["empty", "", (page) => page.getByRole("button", { name: "Or choose a folder of videos" }).waitFor()],
  ["no FFmpeg", "?noffmpeg", (page) => page.getByRole("button", { name: "Download FFmpeg" }).waitFor()],
  ["bench", "?clips", (page) => page.getByLabel("Start time").waitFor()],
  ["size picker", "?clips", async (page) => {
    await page.getByLabel("Start time").waitFor();
    await page.locator('button[aria-haspopup="dialog"]').click();
    await page.getByRole("dialog", { name: "Size limit" }).waitFor();
  }],
  ["refused", "?clips", async (page) => {
    await page.getByLabel("Start time").waitFor();
    await page.locator('button[aria-haspopup="dialog"]').click();
    await page.getByLabel("Another size in MB").fill("0.2");
    await page.keyboard.press("Enter");
    await page.locator(".status").getByText(/too small/).waitFor();
  }],
  ["size it can't read", "?clips", async (page) => {
    await page.getByLabel("Start time").waitFor();
    await page.locator('button[aria-haspopup="dialog"]').click();
    await page.getByLabel("Another size in MB").fill("words");
    await page.keyboard.press("Enter");
    await page.getByRole("alert").waitFor();
  }],
  ["done", "?clips", async (page) => {
    await page.getByLabel("Start time").waitFor();
    await page.getByRole("button", { name: /^Compress/ }).click();
    await page.locator(".status").getByText(/down from 612 MB/).waitFor({ timeout: 40_000 });
  }],
  ...(["Settings", "History", "Keyboard"] as const).map((title): [string, string, (page: Page) => Promise<unknown>] => [title, "?clips", async (page) => {
    await page.getByLabel("Start time").waitFor();
    if (title === "Keyboard") await page.keyboard.press("?");
    else await page.getByRole("button", { name: title, exact: true }).click();
    await page.getByRole("dialog", { name: title }).waitFor();
    await page.waitForTimeout(300);
  }]),
  ["Options", "?clips", async (page) => {
    await page.getByLabel("Start time").waitFor();
    await page.locator("button.options").click();
    await page.getByRole("dialog", { name: "Options" }).waitFor();
    // Open "More", so the selects inside it are checked too.
    await page.getByText("More", { exact: true }).click();
    await page.waitForTimeout(300);
  }],
];

/** Violations known and accepted, by rule and where (axe's CSS selector), each with its reason. */
const KNOWN: { rule: string; where: RegExp; snippet?: RegExp; reason: string }[] = [
  {
    rule: "label-content-name-mismatch",
    where: /./,
    snippet: /aria-label="\d+ [MG]B, [^"]+"/,
    reason: "the size picker's presets show 20MB (the unit in its own span, no space) and are named \"20 MB, Free\"; every visible word is in the name, axe's literal match misses the space (WCAG 2.5.3 Label in Name)",
  },
];

for (const [name, query, reach] of STATES) {
  for (const scheme of ["dark", "light"] as const) {
    test(`${name} (${scheme})`, { timeout: 90_000 }, async (t) => {
      const { page } = await open(query, undefined, scheme);
      await reach(page);
      // Let entrances finish (the empty bracket fades in over 700 ms), or contrast reads mid-fade.
      await page.evaluate(() => Promise.all(document.getAnimations().filter((a) => a.effect?.getTiming().iterations !== Infinity).map((a) => a.finished)));
      await page.addScriptTag({ path: engine });
      const found: { rule: string; where: string; message: string; snippet: string }[] = await page.evaluate(async (tags) => {
        const report = await (window as any).axe.run(document, { runOnly: { type: "tag", values: tags }, resultTypes: ["violations"] });
        return report.violations.flatMap((v: any) =>
          v.nodes.map((n: any) => ({ rule: v.id, where: n.target.join(" "), message: v.help, snippet: n.html })),
        );
      }, TAGS);
      const fresh = found.filter((v) => !KNOWN.some((k) => k.rule === v.rule && k.where.test(v.where) && (!k.snippet || k.snippet.test(v.snippet))));
      for (const v of found) t.diagnostic(`${v.rule} ${v.where} :: ${v.message} :: ${v.snippet}`);
      assert.deepEqual(fresh.map((v) => `${v.rule} ${v.where}: ${v.message}`), []);
      await page.close();
    });
  }
}
