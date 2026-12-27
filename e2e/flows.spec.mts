// The window's main flows on the mock, end to end. With E2E_SHOTS set, each flow also leaves
// screenshots of its states in .shots/ (both schemes, 1180×780 and 900×620) for the UI critique.
import { after, before, describe, test } from "node:test";
import assert from "node:assert/strict";
import type { Page } from "playwright-core";
import { open, snap, start, stop } from "./harness.mts";

before(start, { timeout: 120_000 });
after(stop);

const shots = !!process.env.E2E_SHOTS;
const shot = (page: Page, name: string) => (shots ? snap(page, name) : Promise.resolve([]));
const status = (page: Page) => page.locator(".status").innerText();

/** Tabs `presses` times, judging each newly focused control's ring with `contrast.ring`. */
async function rings(page: Page, presses: number): Promise<{ seen: number; switches: number; missing: string[] }> {
  const seen = new Set<string>();
  const missing: string[] = [];
  for (let i = 0; i < presses; i++) {
    await page.keyboard.press("Tab");
    const ring = await page.evaluate(() => {
      const el = document.activeElement as HTMLElement | null;
      if (!el || el === document.body) return null;
      const what = `${el.getAttribute("role") ?? el.tagName.toLowerCase()} ${el.getAttribute("aria-label") ?? el.parentElement?.textContent?.trim().slice(0, 30)}`;
      return { what, ratio: (window as any).contrast.ring(el) as number };
    });
    if (ring && !seen.has(ring.what)) {
      seen.add(ring.what);
      if (ring.ratio < 3) missing.push(`${ring.what} (${ring.ratio.toFixed(2)}:1)`);
    }
  }
  return { seen: seen.size, switches: [...seen].filter((what) => what.startsWith("switch ")).length, missing };
}

/** Contrast helpers, put into the page as `window.contrast`: WCAG's ratio, computed colours parsed
 * (rgb() and the color(srgb …) that color-mix() computes to), box-shadows split, and the ground: the
 * first opaque background at or above an element. */
const CONTRAST = String.raw`window.contrast = (() => {
  const rgb = (text) => {
    const n = text.match(/[\d.]+/g).map(Number);
    if (text.startsWith("color(")) return [n[0] * 255, n[1] * 255, n[2] * 255, n[3] ?? 1];
    return [n[0], n[1], n[2], n[3] ?? 1];
  };
  const lum = ([r, g, b]) => {
    const l = (v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; };
    return 0.2126 * l(r) + 0.7152 * l(g) + 0.0722 * l(b);
  };
  const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
  const ground = (el) => {
    for (; el; el = el.parentElement) {
      const c = rgb(getComputedStyle(el).backgroundColor);
      if (c[3] === 1) return c;
    }
    return rgb(getComputedStyle(document.body).backgroundColor);
  };
  const shadows = (text) => text === "none" ? [] : text.split(/,(?![^(]*\))/).map((one) => {
    const colour = one.match(/(rgba?|color)\([^)]*\)/)[0];
    const lengths = one.replace(colour, "").match(/-?[\d.]+px/g).map(parseFloat);
    const c = rgb(colour);
    return { rgb: c, alpha: c[3], spread: lengths[3] ?? 0, inset: one.includes("inset") };
  });
  // The weakest contrast of the focused element's ring, judged at four points just outside it, on
  // whatever is drawn there. A picture may be any colour, so over one only a keyline counts.
  const ring = (el) => {
    const drawn = el instanceof HTMLInputElement && el.type === "checkbox" && el.nextElementSibling ? el.nextElementSibling : el;
    const s = getComputedStyle(drawn);
    if (s.outlineStyle === "none" || parseFloat(s.outlineWidth) === 0) return 0;
    const colour = rgb(s.outlineColor);
    const keyline = Math.max(0, ...shadows(s.boxShadow).filter((k) => k.spread >= 4).map((k) => ratio(colour, k.rgb)));
    const r = drawn.getBoundingClientRect();
    const d = parseFloat(s.outlineOffset) + parseFloat(s.outlineWidth) / 2;
    const [x, y] = [(r.left + r.right) / 2, (r.top + r.bottom) / 2];
    const points = [[r.left - d, y], [r.right + d, y], [x, r.top - d], [x, r.bottom + d]];
    const pictures = [...document.querySelectorAll("img, video, canvas")].filter((p) => p.checkVisibility());
    return Math.min(...points.map(([px, py]) => {
      const inside = (b) => px >= b.left && px <= b.right && py >= b.top && py <= b.bottom;
      // The topmost thing there; pictures ignore the pointer, so one counts when it lies under
      // that thing (a sheet over the stage hides the stage's pictures).
      const under = document.elementsFromPoint(px, py).find((e) => !el.contains(e) && !drawn.contains(e)) ?? document.body;
      if (pictures.some((p) => inside(p.getBoundingClientRect()) && (under === p || under.contains(p)))) return keyline;
      return Math.max(ratio(colour, ground(under)), keyline);
    }));
  };
  return { rgb, ratio, ground, shadows, ring };
})();`;

