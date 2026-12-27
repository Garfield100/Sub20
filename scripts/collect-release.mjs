// Gathers one build's installers for the release, under names that say which
// system each is for and can't collide with the other builds', and writes what the update feed and the
// checksum list need to know about them.
//
// Usage:
//   node scripts/collect-release.mjs collect --target <triple> --flavor full|lean [--bundle <dir>] --out <dir>
//   node scripts/collect-release.mjs manifest --version <x.y.z> --in <dir> --out <dir>
//   node scripts/collect-release.mjs notes --version <x.y.z>
//
// `collect` copies the installers from target/<triple>/release/bundle and
// writes <out>/fragment-<platform>.json. `manifest` merges every fragment in
// <in> into latest.json (the updater feed), SHA256SUMS.txt and notes.md (the
// release notes, opening with a table of which file to download).
//
// "lean" is the internal name of the build without FFmpeg, and stays in the
// updater keys so installs keep updating. People see "Sub20 without FFmpeg".

import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const REPO = "Y4dd/Sub20";

// The rows of the download tables in the release notes: the file of each build
// that a person on that system opens, and what its name calls the system.
// GitHub lists a release's files by name, whatever the case, and folds the list
// after the tenth, so every `name` has to sort before "without-FFmpeg".
const ROWS = [
  { os: "windows", system: "Windows (64-bit)", kind: "Installer (.exe)", file: /-setup\.exe$/, name: "Windows" },
  { os: "linux", system: "Ubuntu, Debian, Mint", kind: "Package (.deb)", file: /\.deb$/, name: "Ubuntu-Debian" },
  { os: "linux", system: "Fedora, openSUSE", kind: "Package (.rpm)", file: /\.rpm$/, name: "Fedora-openSUSE" },
  { os: "linux", system: "Other Linux", kind: "AppImage", file: /\.AppImage$/, name: "Linux" },
];

const [command, ...rest] = process.argv.slice(2);
const { values: args } = parseArgs({
  args: rest,
  options: {
    target: { type: "string" },
    flavor: { type: "string" },
    version: { type: "string" },
    in: { type: "string" },
    out: { type: "string" },
    bundle: { type: "string" },
  },
});

if (command === "collect") collect();
else if (command === "manifest") manifest();
else if (command === "notes") console.log(notesFor(args.version ?? fail("notes needs --version.")));
else fail("Say collect, manifest or notes.");

function collect() {
  const { target, flavor, out } = args;
  if (!target || !out || !["full", "lean"].includes(flavor)) fail("collect needs --target, --flavor full|lean and --out.");
  const version = JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version;
  const targetDir = process.env.CARGO_TARGET_DIR ?? join(root, "target");
  // --bundle names a bundle folder set aside (release.yml keeps the download without FFmpeg in bundle-lean).
  const bundle = args.bundle ? resolve(args.bundle) : join(targetDir, target, "release", "bundle");
  if (!existsSync(bundle)) fail(`No bundle folder at ${bundle}. Build first.`);

  const name = `Sub20-${version}${flavor === "lean" ? "-without-FFmpeg" : ""}`;
  const arch = target.startsWith("x86_64") ? "x64" : target.split("-")[0];
  const os = target.includes("windows") ? "windows" : "linux";
  // The keys the app asks the feed for (`update_key` in src-tauri/src/lib.rs):
  // on Linux each package updates from its own kind, since the updater
  // installs a deb with dpkg and an rpm with rpm.
  const lean = flavor === "lean" ? "-lean" : "";
  const key = (packaging) => `${os}-${target.split("-")[0]}${packaging ? `-${packaging}` : ""}${lean}`;
  const platform = key(null);
  const updateKey = (file) => {
    if (os === "windows") return file.endsWith("-setup.exe") ? key(null) : null;
    if (file.endsWith(".AppImage")) return key(null);
    if (file.endsWith(".deb")) return key("deb");
    if (file.endsWith(".rpm")) return key("rpm");
    return null;
  };

  mkdirSync(out, { recursive: true });
  const files = [];
  const updaters = [];

  for (const file of walk(bundle)) {
    const base = file.split(/[\\/]/).pop();
    const row = ROWS.find((r) => r.file.test(base));
    if (!row || !base.startsWith("Sub20")) continue;
    const renamed = `${name}-${row.name}-${arch}${base.match(row.file)[0]}`;

    copyFileSync(file, join(out, renamed));
    files.push({ name: renamed, sha256: sha256(join(out, renamed)), bytes: statSync(join(out, renamed)).size });

    const updates = updateKey(renamed);
    if (updates) {
      const sig = `${file}.sig`;
      if (!existsSync(sig)) fail(`${base} has no updater signature. Is TAURI_SIGNING_PRIVATE_KEY set?`);
      // Only its text, in latest.json: as files they would push downloads out of GitHub's first ten.
      updaters.push({ platform: updates, file: renamed, signature: readFileSync(sig, "utf8").trim() });
    }
  }
  const missing = (os === "linux" ? [key(null), key("deb"), key("rpm")] : [key(null)]).filter(
    (wanted) => !updaters.some((u) => u.platform === wanted),
  );
  if (missing.length) fail(`No signed installer for ${missing.join(", ")} was found in ${bundle}.`);

  writeFileSync(join(out, `fragment-${platform}.json`), JSON.stringify({ platform, os, flavor, updaters, files }, null, 2));
  for (const file of files) console.log(`${file.name}  ${file.sha256}`);
}

