// The window's state (`src/lib/app.svelte.ts`) on its real Tauri backend (`src/lib/tauri.ts`), with the
// shell's commands and events faked by Tauri's `mockIPC` (`e2e/fake-shell.ts`): what only the desktop does
// at start-up and on the shell's events, which the mock backend never exercises.
import { after, before, test } from "node:test";
import assert from "node:assert/strict";
import type { Page } from "playwright-core";
import { open, start, stop } from "./harness.mts";
import type { Setup } from "./fake-shell.ts";

before(start, { timeout: 120_000 });
after(stop);

const VIDEOS = String.raw`C:\Users\demo\Videos`;
const HARBOUR = `${VIDEOS}\\harbour-drone-take3.mov`;
const CLUTCH = `${VIDEOS}\\clutch-1v4-ranked.mp4`;
const STANDUP = `${VIDEOS}\\standup-recording-nov.mkv`;
const CANDLES = `${VIDEOS}\\birthday-candles.mp4`;

/** Opens the window with the faked shell loaded ahead of the app. */
async function openShell(setup: Setup = {}) {
  return open("", undefined, undefined, async (page) => {
    await page.addInitScript((s) => ((window as any).__setup = s), setup);
    // The window's own buttons are drawn on Windows alone, and CI's browser runs on Linux.
    await page.addInitScript(() => Object.defineProperty(navigator, "userAgent", { get: () => "Mozilla/5.0 (Windows NT 10.0; Win64; x64)" }));
    await page.route((url) => url.pathname === "/", async (route) => {
      const response = await route.fetch();
      const html = (await response.text()).replace(
        '<script type="module" src="/src/main.ts">',
        '<script type="module" src="/e2e/fake-shell.ts"></script><script type="module" src="/src/main.ts">',
      );
      assert.match(html, /fake-shell/, "the faked shell is in the page");
      await route.fulfill({ response, body: html });
    });
  });
}

const rows = (page: Page) => page.locator("aside li").evaluateAll((items) => items.map((li) => li.textContent ?? ""));
const selected = (page: Page) => page.locator("aside li.selected").textContent();
const saves = (page: Page): Promise<{ path: string; trim: unknown; outputName: string | null; leftOut: boolean }[][]> =>
  page.evaluate(() => (window as any).shell.calls.filter((c: any) => c.cmd === "save_bench").map((c: any) => c.args.clips));
const emit = (page: Page, event: string, payload: unknown) =>
  page.evaluate(([e, p]) => (window as any).shell.emit(e, p), [event, payload] as const);

const calls = (page: Page): Promise<string[]> => page.evaluate(() => (window as any).shell.calls.map((c: any) => c.cmd));
const BROKEN = { found: false, version: null, folder: String.raw`C:\Users\demo\old`, problem: "it did not answer within 10 seconds" };

