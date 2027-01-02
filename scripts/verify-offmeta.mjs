import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { setTimeout as wait } from "node:timers/promises";

const read = (path) =>
  JSON.parse(readFileSync(new URL("../src-tauri/" + path, import.meta.url)));
const catalog = read("src/advisor/offmeta.json");
const { db } = read("snapshot.json");
const augments = new Set(
  Object.values(db.aug).map((a) => a.key.replace(/^ARAM_/, "").toLowerCase()),
);
async function live(url) {
  for (let i = 0; ; i++) {
    try {
      const r = await fetch(url, {
        headers: {
          "User-Agent": "RiftZero-OffMetaCheck/2.5",
        },
        signal: AbortSignal.timeout(20000),
      });
      if (!r.ok) throw Error("HTTP " + r.status);
      return await r.text();
    } catch (e) {
      if (i === 2) throw e;
      await wait((i + 1) * 1500);
    }
  }
}
const dd = "https://ddragon.leagueoflegends.com";
const [version] = JSON.parse(await live(dd + "/api/versions.json"));
assert.match(version, /^16\.24\./, "Review catalog for new patch");
const [items, trees, champions] = await Promise.all(
  ["item", "runesReforged", "championFull"].map(async (k) =>
    JSON.parse(
      await live(dd + "/cdn/" + version + "/data/en_US/" + k + ".json"),
    ),
  ),
);
assert.equal(Object.keys(champions.data).length, 173);
assert.equal(Object.keys(db.champ).length, 173);
for (const { key, partype, stats } of Object.values(champions.data)) {
  const champ = db.champ[key];
  assert.equal(champ.usesMana, partype === "Mana", key + " mana flag");
  assert.equal(champ.mana === "魔力", partype === "Mana", key + " resource");
  assert.equal(champ.baseMs, stats.movespeed, key + " base movement");
  assert.equal(champ.baseMr, stats.spellblock, key + " base MR");
  assert.equal(champ.mrGrowth, stats.spellblockperlevel, key + " MR growth");
}
console.log(
  "DDragon " + version + " · 173/173 resources, movement and MR PASS",
);
const slot = (tree, id) =>
  trees
    .find((t) => t.id === tree)
    ?.slots.findIndex((x) => x.runes.some((r) => r.id === id)) ?? -1;
const pairs = new Set(),
  people = new Set(),
  queue = [];
