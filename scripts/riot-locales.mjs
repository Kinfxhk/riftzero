// Refresh offline display data only. Never copy translated fields into the scoring inputs.
import { readFileSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
const { db } = JSON.parse(readFileSync("src-tauri/snapshot.json"));
const locales = {};
const cd = "https://raw.communitydragon.org/latest";
function read(name, url) {
  return JSON.parse(
    process.env.RZ_DRAGON_DIR
      ? readFileSync(process.env.RZ_DRAGON_DIR + "/" + name + ".json")
      : execFileSync("curl", ["-fsSL", "--retry", "3", url], {
          maxBuffer: 100_000_000,
        }),
  );
}
const keys = new Map(
  Object.values(read("kiwi", cd + "/game/maps/modespecificdata/kiwi.bin.json"))
    .filter((x) => x.AugmentNameId)
    .map((x) => [x.AugmentNameId, x.DescriptionTra?.toLowerCase()]),
);
for (const lang of ["zh_TW", "zh_CN", "en_US", "ko_KR", "ja_JP"]) {
  const lower = lang.toLowerCase();
  const dragon = (k) =>
    read(
      lang + "-" + k,
      "https://ddragon.leagueoflegends.com/cdn/" +
        db.dd +
        "/data/" +
        lang +
        "/" +
        k +
        ".json",
    );
  const cherry = read(
    lang + "-cherry",
    cd +
      "/plugins/rcp-be-lol-game-data/global/" +
      (lang === "en_US" ? "default" : lower) +
      "/v1/cherry-augments.json",
  );
  const { entries } = read(
    lang + "-table",
    cd + "/game/" + lower + "/data/menu/" + lower + "/lol.stringtable.json",
  );
  const result = { champ: {}, item: {}, rune: {}, spell: {}, aug: {} };
  for (const c of Object.values(dragon("championFull").data))
    result.champ[c.key] = { name: c.name, title: c.title, mana: c.partype };
  for (const [id, i] of Object.entries(dragon("item").data))
    result.item[id] = { name: i.name || "#" + id };
  for (const s of Object.values(dragon("summoner").data))
    result.spell[s.key] = { name: s.name };
  for (const tree of dragon("runesReforged"))
    for (const r of [tree, ...tree.slots.flatMap((s) => s.runes)])
      result.rune[r.id] = { name: r.name };
  for (const a of cherry) {
    if (db.aug[a.id]?.key !== a.augmentNameId) continue;
    const text = a.desc || entries[keys.get(a.augmentNameId)];
    if (!text || !a.nameTRA) throw Error(lang + " " + a.augmentNameId);
    result.aug[a.id] = { name: a.nameTRA, text };
  }
  for (const k of Object.keys(result))
    for (const id of Object.keys(db[k]))
      if (!result[k][id]) throw Error(lang + " " + k + " " + id);
  locales[lang.replace("_", "-")] = result;
}
writeFileSync("src-tauri/riot-locales.json", JSON.stringify(locales) + "\n");
