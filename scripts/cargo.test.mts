import { test } from "node:test";
import assert from "node:assert/strict";
import { join } from "node:path";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { builtElsewhere, lock, noteWorktree, targetDir, unlock } from "./cargo.mjs";

test("a set CARGO_TARGET_DIR wins", () => {
  assert.equal(targetDir({ CARGO_TARGET_DIR: "X", LOCALAPPDATA: "L" }, "win32"), "X");
});

test("Windows defaults to the shared folder in LOCALAPPDATA", () => {
  assert.equal(targetDir({ LOCALAPPDATA: "L" }, "win32"), join("L", "sub20-target"));
});

test("elsewhere cargo keeps its own default", () => {
  assert.equal(targetDir({ LOCALAPPDATA: "L" }, "linux"), undefined);
  assert.equal(targetDir({}, "win32"), undefined);
});

const held = (dir: string) => join(dir, "sub20-cargo.lock");
const holdAs = (dir: string, pid: number) => {
  mkdirSync(held(dir));
  writeFileSync(join(held(dir), "pid"), String(pid));
};

test("a free lock is taken and given back", () => {
  const dir = mkdtempSync(join(tmpdir(), "sub20-lock-"));
  assert.ok(lock(dir, 0) >= 0);
  assert.equal(readFileSync(join(held(dir), "pid"), "utf8"), String(process.pid));
  unlock(dir);
  assert.equal(existsSync(held(dir)), false);
});

test("a live holder makes it wait, and unlock leaves another's lock alone", () => {
  const dir = mkdtempSync(join(tmpdir(), "sub20-lock-"));
  holdAs(dir, process.ppid); // the test runner: alive
  const told: string[] = [];
  assert.equal(lock(dir, 300, (holder: string) => told.push(holder)), -1);
  assert.equal(told.length, 1);
  assert.match(told[0], new RegExp(`pid ${process.ppid}`));
  unlock(dir);
  assert.equal(existsSync(held(dir)), true);
});

test("a holder still writing its pid counts as holding", () => {
  const dir = mkdtempSync(join(tmpdir(), "sub20-lock-"));
  mkdirSync(held(dir));
  assert.equal(lock(dir, 300), -1);
});

test("a dead holder's lock is taken over", () => {
  const dir = mkdtempSync(join(tmpdir(), "sub20-lock-"));
  holdAs(dir, 0x3ffffff0); // no such process
  assert.ok(lock(dir, 0) >= 0);
  assert.equal(readFileSync(join(held(dir), "pid"), "utf8"), String(process.pid));
});

test("a lock over an hour old is taken over, even with a live pid", () => {
  const dir = mkdtempSync(join(tmpdir(), "sub20-lock-"));
  holdAs(dir, process.ppid);
  const old = new Date(Date.now() - 2 * 60 * 60 * 1000);
  utimesSync(held(dir), old, old);
  assert.ok(lock(dir, 0) >= 0);
  assert.equal(readFileSync(join(held(dir), "pid"), "utf8"), String(process.pid));
});

test("a folder another worktree built in last, or nobody is known to have, isn't trusted", () => {
  const dir = mkdtempSync(join(tmpdir(), "sub20-lock-"));
  assert.equal(builtElsewhere(dir, "A"), true);
  noteWorktree(dir, "A");
  assert.equal(builtElsewhere(dir, "A"), false);
  assert.equal(builtElsewhere(dir, "B"), true);
});