const categories = new Set([
  "ad_to_ap",
  "ult_cdr",
  "tank_to_ap",
  "heartsteel_tank",
  "ap_to_ad",
  "support_offmeta",
  "lethality_offmeta",
]);
for (const b of catalog) {
  const tag = b.champId + "/" + b.style;
  assert(!pairs.has(tag), tag);
  pairs.add(tag);
  people.add(b.champId);
  const c = champions.data[champions.keys[b.champId]];
  assert(
    c && b.offmeta && b.title && b.scalingNote && categories.has(b.category),
    tag,
  );
  assert(
    b.core.length === 3 &&
      [...b.skills].sort().join("") === (b.champId === 77 ? "ERW" : "EQW"),
    tag,
  );
  for (const field of ["starter", "core", "late", "boots"]) {
    assert(b[field].length, tag + " " + field);
    for (const id of b[field])
      assert(
        items.data[id]?.maps["12"] === true,
        tag + " invalid HA item " + id,
      );
  }
  assert(
    b.starter.reduce((sum, id) => sum + items.data[id].gold.total, 0) <= 1400,
    tag + " starter",
  );
  const { primaryStyleId: p, subStyleId: s, selectedPerkIds: r } = b.runes;
  assert(
    p !== s &&
      r.length === 9 &&
      r.slice(0, 4).every((id, i) => slot(p, id) === i),
    tag + " primary",
  );
  if ([102, 107].includes(b.champId) && b.style === "ap_burst") {
    assert(!r.includes(8226), tag + " Manaflow Band on manaless champion");
    if (b.champId === 102) {
      assert.equal(r[1], 8224);
      const sorcery = trees.find((tree) => tree.id === 8200);
      const runeName = (id) =>
        sorcery.slots[1].runes.find((r) => r.id === id)?.name;
      assert.equal(runeName(8224), "Axiom Arcanist");
      assert.equal(runeName(8226), "Manaflow Band");
    }
    for (const id of [...b.core, ...b.late]) {
      assert(!items.data[id].stats.FlatMPPoolMod, tag + " mana item " + id);
    }
  }
  const subs = r.slice(4, 6).map((id) => slot(s, id));
  assert(subs[0] !== subs[1] && Math.min(...subs) > 0, tag + " secondary");
  assert(
    [
      [5008, 5005, 5007],
      [5008, 5010, 5001],
      [5001, 5011, 5013],
    ].every((ids, i) => ids.includes(r[6 + i])),
    tag + " shards",
  );
  assert(b.keyAugments.length, tag);
  for (const key of [...b.keyAugments, ...(b.antiAugments ?? [])])
    assert(augments.has(key), tag + " " + key);
  assert(b.wikiChecks.length, tag);
  for (const w of b.wikiChecks) {
    assert(w.checks.length && w.checks.every((x) => x.trim()), tag);
    queue.push({ ...w, champ: b.champId === 20 ? "Nunu" : c.name, tag });
  }
  // Every number shown in the note must have a corresponding checked value.
  const numbers = (t) => t.match(/\d+(?:\.\d+)?/g) ?? [];
  const checked = numbers(b.wikiChecks.flatMap((w) => w.checks).join(" "));
  for (const n of numbers(b.scalingNote))
    assert(checked.includes(n), tag + " unchecked " + n);
}
assert(
  catalog.length >= 70 &&
    people.size >= 60 &&
    new Set(catalog.map((b) => b.category)).size === categories.size,
);
console.log(
  "DDragon",
  version,
  "·",
  catalog.length,
  "builds ·",
  people.size,
  "champions · items, runes, augments PASS",
);
function check(raw, w) {
  const field = (k) =>
    raw.match(new RegExp("^\\|" + k + "\\s*=\\s*([^\\n]+)", "m"))?.[1].trim();
  assert.equal(field("champion"), w.champ);
  assert.equal(field("skill"), w.slot);
  const clean = raw.replace(/<!--[\s\S]*?-->/g, "");
  const variables = new Map(
    [...clean.matchAll(/\{\{#vardefine:([^|]+)\|([\d.]+)\}\}/g)].map(
      ([, k, v]) => [k, v],
    ),
  );
  const plain = clean
    .replace(/\{\{#var:([^}]+)\}\}/g, (m, k) => variables.get(k) ?? m)
    .replace(/\{\{(?:ap|fd|as|tip|st|pp|sti|tt)\|/gi, "")
    .replace(/[{}|]|'{2,}/g, " ")
    .replace(/\s+/g, " ")
    .replace(/ %/g, "%");
  for (const pattern of w.checks) {
    const escaped = pattern.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    if (
      !new RegExp("(?<![\\d.])" + escaped + "(?!\\d|\\.\\d)", "i").test(plain)
    )
      throw Error(pattern);
  }
}
const total = queue.length;
let failed = 0,
  patterns = 0;
async function verify() {
  while (queue.length) {
    const w = queue.shift();
    try {
      const raw = await live(
        "https://wiki.leagueoflegends.com/en-us/Template:Data_" +
          w.page.replaceAll(" ", "_") +
          "?action=raw",
      );
      check(raw, w);
      patterns += w.checks.length;
      console.log("PASS", w.tag, w.page);
    } catch (e) {
      failed++;
      console.error("DRIFT", w.tag, w.page, e.message);
    }
    await wait(175);
  }
}
await Promise.all(Array.from({ length: 3 }, verify));
console.log(
  "League Wiki · " +
    (total - failed) +
    "/" +
    total +
    " PASS · " +
    patterns +
    " patterns · " +
    failed +
    " DRIFT",
);
if (failed) process.exitCode = 1;