function manifest() {
  const { version, in: from, out } = args;
  if (!version || !from || !out) fail("manifest needs --version, --in and --out.");
  const fragments = walk(from)
    .filter((file) => /fragment-.+\.json$/.test(file))
    .map((file) => JSON.parse(readFileSync(file, "utf8")));
  if (!fragments.length) fail(`No fragments in ${from}.`);

  const platforms = {};
  const sums = [];
  for (const fragment of fragments) {
    for (const updater of fragment.updaters) {
      platforms[updater.platform] = {
        signature: updater.signature,
        url: `https://github.com/${REPO}/releases/download/v${version}/${updater.file}`,
      };
    }
    for (const file of fragment.files) sums.push(`${file.sha256}  ${file.name}`);
  }

  mkdirSync(out, { recursive: true });
  const notes = notesFor(version);
  writeFileSync(
    join(out, "latest.json"),
    JSON.stringify({ version, notes, pub_date: new Date().toISOString(), platforms }, null, 2) + "\n",
  );
  writeFileSync(join(out, "SHA256SUMS.txt"), sums.sort((a, b) => a.slice(66).localeCompare(b.slice(66))).join("\n") + "\n");
  writeFileSync(join(out, "notes.md"), `${guide(version, fragments)}\n\n${notes}\n`);
  console.log(`latest.json: ${Object.keys(platforms).sort().join(", ")}`);
}

/** "Download": Sub20 for each system, with its size, and the ones without FFmpeg folded away below. */
function guide(version, fragments) {
  const table = (flavor) => {
    const rows = ROWS.flatMap((row) => {
      const file = fragments
        .find((f) => f.os === row.os && f.flavor === flavor)
        ?.files.find((f) => row.file.test(f.name));
      if (!file) return [];
      const mib = file.bytes / 1048576;
      const size = mib < 10 ? mib.toFixed(1) : Math.round(mib);
      const url = `https://github.com/${REPO}/releases/download/v${version}/${file.name}`;
      return `| ${row.system} | [${row.kind}](${url}), ${size} MB |`;
    });
    return ["| Your system | Download |", "| --- | --- |", ...rows];
  };
  return [
    "## Download",
    "",
    ...table("full"),
    "",
    "FFmpeg, which does the compressing, is built in.",
    "",
    "<details>",
    "<summary>Optional: smaller downloads without FFmpeg</summary>",
    "",
    "These use the FFmpeg already on your computer, or offer to download it the first time Sub20 opens.",
    "",
    ...table("lean"),
    "",
    "</details>",
    "",
    "**Windows warns you the first time:** click **More info**, then **Run anyway**. Sub20 isn't code-signed yet" +
      " ([code signing policy](https://y4dd.github.io/Sub20/code-signing/)).",
    "",
    "**Linux is untested:** the automated tests pass, but nobody has tried the installed app on a Linux desktop yet." +
      " Make the AppImage executable first: `chmod +x Sub20*.AppImage`.",
  ].join("\n");
}

/** The CHANGELOG.md section for this version, without its heading. */
function notesFor(version) {
  const changelog = readFileSync(join(root, "CHANGELOG.md"), "utf8");
  const heading = new RegExp(`^## \\[${version.replace(/\./g, "\\.")}\\][^\\n]*\\n`, "m");
  const start = changelog.search(heading);
  if (start < 0) return `Sub20 ${version}`;
  const body = changelog.slice(start).replace(heading, "");
  const next = body.search(/^## \[/m);
  const section = next < 0 ? body : body.slice(0, next);
  // Drop the link definitions at the foot of the file.
  return section.replace(/^\[[^\]]+\]: .*$/gm, "").trim();
}

function walk(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return walk(path);
    return [path];
  });
}

function sha256(file) {
  return createHash("sha256").update(readFileSync(file)).digest("hex");
}

function fail(message) {
  console.error(message);
  process.exit(1);
}
