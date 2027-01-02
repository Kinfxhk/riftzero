import { readFileSync, existsSync, writeFileSync } from "node:fs";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
const { db, details } = JSON.parse(
  readFileSync("src-tauri/snapshot.json", "utf8"),
);
const builds = JSON.parse(
  readFileSync("src-tauri/src/advisor/offmeta.json", "utf8"),
);
const keys = Object.keys(details).map(Number);
const augKeys = new Set(builds.flatMap((b) => b.keyAugments));
const paths = {};
for (const [type, ids] of Object.entries({
  champ: [...keys, ...builds.map((b) => b.champId), 17, 61, 432],
  aug: [
    ...Object.values(db.aug)
      .filter((a) => augKeys.has(a.key.replace(/^ARAM_/, "").toLowerCase()))
      .map((a) => a.id),
    1071,
    1081,
    3081,
    1047,
    1225,
    1002,
    1048,
    2010,
    1152,
    1328,
    1022,
    1205,
    3049,
    1353,
    1041,
    1097,
    3263,
    3265,
    1045,
    1133,
  ],
  item: [
    ...builds.flatMap((b) => [...b.starter, ...b.core, ...b.boots, ...b.late]),
    ...Object.values(details).flatMap((x) => [
      ...x.mayhem.core,
      ...x.items.map((item) => item.id),
      ...x.mayhem.boots,
      ...x.mayhem.starter,
    ]),
    3110,
    3075,
    3115,
    3135,
    3107,
    6616,
    3004,
    6694,
    3142,
    6701,
    3153,
    3072,
    3157,
    3102,
    1037,
    3036,
    3124,
    3091,
    3084,
    2502,
    3156,
    6333,
    3026,
    2065, 3742, 2138, 2139, 2140, 6032, 226668, 223069, 228002,
  ],
  rune: [
    ...details[222].mayhem.runes.selectedPerkIds,
    ...builds.flatMap((b) => b.runes.selectedPerkIds),
  ],
  spell: [4, 6, 32, 21, 7],
})) {
  for (const id of new Set(ids)) {
    const x = db[type][id];
    if (x?.icon) paths[x.icon] = type + id + ".png";
  }
}
const work = Object.entries(paths);
await Promise.all(
  Array.from({ length: 5 }, async () => {
    while (work.length) {
      const [url, name] = work.pop();
      const path = "public/demo/" + name;
      if (!existsSync(path))
        try {
          await promisify(execFile)("curl", [
            "-fsSL",
            "--max-time",
            "15",
            url,
            "-o",
            path,
          ]);
        } catch {
          delete paths[url];
        }
    }
  }),
);
writeFileSync("src/demo-assets.json", JSON.stringify(paths, null, 2));
