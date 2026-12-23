// Small display helpers (`format.ts`).
import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { readFileSync } from "node:fs";
import { DISCORD_TIERS, NAME_TAIL, baseName, bitrate, clock, discordTier, engineOf, folderOf, megabytes, nameParts, parseClock, plain, plural, readSize, readWhole, remaining, resolution, sizeName, sizeParts, span } from "./format.ts";

describe("clock", () => {
  it("formats minutes and hours with rounded tenths", () => {
    assert.equal(clock(83.46), "1:23.5");
    assert.equal(clock(3725), "1:02:05.0");
    assert.equal(clock(83.96, false), "1:23");
  });

  it("carries rounded tenths into the next minute or hour", () => {
    assert.equal(clock(59.96), "1:00.0");
    assert.equal(clock(3599.96), "1:00:00.0");
  });

  it("displays zero for zero, negative and non-finite seconds", () => {
    assert.equal(clock(0), "0:00.0");
    assert.equal(clock(-1), "0:00.0");
    assert.equal(clock(NaN), "0:00.0");
    assert.equal(clock(Infinity, false), "0:00");
  });
});

describe("parseClock", () => {
  it("reads seconds and colon-separated times", () => {
    assert.equal(parseClock("90"), 90);
    assert.equal(parseClock(" 1:30 "), 90);
    assert.equal(parseClock("0:01:30.5"), 90.5);
    assert.equal(parseClock("0"), 0);
    assert.equal(parseClock("1:00"), 60);
    assert.equal(parseClock("1:00:00"), 3600);
  });

  it("rejects empty, malformed, negative and non-finite times", () => {
    for (const time of ["", "1::30", "1:2:3:4", "words", "-1", "1:-30", "NaN", "Infinity"]) {
      assert.equal(parseClock(time), null, `invalid time ${JSON.stringify(time)}`);
    }
  });
});

describe("span", () => {
  it("describes lengths in seconds, minutes and hours", () => {
    assert.equal(span(26.8), "26.8 s");
    assert.equal(span(72), "1 min 12 s");
    assert.equal(span(3840), "1 h 4 min");
  });

  it("formats zero and whole minutes or hours", () => {
    assert.equal(span(0), "0 s");
    assert.equal(span(60), "1 min");
    assert.equal(span(3600), "1 h");
  });

  it("shows zero for negative and non-finite lengths", () => {
    for (const length of [-1, -3600, NaN, Infinity, -Infinity]) assert.equal(span(length), "0 s", String(length));
  });
});

describe("remaining", () => {
  it("describes the final seconds and rounds estimates to five seconds", () => {
    assert.equal(remaining(0), "a few seconds left");
    assert.equal(remaining(4.9), "a few seconds left");
    assert.equal(remaining(5), "about 5 s left");
    assert.equal(remaining(62), "about 60 s left");
  });

  it("switches to minutes at 90 seconds and hours at one hour", () => {
    assert.equal(remaining(89), "about 90 s left");
    assert.equal(remaining(90), "about 2 min left");
    assert.equal(remaining(3600), "about 1 h left");
    assert.equal(remaining(4800), "about 1.3 h left");
  });

  it("reads negative and non-finite times as zero", () => {
    for (const time of [-1, -3600, NaN, Infinity, -Infinity]) assert.equal(remaining(time), "a few seconds left", String(time));
  });
});

describe("nameParts", () => {
  it("keeps the end of a long name, where recorders put the date", () => {
    const name = "Counter-strike 2 2026.11.20 - 18.04.31.02.DVR.mp4";
    const [head, tail] = nameParts(name);
    assert.equal(head + tail, name);
    assert.equal(tail.length, NAME_TAIL);
    assert.equal(tail, "DVR.mp4");
  });

  it("splits a short name no further than its middle", () => {
    assert.deepEqual(nameParts("clip.mp4"), ["clip", ".mp4"]);
    assert.deepEqual(nameParts("a"), ["a", ""]);
    assert.deepEqual(nameParts(""), ["", ""]);
    assert.deepEqual(nameParts("🎮🎮🎮🎮"), ["🎮🎮", "🎮🎮"], "by character, not UTF-16 unit");
  });
});

