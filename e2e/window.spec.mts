import { after, before, describe, test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { open, shoot, start, stop } from "./harness.mts";

before(start, { timeout: 120_000 });
after(stop);

describe("the window with the demo clips (?clips)", () => {
  test("loads with no error", async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    await page.getByRole("button", { name: "Compress 3 videos", exact: true }).waitFor(); // the name, without the shortcut beside it
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("?can=lite offers only what Sub20 Lite can", async () => {
    const { page, errors } = await open("?clips&can=lite");
    await page.getByLabel("Start time").waitFor();
    assert.equal(await page.getByRole("button", { name: "History", exact: true }).count(), 0);
    await page.getByRole("button", { name: "Settings", exact: true }).click();
    await page.getByRole("dialog", { name: "Settings" }).waitFor();
    assert.equal(await page.getByRole("heading", { name: "Folder watch" }).count(), 0);
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("] and [ set the trim's end and start at the playhead", async () => {
    const { page, errors } = await open("?clips");
    const plan = page.getByRole("list", { name: "What will come out" });
    await plan.waitFor();
    assert.doesNotMatch(await plan.innerText(), / of /);
    await page.keyboard.press("9");
    await page.keyboard.press("w"); // the playhead 9 s on
    await page.keyboard.press("]");
    assert.equal(await page.getByLabel("End time").inputValue(), "0:09.0");
    await page.keyboard.press("5");
    await page.keyboard.press("b"); // back to 4 s
    await page.keyboard.press("[");
    assert.equal(await page.getByLabel("Start time").inputValue(), "0:04.0");
    assert.match(await plan.innerText(), /^5 s\s+of /);
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("s leaves the clip out of Compress, and in again", async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    await page.keyboard.press("s");
    await page.getByRole("button", { name: "Compress 2 of 3 videos", exact: true }).waitFor(); // the name, without the shortcut beside it
    await page.getByRole("button", { name: "Include", exact: true }).waitFor();
    await page.keyboard.press("s");
    await page.getByRole("button", { name: "Compress 3 videos", exact: true }).waitFor(); // the name, without the shortcut beside it
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("? opens the keys sheet, and Escape closes it and gives focus back", async () => {
    const { page, errors } = await open("?clips");
    const options = page.locator("button.options");
    await options.focus();
    await page.keyboard.press("?");
    await page.getByRole("dialog", { name: "Keyboard" }).waitFor();
    await page.keyboard.press("Escape");
    await page.getByRole("dialog", { name: "Keyboard" }).waitFor({ state: "detached" });
    assert.ok(await options.evaluate((element) => element === document.activeElement));
    assert.deepEqual(errors, []);
    await page.close();
  });
  test("CQ keeps its value while off, across Options closings, and across encoders", async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    const readOptions = () => page.evaluate(async () => {
      const url = "/src/lib/app.svelte.ts";
      const { app } = await import(url);
      return { cq: app.options.cq, cqValue: app.options.cqValue };
    });
    const openOptions = async () => {
      await page.locator("button.options").click();
      await page.getByRole("dialog", { name: "Options" }).waitFor();
      await page.getByText("More", { exact: true }).click();
    };

    await openOptions();
    const toggleText = page.getByText("Try a set quality first");
    const toggle = page.getByRole("switch", { name: "Try a set quality first" });
    const slider = page.getByLabel("Picture quality", { exact: true });
    const output = page.locator("output[for='opt-cq']");
    assert.equal(await toggle.isChecked(), false);
    assert.equal(await slider.getAttribute("min"), "1");
    assert.equal(await slider.getAttribute("max"), "51");
    assert.equal(await slider.inputValue(), "20");
    assert.equal(await slider.isDisabled(), false, "a value can be chosen before enabling CQ");

    await slider.evaluate((element) => {
      const input = element as HTMLInputElement;
      input.value = "28";
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    assert.equal(await output.innerText(), "28");
    assert.deepEqual(await readOptions(), { cq: null, cqValue: 28 });

    await toggleText.click();
    assert.deepEqual(await readOptions(), { cq: 28, cqValue: 28 });
    await toggleText.click();
    assert.deepEqual(await readOptions(), { cq: null, cqValue: 28 });

    await page.keyboard.press("Escape");
    await page.getByRole("dialog", { name: "Options" }).waitFor({ state: "detached" });
    await openOptions();
    assert.equal(await slider.inputValue(), "28");
    assert.equal(await toggle.isChecked(), false);
    await toggleText.click();
    assert.deepEqual(await readOptions(), { cq: 28, cqValue: 28 });

    await page.locator("#opt-kbps").fill("2500");
    await page.locator("#opt-kbps").press("Tab");
    assert.deepEqual(await readOptions(), { cq: null, cqValue: 28 });
    assert.equal(await toggle.isChecked(), false);
    assert.equal(await slider.isDisabled(), true);
    await page.locator("#opt-kbps").fill("");
    await page.locator("#opt-kbps").press("Tab");
    assert.equal(await toggle.isChecked(), false, "clearing fixed bitrate does not silently resume CQ");
    assert.deepEqual(await readOptions(), { cq: null, cqValue: 28 });
    await toggleText.click();
    assert.deepEqual(await readOptions(), { cq: 28, cqValue: 28 });

    await page.evaluate(async () => {
      const url = "/src/lib/app.svelte.ts";
      const { app } = await import(url);
      app.options.encoder = "h264_qsv"; // Doesn't work on the demo computer, so the CPU's runs.
    });
    assert.equal(await toggle.isChecked(), true, "the CPU encoder that takes over can do it");
    assert.equal(await slider.isDisabled(), false);

    await page.evaluate(async () => {
      const url = "/src/lib/app.svelte.ts";
      const { app } = await import(url);
      app.options.encoder = null;
      app.options.codec = "av1";
    });
    await page.waitForFunction(() => (document.querySelector("#opt-cq") as HTMLInputElement).disabled);
    assert.equal(await toggle.isDisabled(), true);
    assert.equal(await toggle.isChecked(), false, "an unsupported encoder shows CQ as off");
    assert.equal(await slider.inputValue(), "28");
    assert.deepEqual(await readOptions(), { cq: 28, cqValue: 28 });
    assert.match(await page.locator("#cq-note").innerText(), /Not available for AV1 yet/);
    await page.keyboard.press("Escape");
    await page.getByRole("dialog", { name: "Options" }).waitFor({ state: "detached" });
    await page.waitForFunction(() => {
      const text = document.querySelector("ul.plan[aria-label='What will come out']")?.textContent ?? "";
      return text.length > 0 && !text.includes(" first");
    });
    assert.doesNotMatch(await page.getByRole("list", { name: "What will come out" }).innerText(), / first/);
    assert.equal(await page.locator("ul.plan .verdict").count(), 1, "normal size fitting has a verdict");

    await page.evaluate(async () => {
      const url = "/src/lib/app.svelte.ts";
      const { app } = await import(url);
      app.options.codec = "h264";
    });
    await openOptions();
    await page.waitForFunction(() => !(document.querySelector("#opt-cq") as HTMLInputElement).disabled);
    assert.equal(await toggle.isDisabled(), false);
    assert.equal(await toggle.isChecked(), true, "CQ comes back with a supported encoder");
    await page.keyboard.press("Escape");
    await page.getByRole("dialog", { name: "Options" }).waitFor({ state: "detached" });
    await page.waitForFunction(() =>
      (document.querySelector("ul.plan[aria-label='What will come out']")?.textContent ?? "").includes("quality 28 first"),
    );
    assert.match(await page.getByRole("list", { name: "What will come out" }).innerText(), /quality 28 first/);
    assert.equal(await page.locator("ul.plan .verdict").count(), 0, "the bitrate's verdict isn't the set quality's");

    assert.deepEqual(errors, []);
    await page.close();
  });
});

// Each flag opens without error and shows what it is for. The notice flags act seconds after
// load; the wait covers their effect.
const FLAGS: [string, (page: import("playwright-core").Page) => Promise<unknown>][] = [
  ["?watch", (page) => page.getByRole("button", { name: /^Watching/ }).waitFor()],
  // ?watch benches what it finds; =compress compresses it, which the title bar counts.
  ["?watch=compress", (page) => page.getByRole("button", { name: /^Watching, compressing/ }).waitFor({ timeout: 30_000 })],
  [
    "?watch=pile",
    async (page) => {
      const question = page.getByRole("region", { name: "Clips waiting in the watched folder" });
      await question.getByText(/^12 clips are waiting in/).waitFor();
      // Settings hides the question, so it says there is one.
      await page.getByRole("button", { name: "Settings" }).click();
      await page.getByText(/12 clips are waiting: close Settings to compress or skip them\./).waitFor();
      assert.equal(await question.count(), 0);
      await page.keyboard.press("Escape");
      await question.waitFor();
      await page.getByRole("button", { name: /^Watching/ }).click();
      await page.getByText(/12 clips waiting for your answer/).waitFor();
    },
  ],
  // shortcut: the pile notice's click only refreshes the watch, which shows the same pile as ?watch=pile,
  // so this covers the open, not the click; give the click a visible effect to test it.
  ["?watch=pile-notice", (page) => page.getByRole("region", { name: "Clips waiting in the watched folder" }).waitFor()],
  // The bench notice selects the clip the watch put on the bench (the game clip, from its own
  // folder); arriving alone, it would join the demo clips without taking the selection.
  ["?clips&watch=bench-notice", (page) => page.getByRole("region", { name: "clutch-1v4-ranked.mp4" }).waitFor({ timeout: 30_000 })],
  // The results notice puts the finished clip on the bench.
  ["?watch=notice", (page) => page.locator(".status").getByText(/down from/).waitFor({ timeout: 40_000 })],
  ["?noffmpeg", (page) => page.getByRole("button", { name: "Download FFmpeg" }).waitFor()],
  ["?noffmpeg=broken", (page) => page.getByRole("heading", { name: "FFmpeg won't start" }).waitFor()],
  [
    "?noffmpeg=fail",
    async (page) => {
      await page.getByRole("button", { name: "Download FFmpeg" }).click();
      await page.getByRole("alert").filter({ hasText: "connection reset" }).waitFor();
    },
  ],
  // The window is there while FFmpeg takes its time, with the clips still to be read.
  ["?clips&slowffmpeg=2", async (page) => {
    await page.getByText("Reading your videos…").waitFor({ timeout: 1500 });
    await page.getByLabel("Start time").waitFor();
  }],
  ["?update", (page) => page.getByRole("button", { name: "Sub20 0.2.0 is out" }).waitFor()],
  ["?frame=native", async (page) => {
    await page.getByRole("button", { name: "Settings" }).waitFor();
    assert.equal(await page.getByRole("button", { name: "Minimize" }).count(), 0);
  }],
  ["", async (page) => {
    await page.getByRole("button", { name: "Minimize" }).waitFor();
    await page.getByRole("button", { name: "Or choose a folder of videos" }).waitFor();
  }],
];

describe("each mock flag opens without error", () => {
  for (const [query, shows] of FLAGS) {
    test(query || "(none)", { timeout: 60_000 }, async () => {
      const { page, errors } = await open(query);
      await shows(page);
      assert.deepEqual(errors, []);
      await page.close();
    });
  }

  const wasm = existsSync(new URL("../src/lib/web/plan.wasm", import.meta.url));
  test("?lite", { skip: !wasm && "plan.wasm isn't built (node scripts/build-plan-wasm.mjs)" }, async () => {
    const { page, errors } = await open("?lite");
    await page.getByRole("button", { name: "Settings" }).waitFor();
    await page.waitForLoadState("networkidle");
    assert.equal(await page.getByRole("button", { name: "Or choose a folder of videos" }).count(), 0, "Lite has no folders");
    assert.equal(await page.getByRole("button", { name: "History" }).count(), 0, "Lite keeps no history");
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("?lite, with a size saved twice", { skip: !wasm && "plan.wasm isn't built (node scripts/build-plan-wasm.mjs)" }, async () => {
    const { page, errors } = await open("?lite", undefined, undefined, (page) =>
      page.addInitScript(() => localStorage.setItem("sub20-lite-settings", JSON.stringify({ sizes: [20, 8, 20] }))));
    await page.getByRole("button", { name: "Settings" }).click();
    await page.getByRole("button", { name: "Remove 20 MB" }).waitFor();
    assert.deepEqual(await page.locator(".chip").allInnerTexts(), ["8 MB", "20 MB"]);
    assert.deepEqual(errors, []);
    await page.close();
  });
});

test("shoot writes both schemes at a fixed size", async () => {
  const dir = mkdtempSync(join(tmpdir(), "sub20-shots-"));
  try {
    const files = await shoot("?clips", "bench", { size: { width: 900, height: 620 }, dir });
    assert.deepEqual(files.map((file) => file.slice(dir.length + 1)), ["bench-900x620-dark.png", "bench-900x620-light.png"]);
    for (const file of files) {
      const png = readFileSync(file); // width and height sit at bytes 16 and 20 of a PNG's header
      assert.deepEqual([png.readUInt32BE(16), png.readUInt32BE(20)], [900, 620]);
    }
    assert.notDeepEqual(readFileSync(files[0]), readFileSync(files[1]));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
