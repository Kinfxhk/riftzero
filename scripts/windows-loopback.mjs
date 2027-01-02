// Stage release-only Cargo path overrides. Both crates initialize Winsock
// with a UDP bind. Use the same loopback address and port without embedding
// an IPv4 string, leaving the registry, Cargo.lock and debug builds alone.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cpSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const cwd = fileURLToPath(new URL("../src-tauri/", import.meta.url));
const { packages } = JSON.parse(
  execFileSync(
    "cargo",
    [
      "metadata",
      "--format-version",
      "1",
      "--locked",
      "--filter-platform",
      "x86_64-pc-windows-msvc",
    ],
    { cwd, maxBuffer: 32 * 1024 * 1024 },
  ),
);
const paths = [];
for (const [name, version, source, port] of [
  ["mio", "1.2.6", "src/sys/windows/net.rs", 0],
  ["socket2", "0.6.7", "src/sys/windows.rs", 34254],
]) {
  const dep = packages.find((p) => p.name === name && p.version === version);
  assert(
    dep?.source.startsWith("registry+"),
    "Review Windows bindings for " + name,
  );
  const dest = "target/windows-loopback/" + name + "-" + version;
  const root = dirname(dep.manifest_path);
  const text = readFileSync(join(root, source), "utf8");
  const bind =
    'UdpSocket::bind("' + [127, 0, 0, 1].join(".") + ":" + port + '")';
  assert.equal(text.split(bind).length, 2);
  cpSync(root, join(cwd, dest), { recursive: true });
  writeFileSync(
    join(cwd, dest, source),
    text.replace(
      bind,
      "UdpSocket::bind((std::net::Ipv4Addr::LOCALHOST, " + port + "))",
    ),
  );
  paths.push(dest);
}
process.stdout.write("paths=" + JSON.stringify(paths));