describe("Discord's tiers", () => {
  it("name the limits Discord sets: a server boost gives 100 MB, nothing gives 500", () => {
    assert.equal(discordTier(20), "Free");
    assert.equal(discordTier(50), "Nitro Basic");
    assert.equal(discordTier(100), "Server boost");
    assert.equal(discordTier(1024), "Nitro");
    assert.equal(discordTier(500), null);
  });

  it("are the sizes the engine offers, so the picker names every preset", () => {
    const rust = readFileSync(new URL("../../crates/core/src/settings.rs", import.meta.url), "utf8");
    const sizes = /pub const DISCORD_SIZES: \[f64; 4\] = \[([^\]]+)\]/.exec(rust)?.[1].split(",").map(Number);
    assert.deepEqual(sizes, Object.keys(DISCORD_TIERS).map(Number));
  });
});

describe("plain", () => {
  it("drops trailing zeros and a bare point", () => {
    assert.equal(plain(9.7), "9.7");
    assert.equal(plain(10), "10");
    assert.equal(plain(0), "0");
    assert.equal(plain(100, 2), "100", "zeros before the point stay");
    assert.equal(plain(1.5, 2), "1.5");
    assert.equal(plain(0.1 + 0.2), "0.3", "float noise is rounded away");
  });
});

describe("readSize", () => {
  it("takes a point or a comma, and MB or GB after it", () => {
    for (const [text, mb] of [
      ["9.5", 9.5], ["9,5", 9.5], [" 20 ", 20], [".5", 0.5], [",5", 0.5], ["9.", 9], ["0,125", 0.125], ["1.125", 1.125],
      ["20MB", 20], ["9,5 mb", 9.5], ["1 GB", 1024], ["1,5gb", 1536], ["1024", 1024], ["50 GB", 51200],
    ] as const) assert.deepEqual(readSize(text), { mb }, JSON.stringify(text));
  });

  it("says what is wrong with anything else", () => {
    for (const text of ["", "words", "-5", "1.2.3", "1,000,000", "20 KB", "1e3", "0x10", "Infinity", ".", "MB", "20 30"]) {
      assert.match(readSize(text).problem ?? "", /^Sub20 can't read that as a size\./, JSON.stringify(text));
    }
    assert.match(readSize("0").problem ?? "", /more than 0/);
    assert.match(readSize("0,0 GB").problem ?? "", /more than 0/);
    assert.match(readSize("51201").problem ?? "", /largest size is 50 GB/);
    assert.match(readSize("51 GB").problem ?? "", /largest size is 50 GB/);
  });

  it("asks when a comma could mean thousands", () => {
    assert.equal(readSize("1,024").problem, "1,024 could mean 1024 or 1.024. Type it without a comma.");
    assert.equal(readSize("1,500 MB").problem, "1,500 could mean 1500 or 1.500. Type it without a comma.");
  });
});

describe("readWhole", () => {
  it("takes a comma or a point as grouping thousands, never as a fraction", () => {
    for (const [text, number] of [
      ["2500", 2500], [" 720 ", 720], ["2,500", 2500], ["2.500", 2500], ["1,280", 1280], ["12,000", 12000], ["2,500,000", 2500000],
    ] as const) assert.equal(readWhole(text), number, JSON.stringify(text));
  });

  it("reads nothing else, so a slip isn't taken for another number", () => {
    for (const text of ["", " ", "0", "-5", "words", "2,5", "2.5", "1,00", "2,5000", "0,500", "1280.5", "1,234.567", "1,234.5", "2500k", "1e3", "Infinity", ","]) {
      assert.equal(readWhole(text), null, JSON.stringify(text));
    }
  });
});

describe("sizeParts and sizeName", () => {
  it("show a limit in MB, and in GB only at whole multiples of 1024 MB", () => {
    assert.deepEqual(sizeParts(20), { value: "20", unit: "MB" });
    assert.deepEqual(sizeParts(1024), { value: "1", unit: "GB" });
    assert.deepEqual(sizeParts(2048), { value: "2", unit: "GB" });
    assert.equal(sizeName(20), "20 MB");
    assert.equal(sizeName(1024), "1 GB");
  });

  it("keep MB for anything between the whole gigabytes", () => {
    assert.deepEqual(sizeParts(1000), { value: "1000", unit: "MB" }, "1000 is not 1 GB here, though megabytes() says GB from 1000");
    assert.deepEqual(sizeParts(1536), { value: "1536", unit: "MB" });
    assert.deepEqual(sizeParts(0.5), { value: "0.5", unit: "MB" });
  });
});

describe("megabytes", () => {
  const MB = 1024 * 1024;
  it("counts 1 MB as 1024 × 1024 bytes and keeps fewer digits as the number grows", () => {
    assert.equal(megabytes(20 * MB), "20 MB");
    assert.equal(megabytes(9.7 * MB), "9.7 MB");
    assert.equal(megabytes(0.5 * MB), "0.5 MB");
    assert.equal(megabytes(150.4 * MB), "150 MB");
    assert.equal(megabytes(100 * MB), "100 MB");
    assert.equal(megabytes(10 * MB), "10 MB");
  });

  it("goes to KB below a tenth of a megabyte, never to 0", () => {
    assert.equal(megabytes(0.1 * MB), "0.1 MB");
    assert.equal(megabytes(50 * 1024), "50 KB");
    assert.equal(megabytes(0), "1 KB");
    assert.equal(megabytes(100), "1 KB");
  });

  it("switches to GB at 1000 MB, while sizeParts waits for 1024", () => {
    assert.equal(megabytes(999 * MB), "999 MB");
    assert.equal(megabytes(1000 * MB), "0.98 GB");
    assert.equal(megabytes(1024 * MB), "1 GB");
    assert.equal(megabytes(2560 * MB), "2.5 GB");
  });
});

describe("bitrate", () => {
  it("says kbps below a megabit and Mbps from it", () => {
    assert.equal(bitrate(640), "640 kbps");
    assert.equal(bitrate(2936), "2.9 Mbps");
    assert.equal(bitrate(1000), "1 Mbps");
    assert.equal(bitrate(8000), "8 Mbps");
  });

  it("rounds kbps to whole numbers, and 999.6 reads as 1000 kbps", () => {
    assert.equal(bitrate(640.4), "640 kbps");
    assert.equal(bitrate(999.6), "1000 kbps");
  });
});

describe("resolution", () => {
  it("names the short side, for landscape and portrait alike", () => {
    assert.equal(resolution(1280, 720), "720p");
    assert.equal(resolution(1920, 1080), "1080p");
    assert.equal(resolution(720, 1280), "720p");
    assert.equal(resolution(1080, 1080), "1080p");
  });

  it("is empty when a side is unknown", () => {
    assert.equal(resolution(0, 720), "");
    assert.equal(resolution(1280, 0), "");
  });
});

describe("plural", () => {
  it("says one of a thing and the rest in the plural", () => {
    assert.equal(plural(1, "clip"), "1 clip");
    assert.equal(plural(0, "clip"), "0 clips");
    assert.equal(plural(2, "clip"), "2 clips");
    assert.equal(plural(2, "entry", "entries"), "2 entries");
    assert.equal(plural(1, "entry", "entries"), "1 entry");
  });
});

describe("baseName and folderOf", () => {
  it("split a Windows path and a Unix path alike", () => {
    assert.equal(baseName("C:\\Users\\demo\\Videos\\clip.mp4"), "clip.mp4");
    assert.equal(baseName("/home/demo/clip.mp4"), "clip.mp4");
    assert.equal(baseName("C:/Users/demo/clip.mp4"), "clip.mp4", "a mix of both");
    assert.equal(folderOf("C:\\Users\\demo\\Videos\\clip.mp4"), "C:\\Users\\demo\\Videos");
    assert.equal(folderOf("/home/demo/clip.mp4"), "/home/demo");
  });

  it("baseName of a bare name is the name; of a path ending in a slash, nothing", () => {
    assert.equal(baseName("clip.mp4"), "clip.mp4");
    assert.equal(baseName("/home/demo/"), "");
  });

  it("folderOf a bare name, or a file at the root, returns what it was given (pinned, not changed)", () => {
    // Nothing calls folderOf today. A fix would return "" and "/".
    assert.equal(folderOf("clip.mp4"), "clip.mp4");
    assert.equal(folderOf("/clip.mp4"), "/clip.mp4");
  });
});

describe("engineOf", () => {
  it("names the hardware an encoder runs on", () => {
    assert.equal(engineOf("hevc_nvenc"), "NVIDIA GPU");
    assert.equal(engineOf("h264_qsv"), "Intel GPU");
    assert.equal(engineOf("h264_amf"), "AMD GPU");
    assert.equal(engineOf("h264_mf"), "GPU (Media Foundation)");
    assert.equal(engineOf("h264_vaapi"), "GPU (VAAPI)");
    assert.equal(engineOf("h264_browser"), "GPU", "Sub20 Lite's encoder on the graphics card");
  });

  it("calls anything else the CPU", () => {
    assert.equal(engineOf("libx264"), "CPU");
    assert.equal(engineOf("libsvtav1"), "CPU");
    assert.equal(engineOf("h264_browsercpu"), "CPU", "Lite's software encoder");
    assert.equal(engineOf(""), "CPU");
  });
});