describe("first run", () => {
  test("the empty window offers the drop bracket", async () => {
    const { page, errors } = await open("");
    await page.getByRole("button", { name: "Or choose a folder of videos" }).waitFor();
    await shot(page, "empty");
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("without FFmpeg it offers the download, and says why it failed", async () => {
    const { page, errors } = await open("?noffmpeg=fail");
    const download = page.getByRole("button", { name: "Download FFmpeg" });
    await download.waitFor();
    await shot(page, "noffmpeg");
    await download.click();
    const said = page.getByRole("alert").filter({ hasText: "connection reset" });
    await said.waitFor();
    await page.getByRole("button", { name: "Try again" }).waitFor();
    // The message ends at the cause: the button under it already says Try again.
    assert.doesNotMatch(await said.innerText(), /try again/i);
    await shot(page, "noffmpeg-failed");
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("an FFmpeg that won't start says so once, with the fix and no exit code", async () => {
    const { page, errors } = await open("?noffmpeg=broken");
    await page.getByRole("heading", { name: "FFmpeg won't start" }).waitFor();
    const notice = page.locator(".notice");
    const words = await notice.innerText();
    assert.match(words, /found FFmpeg in C:\\Users\\you\\scoop\\shims/);
    assert.match(words, /but it won't run. Download FFmpeg below, or reinstall the one you have./);
    // One story: not "needed first" over "it found FFmpeg", and no hex code to search for.
    assert.doesNotMatch(words, /needed first|0x[0-9A-F]|exit code/i);
    await page.getByRole("button", { name: "Download FFmpeg" }).waitFor();
    // The code is kept for a bug report, where the screen says it is.
    await page.getByRole("button", { name: "Settings", exact: true }).click();
    await page.getByRole("button", { name: "Copy diagnostics" }).waitFor();
    await page.keyboard.press("Escape");
    await shot(page, "noffmpeg-broken");
    assert.deepEqual(errors, []);
    await page.close();
  });
});

describe("a clip from bench to Discord", () => {
  test("the plan names the bitrate the encode will use", async () => {
    const { page, errors } = await open("?clips");
    await page.getByRole("button", { name: /birthday-candles/ }).first().click();
    const planned = page.getByRole("list", { name: "What will come out" });
    const shows = (text: string) => planned.getByText(text, { exact: true }).waitFor();
    const setSize = async (mb: string) => {
      await page.getByRole("button", { name: /size limit/ }).click();
      await page.getByLabel("Another size in MB").fill(mb);
      await page.keyboard.press("Enter");
    };
    // 46.2 MB in 18.6 s is about 20.2 Mbps, which the graphics card gets 1.5 times of, not 1 GB's 450.
    await setSize("1024");
    await shows("H.264, 30.3 Mbps");
    // The CPU's encoder gets 2.5 times, and the plan follows the encoder switched off in Settings.
    await page.getByRole("button", { name: "Settings", exact: true }).click();
    await page.getByRole("dialog").getByRole("switch", { name: /^H\.264/ }).first().press("Space");
    await page.keyboard.press("Escape");
    await shows("H.264, 50.5 Mbps");
    // Switched on again while the clip compresses: canceled, it shows the graphics card's plan.
    await page.getByRole("button", { name: /^Compress/ }).click();
    await page.getByRole("button", { name: /^Cancel/ }).first().waitFor();
    await page.getByRole("button", { name: "Settings", exact: true }).click();
    await page.getByRole("dialog").getByRole("switch", { name: /^H\.264/ }).first().press("Space");
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: /^Cancel/ }).first().click();
    await planned.getByText("Canceled", { exact: true }).waitFor();
    await shows("H.264, 30.3 Mbps");
    // A clip that needs the whole size is planned to fill it.
    await setSize("20");
    await shows("H.264, 8.7 Mbps");
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("a result whose picture stops under its sound says that, not that it ends early", { timeout: 60_000 }, async () => {
    const { page, errors } = await open("?clips&short=picture");
    await page.getByRole("button", { name: /^Compress/ }).click();
    const said = page.locator(".status").getByText(/The picture stops 43\.\d s before the end\. The video may be damaged\. The original is kept\./);
    await said.waitFor({ timeout: 40_000 });
    await shot(page, "picture-stops");
    await page.getByRole("button", { name: "History", exact: true }).click();
    await page.getByRole("dialog").getByText(/, picture stops early$/).first().waitFor();
    await page.keyboard.press("Escape");
    await page.getByRole("slider", { name: /start/i }).first().press("PageUp");
    await page.getByRole("button", { name: "Cut", exact: true }).click();
    await said.waitFor({ state: "detached" });
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("a trim that begins in a gap says that it may start with the wrong picture", { timeout: 60_000 }, async () => {
    const { page, errors } = await open("?clips&short=start");
    await page.getByRole("button", { name: /^Compress/ }).click();
    await page.locator(".status").getByText(/^The trim begins where .* may start with the wrong picture\. The original is kept\.$/).waitFor({ timeout: 40_000 });
    await page.getByRole("button", { name: "History", exact: true }).click();
    await page.getByRole("dialog").getByText(/, may start with the wrong picture$/).first().waitFor();
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("a result cut short by its source says so until it is cut", { timeout: 60_000 }, async () => {
    const { page, errors } = await open("?clips&short");
    await page.getByRole("button", { name: /^Compress/ }).click();
    const said = page.locator(".status").getByText(/^The result ends 43\.\d s early\./);
    await said.waitFor({ timeout: 40_000 });
    await shot(page, "ends-early");
    await page.getByRole("button", { name: "History", exact: true }).click();
    await page.getByRole("dialog").getByText(/, ends early$/).first().waitFor();
    await page.keyboard.press("Escape");
    // Once cut, its length is the one that was asked for.
    await page.getByRole("slider", { name: /start/i }).first().press("PageUp");
    await page.getByRole("button", { name: "Cut", exact: true }).click();
    await said.waitFor({ state: "detached" });
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("sound that can't be read is said before and after", { timeout: 60_000 }, async () => {
    const { page, errors } = await open("?clips&sound");
    await page.getByLabel("Start time").waitFor();
    const facts = (text: string) => page.locator(".stage header").getByText(text).waitFor();
    await facts("its sound can't be read");
    const inOptions = async (choose: () => Promise<unknown>) => {
      await page.locator("button.options").click();
      await choose();
      await page.keyboard.press("Escape");
    };
    const soundOnly = async () => {
      await page.getByText("More", { exact: true }).click();
      await page.getByRole("switch", { name: /^Keep only the sound/ }).press("Space");
    };
    await inOptions(soundOnly);
    await page.locator(".status").getByText("so there is none to save").waitFor();
    await inOptions(soundOnly);
    await page.getByRole("list", { name: "What will come out" }).waitFor();
    await page.getByRole("button", { name: /^Compress/ }).click();
    const said = "Sub20 can't read this video's sound, so the result has none.";
    await page.locator(".status").getByText(said).waitFor({ timeout: 40_000 });
    await shot(page, "sound-lost");
    // With the sound turned off nobody asked for it, so nothing is said.
    await inOptions(() => page.getByRole("radio", { name: "None", exact: true }).click());
    await page.locator(".status").getByText(said).waitFor({ state: "detached" });
    await inOptions(() => page.getByRole("radio", { name: "AAC", exact: true }).click());
    // The game clip keeps its two readable tracks, and its result says nothing of the kind.
    await page.getByRole("button", { name: /clutch-1v4-ranked/ }).first().click();
    await facts("2 sound tracks, mixed, 1 sound track can't be read");
    assert.equal(await page.locator(".status").getByText(said).count(), 0);
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("adding, trimming by mouse, compressing, the result and Cut", { timeout: 90_000 }, async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    await shot(page, "bench");

    // Trim by dragging the end handle a third of the way back.
    const end = page.getByRole("slider", { name: "End of the part to keep" });
    const box = (await end.boundingBox())!;
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.mouse.down();
    await page.mouse.move(box.x - 200, box.y + box.height / 2, { steps: 8 });
    await page.mouse.up();
    assert.match(await status(page), /\sof 1 min 12 s/);
    await page.getByRole("button", { name: "Keep all of it" }).waitFor();
    await shot(page, "trimmed");

    await page.getByRole("button", { name: /^Compress/ }).click();
    await page.locator(".status").getByText(/^Compressing on the/).waitFor();
    await page.getByRole("button", { name: "Cancel all" }).waitFor();
    // One percentage on screen, the clip's: the dock gives the count and its bar.
    assert.doesNotMatch(await page.getByRole("progressbar", { name: "All videos" }).innerText(), /%/);
    await shot(page, "compressing");

    await page.locator(".status").getByText(/down from 612 MB/).waitFor({ timeout: 40_000 });
    await page.getByRole("button", { name: /^Copy/ }).waitFor();
    await shot(page, "done");

    // The result's own trim: what Cut keeps, then Cut.
    await page.getByRole("group", { name: "Preview" }).getByRole("button", { name: "Result" }).click();
    await page.keyboard.press("5");
    await page.keyboard.press("w");
    await page.keyboard.press("]");
    const keeps = page.getByRole("list", { name: "What the cut keeps" });
    assert.match(await keeps.innerText(), /^5 s\s+of /);
    await shot(page, "cut");
    await page.getByRole("button", { name: "Cut", exact: true }).click();
    await keeps.waitFor({ state: "detached" });
    await page.locator(".status").getByText(/down from 612 MB/).waitFor();
    // The result's end pushed into its start stops half a second past it; more presses don't walk both back.
    const cutStart = page.getByRole("slider", { name: "Start of the part to keep" });
    const cutEnd = page.getByRole("slider", { name: "End of the part to keep" });
    await cutStart.focus();
    await page.keyboard.press("Shift+ArrowRight");
    await page.keyboard.press("Shift+ArrowRight");
    const from = Number(await cutStart.getAttribute("aria-valuenow"));
    assert.equal(from, 2, "the start a second on, twice");
    await cutEnd.focus();
    await page.keyboard.press("Home");
    for (let i = 0; i < 3; i++) await page.keyboard.press("PageDown");
    assert.equal(Number(await cutStart.getAttribute("aria-valuenow")), from, "the cut's start didn't move");
    assert.equal(Number(await cutEnd.getAttribute("aria-valuenow")), from + 0.5, "the cut's end stops half a second past it");
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("a size too small for the clip is refused, with the fix", async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    await page.locator('button[aria-haspopup="dialog"]').click();
    await page.getByRole("dialog", { name: "Size limit" }).waitFor();
    await shot(page, "size-picker");
    await page.getByLabel("Another size in MB").fill("0.2");
    await page.keyboard.press("Enter");
    await page.locator(".status").getByText(/too small/).waitFor();
    assert.match(await status(page), /0\.2 MB is too small for 72 seconds of video: it holds 22 seconds at most\. Trim it shorter or raise the size\./);
    await shot(page, "refused");
    assert.deepEqual(errors, []);
    await page.close();
  });
});

describe("the clip list", () => {
  /** Each row's top and height, in list order. */
  const boxes = (page: Page) =>
    page.locator("aside li").evaluateAll((rows) => rows.map((li) => [Math.round(li.getBoundingClientRect().top), Math.round(li.getBoundingClientRect().height)]));

  for (const size of [{ width: 1180, height: 780 }, { width: 900, height: 620 }]) {
    test(`rows hold still while a handle moves, at ${size.width}×${size.height}`, async () => {
      const { page, errors } = await open("?clips", size);
      await page.getByLabel("Start time").waitFor();
      const before = await boxes(page);
      const end = page.getByRole("slider", { name: "End of the part to keep" });
      const box = (await end.boundingBox())!;
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.mouse.down();
      for (let step = 1; step <= 6; step++) {
        await page.mouse.move(box.x - step * 40, box.y + box.height / 2);
        assert.deepEqual(await boxes(page), before, `a row moved at step ${step}`);
      }
      await page.mouse.up();
      assert.match(await page.locator("aside li.selected .line").innerText(), /^0:\d\d of 1:12$/);
      assert.deepEqual(await boxes(page), before);
      assert.deepEqual(errors, []);
      await page.close();
    });
  }

  test("a long name is cut in the middle, so its end still shows", async () => {
    const { page, errors } = await open("?clips", { width: 900, height: 620 });
    await page.getByLabel("Start time").waitFor();
    const rows = () =>
      page.locator("aside li").evaluateAll((items) =>
        items.map((li) => {
          const head = li.querySelector(".head")!;
          const tail = li.querySelector(".tail")!;
          const buttons = li.querySelector(".actions")!.getBoundingClientRect();
          return {
            text: li.querySelector(".name .whole")!.textContent,
            shown: head.textContent! + tail.textContent!,
            selected: li.classList.contains("selected"),
            // In fractions of a pixel, the head's characters against its box: over by any of it,
            // text-overflow cuts one more and leaves the gap.
            headFits: (() => {
              const range = document.createRange();
              range.selectNodeContents(head);
              return range.getBoundingClientRect().width <= head.getBoundingClientRect().width + 0.01;
            })(),
            headWidth: head.getBoundingClientRect().width,
            // What is left of the head's box after its last character shows as space before the tail.
            gap: tail.getBoundingClientRect().left - head.getBoundingClientRect().right,
            tailWhole: tail.scrollWidth <= tail.clientWidth,
            // The selected row shows its buttons; its name ends before them.
            clear: !li.classList.contains("selected") || tail.getBoundingClientRect().right <= buttons.left,
          };
        }),
      );
    const check = async (where: string) => {
      const seen = await rows();
      for (const row of seen) {
        assert.ok(row.tailWhole, `${where}: the end of ${row.text}, with its extension, shows whole`);
        assert.ok(row.clear, `${where}: ${row.text} runs under the buttons`);
        assert.ok(row.headFits, `${where}: ${row.text}'s head is cut to fit (${row.shown})`);
        assert.ok(Math.abs(row.gap) < 0.5, `${where}: no gap before ${row.text}'s tail (${row.gap}px, ${row.shown})`);
        if (!row.selected) assert.ok(row.headWidth >= 40, `${where}: the start of ${row.text} shows`);
      }
      return seen;
    };
    const first = await check("900 wide");
    assert.equal(first[0].text, "harbour-drone-take3.mov", "the whole name is in the row, for screen readers and search");
    assert.ok(first[0].selected && first[0].shown.includes("…") && first[0].shown.endsWith("ke3.mov"), `at 900 wide the selected row's name is cut in the middle (${first[0].shown})`);
    // The audit's case: 1180 wide. Then the selection moves, and the buttons with it.
    await page.setViewportSize({ width: 1180, height: 780 });
    await page.waitForTimeout(100);
    await check("1180 wide");
    await page.locator("aside li").nth(1).click();
    await page.waitForTimeout(100);
    await check("the second clip selected");
    // Finished rows, where the audit saw "harb…  ke3.mov".
    await page.locator("aside li").nth(0).click();
    await page.getByRole("button", { name: /^Compress/ }).click();
    await page.getByRole("button", { name: "Clear finished" }).waitFor({ timeout: 60000 });
    await check("finished");
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("clips refused for the size are said in the count", async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    await page.locator('button[aria-haspopup="dialog"]').click();
    await page.getByLabel("Another size in MB").fill("0.2");
    await page.keyboard.press("Enter");
    await page.locator(".status").getByText(/too small/).waitFor();
    await page.keyboard.press("Escape");
    const count = page.locator("aside .count");
    await count.filter({ hasText: "too long" }).waitFor();
    assert.equal(await count.innerText(), "1 of 1 to compress, 2 too long");
    assert.equal(await page.locator("aside .all").evaluate((el) => el.getBoundingClientRect().height < 40), true, "the count fits one line");
    assert.deepEqual(await page.locator("aside li .line.warn").allInnerTexts(), ["Too long", "Too long"]);
    assert.equal(await page.getByRole("button", { name: /^harbour-drone-take3.mov/ }).count(), 1, "a screen reader hears the name in one piece");
    assert.deepEqual(errors, []);
    await page.close();
  });
});

describe("results the window lets go", () => {
  // Lite holds each result in memory or on disk until `forget`; the mock records the calls instead.
  test("Compress again, Remove and Clear finished forget a result, and only once it isn't shown", { timeout: 60_000 }, async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    await page.evaluate(async () => {
      const url = "/src/lib/mock.ts"; // the module the window already loaded, so the spy is on its backend
      const { mockBackend } = await import(url);
      const forgot: string[] = ((window as any).forgot = []);
      mockBackend.forget = async (path: string) => void forgot.push(path);
    });
    const forgot = (): Promise<string[]> => page.evaluate(() => (window as any).forgot);

    await page.getByRole("button", { name: /^Compress/ }).click();
    await page.getByRole("button", { name: "Clear finished" }).waitFor({ timeout: 40_000 });
    const names = await page.getByRole("button", { name: /^Remove / }).evaluateAll((all) => all.map((b) => b.getAttribute("aria-label")!.slice(7)));
    assert.equal(names.length, 3);
    const row = (name: string) => page.locator("aside li", { hasText: name }).locator("button.pick");
    await row(names[1]).click(); // another clip shown: nothing is let go
    await row(names[0]).click();
    assert.deepEqual(await forgot(), []);

    await page.getByRole("button", { name: "Compress again" }).click();
    assert.equal((await forgot()).length, 1);
    await page.getByRole("button", { name: `Remove ${names[0]}` }).click(); // ready again: no result to forget
    await page.getByRole("button", { name: `Remove ${names[1]}` }).click();
    assert.equal((await forgot()).length, 2);
    await page.getByRole("button", { name: "Clear finished" }).click();
    const all = await forgot();
    assert.equal(all.length, 3);
    assert.equal(new Set(all).size, 3, "each result once");
    assert.deepEqual(errors, []);
    await page.close();
  });
});

describe("the sheets", () => {
  for (const [opener, title, name] of [
    ["Settings", "Settings", "settings"],
    ["History", "History", "history"],
    ["options", "Options", "options"],
  ] as const) {
    test(`${title} opens as a dialog and Escape closes it`, async () => {
      const { page, errors } = await open("?clips");
      await page.getByLabel("Start time").waitFor();
      const button = opener === "options" ? page.locator("button.options") : page.getByRole("button", { name: opener, exact: true });
      await button.click();
      const sheet = page.getByRole("dialog", { name: title });
      await sheet.waitFor();
      await page.waitForTimeout(300); // the slide-in
      await shot(page, name);
      await page.keyboard.press("Escape");
      await sheet.waitFor({ state: "detached" });
      assert.ok(await button.evaluate((element) => element === document.activeElement), "focus back on the opener");
      assert.deepEqual(errors, []);
      await page.close();
    });
  }
});

describe("a screen reader's path", () => {
  test("the clip list is a named landmark, and the default profile a named radio group", async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    await page.getByRole("complementary", { name: "Videos" }).getByRole("button", { name: /clutch-1v4-ranked/ }).first().waitFor();
    await page.getByRole("button", { name: "Settings" }).click();
    const group = page.getByRole("radiogroup", { name: "Default profile" });
    await group.waitFor();
    assert.ok((await group.getByRole("radio").count()) > 0, "the profiles' radios are in it");
    assert.deepEqual(errors, []);
    await page.close();
  });

  // Plan 3's screen-reader line, as far as a spec reaches: each sheet is a modal that holds focus,
  // with the window behind it inert, and every choice works from the keyboard alone.
  const inside = (page: Page) => page.evaluate(() => !!document.activeElement?.closest("[role=dialog]"));
  const inert = (page: Page) => page.evaluate(() => (document.querySelector("main") as HTMLElement).inert);

  for (const title of ["Settings", "History", "Options", "Keyboard"] as const) {
    test(`${title} holds Tab inside, with the window behind it inert`, async () => {
      const { page, errors } = await open("?clips");
      await page.getByLabel("Start time").waitFor();
      const opener =
        title === "Options" ? page.locator("button.options")
        : title === "Keyboard" ? page.getByRole("button", { name: /^Compress/ })
        : page.getByRole("button", { name: title, exact: true });
      await opener.focus();
      await page.keyboard.press(title === "Keyboard" ? "?" : "Enter");
      const sheet = page.getByRole("dialog", { name: title });
      await sheet.waitFor();
      assert.equal(await inert(page), true, "the window behind the sheet is inert");
      const stops = await sheet.evaluate((el) =>
        [...el.querySelectorAll<HTMLElement>("button, a[href], input, select, textarea, summary, [tabindex]:not([tabindex='-1'])")].filter(
          (s) => s.tabIndex >= 0 && !s.matches(":disabled") && s.getClientRects().length > 0 && !s.closest("details:not([open]) > :not(summary)"),
        ).length,
      );
      for (const key of ["Tab", "Shift+Tab"]) {
        for (let i = 0; i < stops + 2; i++) {
          await page.keyboard.press(key);
          assert.ok(await inside(page), `${key} ${i + 1} of ${stops + 2} left the sheet`);
        }
      }
      await page.keyboard.press("Escape");
      await sheet.waitFor({ state: "detached" });
      assert.equal(await inert(page), false, "the window is live again");
      assert.ok(await opener.evaluate((el) => el === document.activeElement), "focus back on the opener");
      assert.deepEqual(errors, []);
      await page.close();
    });
  }

  test("the size picker works by keyboard alone, and focus comes back to the size", async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    const figure = page.locator('button[aria-haspopup="dialog"]');
    const picker = page.getByRole("dialog", { name: "Size limit" });
    const field = page.getByLabel("Another size in MB");
    const focused = async (el: typeof figure) => el.evaluate((e) => e === document.activeElement);

    await figure.focus();
    await page.keyboard.press("Enter");
    await picker.waitFor();
    assert.ok(await focused(field), "opening puts the cursor in Another size");
    await page.keyboard.type("50");
    await page.keyboard.press("Enter");
    await picker.waitFor({ state: "detached" });
    assert.match(await figure.innerText(), /50\s*MB/);
    assert.ok(await focused(figure), "a typed size gives focus back to the size");

    await page.keyboard.press("Enter");
    await picker.waitFor();
    await page.keyboard.press("Shift+Tab");
    const preset = await page.evaluate(() => document.activeElement?.getAttribute("aria-label"));
    assert.match(preset ?? "", /^\d+ [MG]B/, "Shift+Tab reaches the presets");
    await page.keyboard.press("Enter");
    await picker.waitFor({ state: "detached" });
    assert.ok(await focused(figure), "a preset gives focus back to the size");
    assert.equal(await figure.getAttribute("aria-expanded"), "false");

    await page.keyboard.press("Enter");
    await picker.waitFor();
    await page.keyboard.press("Escape");
    await picker.waitFor({ state: "detached" });
    assert.ok(await focused(figure), "Escape gives focus back to the size");

    await page.keyboard.press("Enter");
    await picker.waitFor();
    await page.keyboard.press("Tab");
    await picker.waitFor({ state: "detached" });
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("a size typed with a comma or a unit is taken, and one that can't be read is kept and explained", async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    const figure = page.locator('button[aria-haspopup="dialog"]');
    const picker = page.getByRole("dialog", { name: "Size limit" });

    await figure.click();
    const field = page.getByLabel("Another size in MB");
    await field.fill("9,5x");
    await field.press("Enter");
    const alert = picker.getByRole("alert");
    assert.match(await alert.innerText(), /can't read that as a size/);
    assert.equal(await field.inputValue(), "9,5x", "what was typed stays");
    assert.equal(await field.getAttribute("aria-invalid"), "true");
    assert.equal(await field.getAttribute("aria-describedby"), await alert.getAttribute("id"));
    assert.ok(await field.evaluate((e) => e === document.activeElement), "the cursor stays in the field");
    await shot(page, "size-problem");

    await field.press("Backspace");
    await alert.waitFor({ state: "detached" });
    await field.press("Enter");
    await picker.waitFor({ state: "detached" });
    assert.match(await figure.innerText(), /9\.5\s*MB/);

    await figure.click();
    await field.fill("2 gb");
    await field.press("Enter");
    await picker.waitFor({ state: "detached" });
    assert.match(await figure.innerText(), /2\s*GB/);
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("Settings adds a size typed with a comma, once, and explains one it can't read", async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    await page.getByRole("button", { name: "Settings", exact: true }).click();
    const sheet = page.getByRole("dialog", { name: "Settings" });
    const field = sheet.getByLabel("Add a size in MB");
    const added = sheet.getByRole("button", { name: "Remove 9.5 MB" });

    await field.fill("9,5");
    await field.press("Enter");
    await added.waitFor();
    assert.equal(await field.inputValue(), "");
    await field.fill("9.5 MB");
    await field.press("Enter");
    await page.waitForFunction(() => !document.querySelector<HTMLInputElement>(".add")!.value);
    assert.equal(await added.count(), 1);

    await field.fill("60 GB");
    await field.press("Enter");
    const alert = sheet.getByRole("alert");
    assert.equal(await alert.innerText(), "The largest size is 50 GB.");
    assert.equal(await field.inputValue(), "60 GB", "what was typed stays");
    assert.equal(await field.getAttribute("aria-invalid"), "true");
    assert.equal(await field.getAttribute("aria-describedby"), await alert.getAttribute("id"));
    await shot(page, "settings-size-problem");
    await field.fill("60");
    await alert.waitFor({ state: "detached" });
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("Options' number fields take a comma for thousands", async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    await page.locator("button.options").click();
    const sheet = page.getByRole("dialog", { name: "Options" });
    await sheet.getByText("More", { exact: true }).click();
    await sheet.getByRole("button", { name: "Set a width and height limit" }).click();
    for (const [name, typed, read] of [["Fixed bitrate", "2,500", "2500"], ["Largest width", "1,920", "1920"], ["Largest height", "1,080", "1080"]] as const) {
      const field = sheet.getByLabel(name);
      await field.fill(typed);
      await field.press("Tab");
      assert.equal(await field.inputValue(), read, name);
    }
    await page.keyboard.press("Escape");
    await sheet.waitFor({ state: "detached" });
    assert.match(await page.locator('button[aria-haspopup="dialog"]').innerText(), /2500\s*kbps/);
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("the size picker offers Discord's four limits, a server boost being 100 MB", async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    await page.locator('button[aria-haspopup="dialog"]').click();
    const picker = page.getByRole("dialog", { name: "Size limit" });
    await picker.waitFor();
    const presets = await picker.locator("button[aria-label]").evaluateAll((els) => els.map((e) => e.getAttribute("aria-label")));
    assert.deepEqual(presets, ["20 MB, Free", "50 MB, Nitro Basic", "100 MB, Server boost", "1 GB, Nitro"]);
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("a result larger than its source doesn't say it is down from it", { timeout: 60_000 }, async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    await page.locator('button[aria-haspopup="dialog"]').click();
    // The mock fills the size, so the 612 MB clip comes out larger at 1 GB.
    await page.getByRole("dialog", { name: "Size limit" }).getByRole("button", { name: "1 GB, Nitro" }).click();
    await page.getByRole("button", { name: /^Compress/ }).click();
    await page.getByRole("button", { name: /^Copy/ }).waitFor({ timeout: 40_000 });
    assert.match(await page.locator(".result .size").innerText(), /^\s*995 MB\s*$/);
    assert.equal(await page.locator(".stage [aria-live]").innerText(), "Done: 995 MB.");
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("every one-of-a-few choice moves with the arrow keys", async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    const groups: string[] = [];
    for (const title of ["Options", "Settings"] as const) {
      if (title === "Options") await page.locator("button.options").click();
      else await page.getByRole("button", { name: title, exact: true }).click();
      const sheet = page.getByRole("dialog", { name: title });
      await sheet.waitFor();
      if (title === "Options") await sheet.getByText("More", { exact: true }).click();
      // Segmented's groups (role=radio buttons); the profiles' native radios move with the arrow keys by themselves.
      const names = await sheet.getByRole("radiogroup").evaluateAll((all) => all.filter((g) => g.querySelector("[role=radio]")).map((g) => g.getAttribute("aria-label") ?? ""));
      for (const name of names) {
        const group = sheet.getByRole("radiogroup", { name, exact: true });
        const checked = () => group.locator("[role=radio][aria-checked=true]").innerText();
        const enabled = await group.locator("[role=radio]:not(:disabled)").count();
        const was = await checked();
        await group.locator("[role=radio][aria-checked=true]").focus();
        await page.keyboard.press("ArrowRight");
        const moved = await checked();
        if (enabled > 1) assert.notEqual(moved, was, `${name}: ArrowRight moved the choice`);
        assert.equal(await page.evaluate(() => document.activeElement?.getAttribute("aria-checked")), "true", `${name}: focus follows the choice`);
        await page.keyboard.press("ArrowLeft");
        assert.equal(await checked(), was, `${name}: ArrowLeft brought it back`);
        assert.equal(await group.locator("[role=radio][tabindex='0']").count(), 1, `${name}: one tab stop`);
        groups.push(name);
      }
      await page.keyboard.press("Escape");
      await sheet.waitFor({ state: "detached" });
    }
    assert.ok(groups.length >= 5, `radio groups checked: ${JSON.stringify(groups)}`);
    assert.deepEqual(errors, []);
    await page.close();
  });
});

describe("what a screen reader hears", () => {
  // The stage's live region says changes of state, never the figures that move twice a second,
  // and the plan once the handles rest (P2-T9's audit, finding 1).
  test("the status line speaks only when something changes", { timeout: 60_000 }, async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    await page.evaluate(() => {
      const live = document.querySelector(".stage [aria-live], [aria-live].unseen")!;
      const said: string[] = ((window as any).said = []);
      new MutationObserver(() => {
        const words = live.textContent!.trim();
        if (words && said.at(-1) !== words) said.push(words);
      }).observe(live, { subtree: true, childList: true, characterData: true });
    });
    const said = () => page.evaluate(() => [...(window as any).said] as string[]);
    await page.waitForTimeout(1000);
    assert.deepEqual(await said(), [], "nothing is said when a clip is shown");

    const handle = page.getByRole("slider", { name: "Start of the part to keep" });
    await handle.focus();
    for (let i = 0; i < 5; i++) {
      await page.keyboard.press("ArrowRight");
      await page.waitForTimeout(60);
    }
    await page.waitForTimeout(1500);
    const trimmed = await said();
    assert.equal(trimmed.length, 1, `five steps, said: ${JSON.stringify(trimmed)}`);
    assert.match(trimmed[0], /of 1 min 12 s, 1080p, H\.264, [\d.]+ Mbps\. Should look/);

    // Back where it started: said too, though the trim is the one the clip was shown with.
    await page.locator(".status").getByRole("button", { name: "Keep all of it" }).click();
    await page.waitForTimeout(1500);
    assert.match((await said()).at(-1)!, /^1 min 12 s, 1080p, /);

    const before = (await said()).length;
    await page.getByRole("button", { name: /^Compress/ }).click();
    await page.locator(".status").getByText(/down from 612 MB/).waitFor({ timeout: 40_000 });
    await page.waitForTimeout(300);
    const compressed = (await said()).slice(before);
    assert.ok(compressed.length <= 6, `said ${compressed.length} times: ${JSON.stringify(compressed)}`);
    assert.ok(compressed.some((words) => /^Compressing on the /.test(words)), JSON.stringify(compressed));
    assert.ok(!compressed.some((words) => /%|left/.test(words)), `a figure was said: ${JSON.stringify(compressed)}`);
    assert.match(compressed.at(-1)!, /^Done: [\d.]+ MB, down from 612 MB\.$/);

    // Compress again and Cancel change the state with no trim: each is said at once.
    await page.locator(".status").getByRole("button", { name: "Compress again" }).click();
    await page.waitForTimeout(300);
    assert.match((await said()).at(-1)!, /^1 min 12 s, 1080p, /);
    await page.getByRole("button", { name: /^Compress 1 video/ }).click();
    await page.locator(".status").getByRole("button", { name: "Cancel" }).click();
    await page.waitForTimeout(300);
    assert.match((await said()).at(-1)!, /^Canceled\. 1 min 12 s, /);
    assert.deepEqual(errors, []);
    await page.close();
  });
});

describe("keyboard only", () => {
  test("Page Up and Page Down move a handle a twentieth of a long recording, and stop at the ends and the other handle", async () => {
    // A folder on the mock holds all four demo clips, the 30-minute recording (1,840 s) among them: a page is a twentieth, 92 s.
    const { page, errors } = await open("");
    await page.getByRole("button", { name: "Or choose a folder of videos" }).click();
    await page.locator("aside li button", { hasText: "standup-recording-nov" }).click();
    const start = page.getByRole("slider", { name: "Start of the part to keep" });
    const end = page.getByRole("slider", { name: "End of the part to keep" });
    await page.waitForFunction(() => document.querySelector('[aria-label="End of the part to keep"]')?.getAttribute("aria-valuenow") === "1840");
    const at = async (handle: typeof start) => Number(await handle.getAttribute("aria-valuenow"));
    const press = async (handle: typeof start, key: string, times = 1) => {
      await handle.focus();
      for (let i = 0; i < times; i++) await page.keyboard.press(key);
    };

    await press(end, "PageDown");
    assert.equal(await at(end), 1748, "a page back from the end");
    await press(end, "PageUp", 2);
    assert.equal(await at(end), 1840, "stops at the end of the video");

    await press(start, "PageUp");
    assert.equal(await at(start), 92, "a page on from the start");
    await press(start, "PageDown", 2);
    assert.equal(await at(start), 0, "stops at the start of the video");

    // Twenty-five pages would cross the whole video: the start stops at the end handle.
    await press(end, "PageDown", 10);
    const held = await at(end);
    await press(start, "PageUp", 25);
    // Half a second short of it (MIN_KEEP), however many more presses: the end isn't pushed along.
    assert.equal(await at(start), held - 0.5, "the start stops half a second short of the end");
    assert.equal(await at(end), held, "the end didn't move");
    const stopped = await at(start);
    await press(end, "PageDown", 25);
    assert.equal(await at(end), stopped + 0.5, "the end stops half a second past the start");
    assert.equal(await at(start), stopped, "the start didn't move");
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("Tab reaches Compress, and Enter compresses", { timeout: 60_000 }, async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    assert.equal(await page.evaluate(() => document.activeElement?.closest("aside") ?? null), null, "nothing in the list takes focus on load");
    const stops: string[] = [];
    let tabs = 0;
    while (tabs < 60) {
      tabs++;
      await page.keyboard.press("Tab");
      const at = await page.evaluate(() => {
        const el = document.activeElement!;
        return { primary: el.matches("button.primary"), row: el.closest("aside ul li")?.querySelector(".whole")?.textContent ?? null, selected: !!el.closest("li.selected") };
      });
      if (at.primary) break;
      if (at.row !== null) stops.push(`${at.row}${at.selected ? " (selected)" : ""}`);
    }
    assert.deepEqual(stops, ["harbour-drone-take3.mov (selected)"], "the clip list is one Tab stop, the selected row");
    // Every stop on the way shows where focus is.
    await shot(page, "keyboard-compress");
    console.log(`# Tab presses from load to Compress: ${tabs}`);
    // 27 with three clips before the list became one stop (docs/critique/ui.md 6).
    assert.ok(tabs <= 16, `Compress is ${tabs} Tab presses from load`);
    const compress = page.locator("button.primary");
    assert.match((await compress.locator("kbd").innerText()).trim(), /^(Ctrl\+Enter|⌘ Return)$/, "the shortcut shows on the button");
    assert.match((await compress.getAttribute("aria-keyshortcuts")) ?? "", /Enter/);
    await compress.focus();
    await page.keyboard.press("Enter");
    await page.getByRole("button", { name: "Cancel all" }).waitFor();
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("the clip list is one stop: arrows move in it, Delete and F2 keep focus", async () => {
    const { page, errors } = await open("?clips");
    await page.getByLabel("Start time").waitFor();
    const focused = () =>
      page.evaluate(() => {
        const el = document.activeElement!;
        return { row: el.closest("aside ul li")?.querySelector(".whole")?.textContent ?? el.tagName, onSelected: !!el.closest("li.selected") };
      });
    const first = page.locator("aside li.selected button.pick");
    await first.focus();
    await page.keyboard.press("ArrowDown");
    assert.deepEqual(await focused(), { row: "clutch-1v4-ranked.mp4", onSelected: true }, "focus moves with the selection");
    await page.keyboard.press("k");
    assert.deepEqual(await focused(), { row: "harbour-drone-take3.mov", onSelected: true });
    await page.keyboard.press("Tab");
    assert.equal(await page.evaluate(() => document.activeElement?.textContent?.trim()), "Add videos", "Tab leaves the list in one press");
    await page.keyboard.press("Shift+Tab");
    assert.deepEqual(await focused(), { row: "harbour-drone-take3.mov", onSelected: true }, "Shift+Tab comes back to the selected row");
    await page.keyboard.press("F2");
    assert.equal(await page.evaluate(() => document.activeElement?.getAttribute("aria-label")), "Name of the result", "F2 leaves focus in the name");
    await page.keyboard.press("Escape");
    assert.deepEqual(await focused(), { row: "harbour-drone-take3.mov", onSelected: true }, "closing the name returns to the row");
    await page.keyboard.press("F2");
    await page.keyboard.type("harbour-final");
    await page.keyboard.press("Enter");
    await page.locator("aside li", { hasText: "harbour-final.mp4" }).waitFor();
    assert.deepEqual(await focused(), { row: "harbour-final.mp4", onSelected: true }, "Enter returns to the row too");
    await page.keyboard.press("Delete");
    await page.locator("aside li", { hasText: "harbour-final" }).waitFor({ state: "detached" });
    assert.deepEqual((await focused()).onSelected, true, "after Delete focus is on the newly selected row");
    assert.deepEqual(errors, []);
    await page.close();
  });

  // A ring shows when it stands out from what is drawn around it (3:1, WCAG's non-text contrast),
  // or when a keyline of its own does (over the video, where a frame may be any colour).
  for (const scheme of ["dark", "light"] as const) {
    test(`every focusable control shows a visible focus ring, ${scheme}`, async () => {
      const { page } = await open("?clips", undefined, scheme);
      await page.getByLabel("Start time").waitFor();
      await page.addScriptTag({ content: CONTRAST });
      const window = await rings(page, 40);
      assert.ok(window.seen >= 15, `only ${window.seen} controls reached`);
      // Settings holds the switches.
      await page.getByRole("button", { name: "Settings", exact: true }).click();
      await page.getByRole("dialog").waitFor();
      const sheet = await rings(page, 60);
      assert.ok(sheet.switches >= 1, `no switch reached in Settings`);
      assert.deepEqual([...window.missing, ...sheet.missing], []);
      await page.close();
    });
  }

  test("the Original and Result switch shows its focus ring over the video, light", { timeout: 60_000 }, async () => {
    const { page } = await open("?clips", undefined, "light");
    await page.getByLabel("Start time").waitFor();
    await page.getByRole("button", { name: "Compress 3 videos" }).click();
    const result = page.getByRole("group", { name: "Preview" }).getByRole("button", { name: "Result" });
    await result.waitFor({ timeout: 40_000 });
    await page.addScriptTag({ content: CONTRAST });
    // A key first, so the focus that follows counts as the keyboard's (:focus-visible).
    await page.keyboard.press("Shift");
    await result.focus();
    const ratio = await result.evaluate((el) => (window as any).contrast.ring(el) as number);
    assert.ok(ratio >= 3, `Result's ring is ${ratio.toFixed(2)}:1`);
    await page.close();
  });

  test("the drop ring over a full list shows on the light ground", async () => {
    const { page, errors } = await open("?clips", undefined, "light");
    await page.getByLabel("Start time").waitFor();
    await page.addScriptTag({ content: CONTRAST });
    // Files held over the window: what a drag from the system sets.
    await page.evaluate(async () => {
      const url = "/src/lib/app.svelte.ts"; // the module the window already loaded
      const { app } = await import(url);
      app.dragging = true;
    });
    await page.locator("main.over").waitFor();
    // The ring against what it is drawn over, just inside each edge of the window.
    const found = await page.evaluate(() => {
      const c = (window as any).contrast;
      const ring = c.rgb(getComputedStyle(document.querySelector("main")!).outlineColor);
      const [w, h] = [innerWidth, innerHeight];
      const points = { top: [w / 2, 1], left: [1, h / 2], right: [w - 2, h / 2], bottom: [w / 2, h - 2] };
      return Object.entries(points).map(([edge, [x, y]]) => [edge, c.ratio(ring, c.ground(document.elementFromPoint(x, y)))] as const);
    });
    for (const [edge, ratio] of found) assert.ok(ratio >= 3, `the ring at the ${edge} is ${ratio.toFixed(2)}:1`);
    assert.deepEqual(errors, []);
    await page.close();
  });

  test("the yellow progress shows on the light ground", { timeout: 60_000 }, async () => {
    const { page, errors } = await open("?clips", undefined, "light");
    await page.getByLabel("Start time").waitFor();
    await page.addScriptTag({ content: CONTRAST });
    await page.getByRole("button", { name: /^Compress/ }).click();
    await page.locator("footer .bar span").waitFor();
    await page.locator("li .meter").first().waitFor();
    await page.locator(".busy .bracket").waitFor();
    // Each fill's outer colour (its edge where it has one) against what it sits on.
    const found = await page.evaluate(() => {
      const c = (window as any).contrast;
      const edge = (el: Element, colour: string) => {
        const inset = c.shadows(getComputedStyle(el).boxShadow).find((k: { inset: boolean; alpha: number }) => k.inset && k.alpha === 1);
        return inset ? inset.rgb : c.rgb(colour);
      };
      const of = (selector: string, colour: (s: CSSStyleDeclaration) => string) => {
        const el = document.querySelector(selector);
        if (!el) return [selector, -1] as const;
        return [selector, c.ratio(edge(el, colour(getComputedStyle(el))), c.ground(el.parentElement))] as const;
      };
      return [
        of("footer .bar span", (s) => s.backgroundColor),
        of("li .meter", (s) => s.backgroundColor),
        of(".busy .bracket", (s) => s.borderTopColor),
      ];
    });
    for (const [what, ratio] of found) assert.ok(ratio >= 3, `${what} is ${ratio.toFixed(2)}:1 on its ground`);
    await shot(page, "progress");
    assert.deepEqual(errors, []);
    await page.close();
  });
});
