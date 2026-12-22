// The window's keys are written down three times: what `vim()` and its
// handler in App.svelte answer to, the list KeysSheet shows on "?", and the
// table in docs/using-sub20.md. This reads all three and fails when they drift apart.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const read = (path: string) => readFileSync(new URL(path, import.meta.url), "utf8");
const app = read("./App.svelte");
const sheet = read("./lib/components/KeysSheet.svelte");
const guide = read("../docs/using-sub20.md");
const timeline = read("./lib/components/Timeline.svelte");

// Aliases vim() takes that neither list shows, on purpose, and Escape (which
// only drops a pending count or first key).
const UNLISTED = ["^", "Backspace", "yy", "cc", "Escape"];
// Keys a focused trim handle takes (Timeline.svelte), not vim().
const HANDLE = ["PageUp", "PageDown", "Home", "End"];

/** A key as written in a list, as `KeyboardEvent.key` names it ("Mod" is Ctrl or ⌘). */
function canonical(written: string): string {
  const names: Record<string, string> = {
    "↓": "ArrowDown",
    "↑": "ArrowUp",
    "←": "ArrowLeft",
    "→": "ArrowRight",
    Space: " ",
    PgUp: "PageUp",
    PgDn: "PageDown",
  };
  const mod = written.match(/^Mod\+(.)$/);
  return mod ? `Mod+${mod[1].toLowerCase()}` : (names[written] ?? written);
}

/**
 * What App.svelte answers to: vim()'s cases, its pair prefixes left out, and every key its
 * handler checks itself, but for the two that guard rather than act (Escape closes a sheet,
 * Space on a button is the button's).
 */
function handled(): Set<string> {
  const vim = app.slice(app.indexOf("function vim("), app.indexOf("function reset("));
  const keys = new Set([...vim.matchAll(/case (["'])(.*?)\1:/g)].map((m) => m[2]));
  for (const prefix of ["g", "d", "c"]) keys.delete(prefix);
  const handler = app.slice(app.indexOf("function onkeydown("), app.indexOf("function vim("));
  for (const [, mod, key] of handler.matchAll(/(ctrlKey\) && )?event\.key === ["'](.+?)["']/g)) {
    if (key !== "Escape" && key !== " ") keys.add(mod ? `Mod+${key}` : key);
  }
  return keys;
}

/** The keys in KeysSheet's GROUPS. */
function shown(): Set<string> {
  const groups = sheet.slice(sheet.indexOf("const GROUPS"), sheet.indexOf("</script>"));
  const keys = new Set<string>();
  for (const [, list] of groups.matchAll(/\[\[(.*?)\],/g)) {
    for (const [, quoted] of list.matchAll(/["`](.*?)["`]/g)) keys.add(canonical(quoted.replace("${mod}+", "Mod+")));
  }
  return keys;
}

/** The keys in the table under "## Keys" in docs/using-sub20.md. */
function documented(): Set<string> {
  const section = guide.slice(guide.indexOf("## Keys"));
  const rows = section.slice(0, section.indexOf("\n\n", section.indexOf("| --- |"))).split("\n");
  const keys = new Set<string>();
  for (const row of rows.filter((r) => r.startsWith("| ") && !r.startsWith("| Keys") && !r.startsWith("| ---"))) {
    let cell = row.split("|")[1].replace(/Ctrl\/⌘ \+ (\w+)/g, "Mod+$1");
    for (const [, code] of cell.matchAll(/`(.*?)`/g)) keys.add(canonical(code));
    cell = cell.replace(/`.*?`/g, "").replace(/\(or|\)/g, "");
    for (const word of cell.split(/[\s,]+/).filter(Boolean)) keys.add(canonical(word));
  }
  return keys;
}

const sorted = (keys: Iterable<string>) => [...keys].sort();
const listed = () => sorted([...handled()].filter((k) => !UNLISTED.includes(k)));

test("the parsers find each list", () => {
  assert.ok(handled().size > 20, "vim() not found in App.svelte");
  assert.ok(shown().size > 15, "GROUPS not found in KeysSheet.svelte");
  assert.ok(documented().size > 15, "the key table not found in docs/using-sub20.md");
});

test("KeysSheet shows every key the window answers to, and no other", () => {
  assert.deepEqual(sorted([...shown()].filter((k) => !HANDLE.includes(k))), listed());
});

test("the guide's table lists every key the window answers to, and no other", () => {
  assert.deepEqual(sorted(documented()), listed());
});

test("the unlisted aliases and the trim handle's keys are really handled", () => {
  for (const key of UNLISTED) assert.ok(handled().has(key), `vim() no longer takes ${JSON.stringify(key)}`);
  for (const key of HANDLE) {
    assert.ok(timeline.includes(`event.key === "${key}"`), `Timeline doesn't take ${key}`);
  }
});
