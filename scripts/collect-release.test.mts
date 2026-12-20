// collect-release.mjs on fake bundles: every download renamed and keyed the
// way the app asks for it (`update_key` in src-tauri/src/lib.rs), and the
// release notes' table naming every file a person opens.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { after, before, describe, it } from 'node:test'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const script = join(root, 'scripts', 'collect-release.mjs')

// What Tauri's bundler writes for one build, by target.
const BUNDLES: Record<string, string[]> = {
  'x86_64-pc-windows-msvc': ['nsis/Sub20_9.9.9_x64-setup.exe'],
  'x86_64-unknown-linux-gnu': [
    'deb/Sub20_9.9.9_amd64.deb',
    'rpm/Sub20-9.9.9-1.x86_64.rpm',
    'appimage/Sub20_9.9.9_amd64.AppImage',
  ],
}

// Every key latest.json must hold: one per installer the updater installs.
const KEYS = [
  'linux-x86_64',
  'linux-x86_64-deb',
  'linux-x86_64-deb-lean',
  'linux-x86_64-lean',
  'linux-x86_64-rpm',
  'linux-x86_64-rpm-lean',
  'windows-x86_64',
  'windows-x86_64-lean',
]

// The Rust side's own table: `assert_eq!(update_key("linux", "x86_64", Some("deb"), true), "linux-x86_64-deb")`.
function rustTable() {
  const source = readFileSync(join(root, 'src-tauri', 'src', 'lib.rs'), 'utf8')
  const rows = [
    ...source.matchAll(
      /assert_eq!\(update_key\("(\w+)", "(\w+)", (None|Some\("(\w+)"\)), (true|false)\), "([^"]+)"\)/g,
    ),
  ].map((m) => ({ os: m[1], package: m[4] ?? null, bundled: m[5] === 'true', key: m[6] }))
  // Every call with literal arguments is a row of the table; one the pattern misses would go unchecked.
  const calls = source.match(/update_key\(\s*"/g)?.length ?? 0
  assert.ok(rows.length >= 4, 'the update_key test table in lib.rs was not found')
  assert.equal(rows.length, calls, 'a row of the update_key table in lib.rs is written in a shape this test cannot read')
  return rows
}

function run(...args: string[]) {
  return execFileSync(process.execPath, [script, ...args], { encoding: 'utf8', stdio: 'pipe' })
}

describe('collect-release', () => {
  let work: string
  let latest: { platforms: Record<string, { url: string; signature: string }> }
  let notes: string
  let sums: string
  const collected: string[] = []

  before(() => {
    work = mkdtempSync(join(tmpdir(), 'sub20-collect-'))
    for (const flavor of ['full', 'lean']) {
      for (const [target, files] of Object.entries(BUNDLES)) {
        const targetDir = join(work, `target-${flavor}`)
        for (const file of files) {
          // The download without FFmpeg is collected from a folder set aside, as release.yml does.
          const path = join(targetDir, target, 'release', flavor === 'lean' ? 'bundle-lean' : 'bundle', file)
          mkdirSync(dirname(path), { recursive: true })
          writeFileSync(path, `${flavor} ${file}`)
          writeFileSync(`${path}.sig`, `signature of ${flavor} ${file}\n`)
        }
        const out = join(work, 'artifacts', `${target}-${flavor}`)
        const aside = flavor === 'lean' ? ['--bundle', join(targetDir, target, 'release', 'bundle-lean')] : []
        execFileSync(process.execPath, [script, 'collect', '--target', target, '--flavor', flavor, ...aside, '--out', out], {
          env: { ...process.env, CARGO_TARGET_DIR: targetDir },
          stdio: 'pipe',
        })
        collected.push(...readdirSync(out).filter((f) => !f.endsWith('.sig') && !f.endsWith('.json')))
      }
    }
    run('manifest', '--version', '9.9.9', '--in', join(work, 'artifacts'), '--out', join(work, 'release'))
    latest = JSON.parse(readFileSync(join(work, 'release', 'latest.json'), 'utf8'))
    notes = readFileSync(join(work, 'release', 'notes.md'), 'utf8')
    sums = readFileSync(join(work, 'release', 'SHA256SUMS.txt'), 'utf8')
  })

  after(() => rmSync(work, { recursive: true, force: true }))

  it('renames each build so full and lean never collide', () => {
    assert.deepEqual(collected.sort(), [
      'Sub20-9.9.9-1.x86_64.rpm',
      'Sub20-without-FFmpeg-9.9.9-1.x86_64.rpm',
      'Sub20-without-FFmpeg_9.9.9_amd64.AppImage',
      'Sub20-without-FFmpeg_9.9.9_amd64.deb',
      'Sub20-without-FFmpeg_9.9.9_x64-setup.exe',
      'Sub20_9.9.9_amd64.AppImage',
      'Sub20_9.9.9_amd64.deb',
      'Sub20_9.9.9_x64-setup.exe',
    ])
  })

  it('keys every installer the way the app asks for it', () => {
    assert.deepEqual(Object.keys(latest.platforms).sort(), KEYS)
    const kind = (key: string) => {
      const url = latest.platforms[key].url
      return url.endsWith('-setup.exe') ? 'nsis' : url.endsWith('.deb') ? 'deb' : url.endsWith('.rpm') ? 'rpm' : 'appimage'
    }
    for (const row of rustTable()) {
      const entry = latest.platforms[row.key]
      assert.ok(entry, `lib.rs expects ${row.key}, which latest.json lacks`)
      assert.ok(entry.url.startsWith('https://github.com/Garfield100/Sub20/releases/download/v9.9.9/'), `${row.key} points outside the fork`)
      assert.equal(kind(row.key), row.package ?? (row.os === 'windows' ? 'nsis' : 'appimage'), row.key)
      assert.equal(entry.url.includes('without-FFmpeg'), !row.bundled, `${row.key} points at the wrong build`)
      assert.match(entry.signature, /^signature of (full|lean) /)
    }
  })

  it('links every download from the table in the notes, once', () => {
    const table = notes.split('\n').filter((line) => line.startsWith('| ') && !line.startsWith('| ---'))
    assert.equal(table.length, 1 + 4, 'a header and one row per kind of download')
    for (const file of collected) {
      const links = notes.split(`https://github.com/Garfield100/Sub20/releases/download/v9.9.9/${file})`).length - 1
      assert.equal(links, 1, `${file} is linked ${links} times`)
    }
  })

  it('lists every file and signature in SHA256SUMS.txt', () => {
    const names = sums.trim().split('\n').map((line) => line.slice(66))
    assert.deepEqual(names.sort(), [...collected, ...collected.map((f) => `${f}.sig`)].sort())
  })
})
