// Check the same numbers embedded by Rust. A missing pattern, HTTP failure or
// unchecked timing field fails the gate. No cached/offline path on release runs.
import { readFileSync } from "node:fs";
import { setTimeout as wait } from "node:timers/promises";

const data = JSON.parse(
  readFileSync(new URL("../src-tauri/src/combos/spells.json", import.meta.url)),
);
const queue = Object.entries(data);
const total = queue.length;
let failed = 0;

function check(raw, id, { checks, page, ...values }) {
  const slot = id.endsWith("P") ? "I" : id.at(-1);
  const field = (key) =>
    raw
      .match(new RegExp("^\\|" + key + "\\s*=\\s*([^\\n]+)", "m"))?.[1]
      ?.trim();
  if (field("champion") !== page.split("/")[0] || field("skill") !== slot)
    throw Error("unexpected champion or ability slot");
  const plain = raw
    .replace(/<!--[\s\S]*?-->/g, "")
    .replace(
      /\{\{(?:tip|fd|rutngt|st|ap|tt|dv|pp|ai|as|sbc|ci|cis|sti|ft)\|/gi,
      "",
    )
    .replace(/[{}|]|'{2,}/g, " ")
    .replace(/\s+/g, " ")
    .replace(/ ([,-])/g, "$1");
  const tested = new Set();
  const patterns = [...checks];
  if ("cast_s" in values) patterns.push("cast time = $cast_s");
  if ("speed" in values) patterns.push("speed = $speed");
  for (const pattern of patterns) {
    const expected = pattern.replace(/\$(\w+)/g, (_, field) => {
      tested.add(field);
      const n = values[field];
      if (!Number.isFinite(n)) throw Error("missing " + field);
      return field === "cast_s" && n === 0
        ? "none\\b"
        : "(?<![\\d.])" + String(n).replace(".", "\\.") + "(?!\\d|\\.\\d)";
    });
    if (!new RegExp(expected, "i").test(plain)) throw Error(pattern);
  }
  for (const field in values)
    if (!tested.has(field)) throw Error("unchecked " + field);
}

async function fetchRaw(page) {
  const url =
    "https://wiki.leagueoflegends.com/en-us/Template:Data_" +
    page.replaceAll(" ", "_") +
    "?action=raw";
  for (let attempt = 0; ; attempt++) {
    try {
      const response = await fetch(url, {
        headers: {
          "User-Agent":
            "RiftZero-SpellCheck/2.2 (+https://github.com/Kinfxhk/riftzero)",
        },
        signal: AbortSignal.timeout(15000),
      });
      if (!response.ok) throw Error("HTTP " + response.status);
      return await response.text();
    } catch (error) {
      if (attempt === 2) throw error;
      await wait(1200 * (attempt + 1));
    }
  }
}

async function verify() {
  while (queue.length) {
    const [id, spell] = queue.shift();
    try {
      check(await fetchRaw(spell.page), id, spell);
      console.log("PASS ", id, spell.page);
    } catch (error) {
      failed++;
      console.error("DRIFT", id, spell.page, "—", error.message);
    }
  }
}
await Promise.all(Array.from({ length: 3 }, verify));
console.log(`League Wiki · ${total - failed}/${total} PASS · ${failed} DRIFT`);
if (failed) process.exitCode = 1;
