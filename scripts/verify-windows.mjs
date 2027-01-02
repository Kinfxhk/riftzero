// Run after package-windows.sh. Set SEVENZIP to the local 7zz/7z executable.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
const { version } = JSON.parse(
  readFileSync(new URL("../package.json", import.meta.url)),
);
const cwd = fileURLToPath(new URL("../dist-windows/", import.meta.url));
const stage = mkdtempSync(join(tmpdir(), "riftzero-nsis-"));
const installer = `RiftZero_${version}_x64-setup.exe`;
const zip = `RiftZero-v${version}-Windows-x64.zip`;
const read = (name) => readFileSync(join(cwd, name));
const hash = (buf) => createHash("sha256").update(buf).digest("hex");
function assertWindowsX64(buf) {
  const pe = buf.readUInt32LE(0x3c);
  assert.equal(buf.readUInt16LE(0), 0x5a4d);
  assert.equal(buf.readUInt32LE(pe), 0x4550);
  assert.equal(buf.readUInt16LE(pe + 4), 0x8664);
  assert.equal(buf.readUInt16LE(pe + 24), 0x20b);
}
try {
  const portable = read("riftzero.exe");
  assertWindowsX64(portable);
  execFileSync("unzip", ["-t", zip], { cwd });
  assert(
    portable.equals(
      execFileSync("unzip", ["-p", zip, "riftzero.exe"], {
        cwd,
        maxBuffer: 100 * 1024 * 1024,
      }),
    ),
  );
  execFileSync(
    process.env.SEVENZIP || "7zz",
    ["x", "-y", "-o" + stage, installer],
    { cwd },
  );
  const payload = readFileSync(join(stage, "riftzero.exe"));
  assertWindowsX64(payload);
  const expected = Buffer.from(portable);
  const marker = "__TAURI_BUNDLE_TYPE_VAR_UNK";
  const offset = expected.indexOf(marker);
  assert(offset >= 0 && offset === expected.lastIndexOf(marker));
  expected.write("__TAURI_BUNDLE_TYPE_VAR_NSS", offset);
  assert(payload.equals(expected), "Unexpected NSIS payload differences");
  const sums = read("SHA256SUMS.txt");
  const manifest = [installer, zip, "riftzero.exe"]
    .map((name) => hash(read(name)) + "  " + name + "\n")
    .join("");
  assert.equal(sums.toString(), manifest);
  console.log(
    "PE32+ x64 · ZIP verified · NSIS differs only by the Tauri UNK/NSS marker",
  );
  process.stdout.write(manifest);
  console.log(hash(sums) + "  SHA256SUMS.txt");
} finally {
  rmSync(stage, { recursive: true, force: true });
}