test("the window is up before FFmpeg answers, and what it is handed meanwhile waits, saved", { timeout: 60_000 }, async () => {
  const kept = { path: HARBOUR, trim: { start: 2, end: 10 }, outputName: "kept", leftOut: false };
  const { page } = await openShell({ bench: [kept], openedWith: [CANDLES], holdFfmpeg: 1 });
  await page.getByText("Reading your videos…").waitFor();
  await emit(page, "opened", [CLUTCH]);
  // Dropped again, the saved clip is still the saved one.
  await emit(page, "tauri://drag-drop", { paths: [STANDUP, HARBOUR], position: { x: 0, y: 0 } });
  await page.keyboard.press("Control+Enter");
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  await page.getByText("Checking FFmpeg…").waitFor();
  await page.getByText("Testing encoders…").waitFor();
  assert.doesNotMatch(await page.locator("body").innerText(), /won't|not found|could not|has to be found|needed/i);
  await page.keyboard.press("Escape");
  await page.waitForTimeout(700);
  for (const cmd of ["add_videos", "compress", "encoders"]) assert.ok(!(await calls(page)).includes(cmd), `${cmd} waits for FFmpeg`);
  // The window could close now: all of it is in the saved bench.
  const early = (await saves(page)).at(-1)!;
  assert.deepEqual(early.map((c) => c.path).sort(), [CANDLES, CLUTCH, HARBOUR, STANDUP].sort());
  assert.deepEqual(early.find((c) => c.path === HARBOUR), kept);

  await page.evaluate(() => (window as any).shell.answer());
  await page.waitForFunction(() => document.querySelectorAll("aside li").length === 4);
  await page.waitForTimeout(700);
  const last = (await saves(page)).at(-1)!;
  assert.deepEqual(last.map((c) => c.path).sort(), [CANDLES, CLUTCH, HARBOUR, STANDUP].sort());
  assert.deepEqual(last.find((c) => c.path === HARBOUR), kept, "with its trim and name, whichever read it first");
  assert.ok((await calls(page)).includes("encoders") && !(await calls(page)).includes("compress"));
  await page.close();
});

test("a late answer from the FFmpeg folder used before doesn't replace the new one's", { timeout: 60_000 }, async () => {
  const { page } = await openShell({ openedWith: [CANDLES], ffmpeg: [BROKEN], holdFfmpeg: 1 });
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  await page.getByRole("button", { name: "Use FFmpeg from another folder" }).click();
  await page.locator("aside li", { hasText: "birthday-candles" }).waitFor();
  await page.evaluate(() => (window as any).shell.answer());
  await page.waitForTimeout(300);
  await page.getByText(/^ffmpeg version/).waitFor();
  assert.equal(await page.getByText("did not answer").count(), 0);
  await page.close();
});

test("a setting is saved while the FFmpeg folder chosen before it is still being asked", { timeout: 60_000 }, async () => {
  const { page } = await openShell({ holdFfmpeg: 2 });
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  await page.getByRole("button", { name: "Use FFmpeg from another folder" }).click();
  await page.getByText("Check for updates when Sub20 opens").click();
  await page.waitForTimeout(500);
  const sent = await page.evaluate(() => (window as any).shell.calls.filter((c: any) => c.cmd === "save_settings").map((c: any) => c.args.settings));
  assert.equal(sent.length, 2);
  assert.ok(sent[1].ffmpegFolder && !sent[1].checkUpdates, "both changes are in the last save");
  await page.evaluate(() => (window as any).shell.answer());
  await page.waitForFunction(() => (window as any).shell.calls.some((c: any) => c.cmd === "encoders" && c.args.refresh));
  await page.close();
});

test("every menu and number in Settings keeps what is chosen", { timeout: 60_000 }, async () => {
  const { page } = await openShell();
  const sheet = page.getByRole("dialog", { name: "Settings" });
  const openSettings = () => page.getByRole("button", { name: "Settings", exact: true }).click();
  const sent = () => page.evaluate(() => (window as any).shell.calls.filter((c: any) => c.cmd === "save_settings").map((c: any) => c.args.settings));
  // Whatever the sheet has, so a field added later is tried too.
  const fields = sheet.locator("select, input[type=number]");
  const values = () => fields.evaluateAll((all) => all.map((field) => [field.getAttribute("aria-label") ?? field.id, (field as HTMLInputElement).value]));

  await openSettings();
  await sheet.getByText("Watch a folder", { exact: false }).first().click();
  await sheet.getByText("Compress new videos straight away").click();
  await sheet.locator("#watch-originals").waitFor();
  const before = await values();
  // Real keys: what the browser gives a handler that reads its event too late depends on it.
  for (const field of await fields.all()) {
    await field.focus();
    await page.keyboard.press((await field.evaluate((f) => f.tagName)) === "SELECT" ? "End" : "ArrowUp");
    await page.keyboard.press("Tab");
  }
  const chosen = await values();
  assert.equal(chosen.length, 8);
  for (const [i, [name, value]] of chosen.entries()) assert.notEqual(value, before[i][1], `${name} was changed`);

  await page.waitForTimeout(300);
  const { parallelJobs, historyEnabled, watch } = (await sent()).at(-1);
  assert.deepEqual(
    { parallelJobs, historyEnabled, existing: watch.existing, stable: watch.stableSeconds, poll: watch.pollSeconds, profile: watch.profile, output: watch.outputMode, originals: watch.originals },
    { parallelJobs: 8, historyEnabled: false, existing: "processExisting", stable: 6, poll: 6, profile: "Smallest (AV1)", output: "folder", originals: "delete" },
  );
  await page.keyboard.press("Escape");
  await sheet.waitFor({ state: "detached" });
  await openSettings();
  assert.deepEqual(await values(), chosen);

  // Left empty, a number goes back to the saved one and nothing is sent.
  const saved = (await sent()).length;
  for (const field of await sheet.locator("input[type=number]").all()) {
    await field.focus();
    await page.keyboard.press("Control+A");
    await page.keyboard.press("Delete");
    await page.keyboard.press("Tab");
    assert.equal(await field.inputValue(), "6");
  }
  assert.equal((await sent()).length, saved);
  await page.close();
});

test("closing the window before FFmpeg answers saves the bench first", { timeout: 60_000 }, async () => {
  const kept = { path: HARBOUR, trim: { start: 2, end: 10 }, outputName: "kept", leftOut: false };
  const { page } = await openShell({ bench: [kept], openedWith: [CANDLES], holdFfmpeg: 1 });
  await page.getByText("Reading your videos…").waitFor();
  await emit(page, "tauri://drag-drop", { paths: [CLUTCH], position: { x: 0, y: 0 } });
  await page.getByRole("button", { name: "Close", exact: true }).click();
  await page.waitForFunction(() => (window as any).shell.calls.some((c: any) => c.cmd === "plugin:window|close"));
  const order = (await calls(page)).filter((cmd) => cmd === "save_bench" || cmd === "plugin:window|close");
  assert.deepEqual(order.slice(-2), ["save_bench", "plugin:window|close"]);
  const last = (await saves(page)).at(-1)!;
  assert.deepEqual(last.map((c) => c.path), [HARBOUR, CANDLES, CLUTCH]);
  assert.deepEqual(last[0], kept);
  await page.close();
});

test("clips an FFmpeg couldn't read come back once it runs, even if it fails them late", { timeout: 60_000 }, async () => {
  const kept = { path: HARBOUR, trim: { start: 2, end: 10 }, outputName: "kept", leftOut: false };
  const { page } = await openShell({ bench: [kept], openedWith: [CANDLES], ffmpeg: [BROKEN], holdRestore: true });
  await page.getByRole("heading", { name: "FFmpeg won't start" }).waitFor();
  await page.waitForFunction(() => (window as any).shell.calls.some((c: any) => c.cmd === "add_videos"));
  // It runs now, and only then does the read it was asked for before come back as a failure.
  await page.getByRole("button", { name: "Look again" }).click();
  await page.waitForFunction(() => (window as any).shell.calls.some((c: any) => c.cmd === "encoders"));
  await page.evaluate(() => (window as any).shell.release());
  await page.locator("aside li", { hasText: "kept" }).waitFor();
  await page.locator("aside li", { hasText: "birthday-candles" }).waitFor();
  assert.equal(await page.getByText("not a video").count(), 0, "it was FFmpeg, not the video");
  await page.waitForTimeout(700);
  const last = (await saves(page)).at(-1)!;
  assert.deepEqual(last.map((c) => c.path).sort(), [CANDLES, HARBOUR].sort());
  assert.deepEqual(last.find((c) => c.path === HARBOUR), kept);
  await page.close();
});

test("a clip read by a new folder's FFmpeg before that is known not to run is kept", { timeout: 60_000 }, async () => {
  const { page } = await openShell({ ffmpeg: [null, BROKEN, BROKEN], holdFfmpeg: 2 });
  await page.waitForFunction(() => (window as any).shell.calls.some((c: any) => c.cmd === "encoders"));
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  await page.getByRole("button", { name: "Use FFmpeg from another folder" }).click();
  await page.keyboard.press("Escape");
  await emit(page, "tauri://drag-drop", { paths: [CLUTCH], position: { x: 0, y: 0 } });
  await page.getByRole("heading", { name: "FFmpeg won't start" }).waitFor();
  await page.waitForTimeout(700);
  assert.deepEqual((await saves(page)).at(-1)!.map((c) => c.path), [CLUTCH]);
  assert.equal(await page.getByText("not a video").count(), 0);
  await page.getByRole("button", { name: "Look again" }).click();
  await page.locator("aside li", { hasText: "clutch" }).waitFor();
  await page.close();
});

test("an FFmpeg that won't start doesn't empty the saved bench", { timeout: 60_000 }, async () => {
  const kept = { path: HARBOUR, trim: { start: 2, end: 10 }, outputName: "kept", leftOut: false };
  const { page } = await openShell({ bench: [kept], openedWith: [CANDLES], ffmpeg: [BROKEN] });
  await page.getByRole("heading", { name: "FFmpeg won't start" }).waitFor();
  await page.waitForFunction(() => (window as any).shell.calls.filter((c: any) => c.cmd === "add_videos").length === 2);
  await page.waitForTimeout(700);
  const last = (await saves(page)).at(-1)!;
  assert.deepEqual(last.map((c) => c.path), [HARBOUR, CANDLES]);
  assert.deepEqual(last[0], kept);
  assert.equal(await page.getByText("not videos").count(), 0);
  await page.close();
});

test("a save while the saved bench comes back holds all of it, and early arrivals join after it", { timeout: 60_000 }, async () => {
  const kept = { path: HARBOUR, trim: { start: 2, end: 10 }, outputName: "kept", leftOut: false };
  const { page } = await openShell({ bench: [kept], holdRestore: true, benchedDuringBoot: [CLUTCH] });
  await page.getByRole("button", { name: "Settings" }).waitFor();
  // A clip opened while the saved bench is still being read shows, and a save now holds the clips
  // still coming back too: it writes over them in the file.
  await emit(page, "opened", [CANDLES]);
  await page.locator("aside li", { hasText: "birthday-candles" }).waitFor();
  await page.waitForTimeout(1200);
  const during = await saves(page);
  assert.ok(during.length > 0);
  for (const save of during) {
    assert.deepEqual(save.find((c) => c.path === HARBOUR), kept, "still coming back, still saved");
    assert.ok(save.some((c) => c.path === CLUTCH), "and so is the early arrival");
  }

  await page.evaluate(() => (window as any).shell.release());
  await page.locator("aside li", { hasText: "clutch-1v4" }).waitFor();
  await page.waitForFunction(() => (window as any).shell.calls.some((c: any) => c.cmd === "save_bench"));
  const order = await rows(page);
  assert.ok(order.findIndex((r) => r.includes("harbour")) < order.findIndex((r) => r.includes("clutch")), "the saved bench before the early arrival");
  assert.match((await selected(page)) ?? "", /birthday-candles/, "a benched clip doesn't take the selection");

  await page.waitForTimeout(600);
  const last = (await saves(page)).at(-1)!;
  assert.deepEqual(last.map((c) => c.path).sort(), [CANDLES, CLUTCH, HARBOUR].sort());
  assert.deepEqual(last.find((c) => c.path === HARBOUR), kept, "the saved clip keeps its trim and name");
  await page.close();
});

test("a saved clip that can't be read stays in the saved bench", { timeout: 60_000 }, async () => {
  const unread = { path: CANDLES, trim: null, outputName: null, leftOut: true };
  const { page } = await openShell({
    bench: [{ path: HARBOUR, trim: null, outputName: null, leftOut: false }, unread],
    unreadable: [CANDLES],
  });
  await page.locator("aside li", { hasText: "harbour" }).waitFor();
  await page.waitForFunction(() => (window as any).shell.calls.some((c: any) => c.cmd === "save_bench"));
  await page.waitForTimeout(600);
  const last = (await saves(page)).at(-1)!;
  assert.deepEqual(last.find((c) => c.path === CANDLES), unread);
  await page.close();
});

test("opened clips take the selection, benched ones join without it", { timeout: 60_000 }, async () => {
  const { page } = await openShell();
  await page.getByRole("button", { name: "Settings" }).waitFor();
  await emit(page, "opened", [HARBOUR]);
  await page.locator("aside li.selected", { hasText: "harbour" }).waitFor();
  await emit(page, "benched", [CLUTCH]);
  await page.locator("aside li", { hasText: "clutch-1v4" }).waitFor();
  assert.match((await selected(page)) ?? "", /harbour/);
  await emit(page, "opened", [CANDLES]);
  await page.locator("aside li.selected", { hasText: "birthday-candles" }).waitFor();
  assert.equal((await rows(page)).length, 3);
  await page.close();
});

test("job events that beat compress's reply are kept until the ids are known", { timeout: 60_000 }, async () => {
  const { page } = await openShell({ eventsBeforeReply: true });
  await page.getByRole("button", { name: "Settings" }).waitFor();
  await emit(page, "opened", [CLUTCH]);
  await page.getByLabel("Start time").waitFor();
  await page.getByRole("button", { name: /^Compress/ }).click();
  await page.locator(".status").getByText(/down from 248 MB/).waitFor({ timeout: 10_000 });
  await page.close();
});
