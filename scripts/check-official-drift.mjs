// Automated official-patch & stealth-hotfix drift detector for RiftZero.
// Compares live Riot DDragon, CommunityDragon raw client binaries (kiwi.bin.json,
// v1/items.json, content-metadata.json), League Wiki ARAM modules, and live
// OP.GG / ARAMGG win-rate telemetry against data/official-drift-baseline.json.
//
// Exit codes:
//   0 = No actionable drift detected
//   1 = Fatal error (missing baseline or core official endpoints unreachable)
//   2 = Actionable official patch / stealth hotfix / anomaly drift detected

import { parseMayhem, gameOverrides } from "./mayhem.mjs";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as wait } from "node:timers/promises";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const DEFAULT_BASELINE = resolve(ROOT, "data/official-drift-baseline.json");
const UA = "RiftZero-PatchWatchdog/2.7 (+https://github.com/Kinfxhk/riftzero)";

const URLS = {
  ddVersions: "https://ddragon.leagueoflegends.com/api/versions.json",
  ddItem: (v) =>
    `https://ddragon.leagueoflegends.com/cdn/${v}/data/en_US/item.json`,
  ddChamps: (v) =>
    `https://ddragon.leagueoflegends.com/cdn/${v}/data/en_US/championFull.json`,
  cdMeta: "https://raw.communitydragon.org/latest/content-metadata.json",
  cdKiwi:
    "https://raw.communitydragon.org/latest/game/maps/modespecificdata/kiwi.bin.json",
  cdItems:
    "https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/default/v1/items.json",
  wikiChampData:
    "https://wiki.leagueoflegends.com/en-us/Module:ChampionData/data?action=raw",
  wikiMapAram:
    "https://wiki.leagueoflegends.com/en-us/Module:MapChanges/data/aram?action=raw",
  aramggCfg: "https://data.dtodo.cn/api/client/v1/config?locale=zh-TW",
  opggAram: "https://lol-api-champion.op.gg/api/global/champions/aram",
};

const WR_SHOCK_OPGG_PP = 2.5;
const WR_SHOCK_OPGG_MIN_GAMES = 5000;
const WR_SHOCK_ARAMGG_PP = 3.0;
const AURA_FIELDS = new Set([
  "dmg_dealt",
  "dmg_taken",
  "healing",
  "shielding",
  "ability_haste",
  "tenacity",
  "energyregen_mod",
  "energy_regen",
  "as_scaling",
  "total_as",
]);

function parseArgs(argv) {
  const opts = {
    mode: "check",
    baseline: DEFAULT_BASELINE,
    out: null,
    json: null,
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--update-baseline") opts.mode = "update";
    else if (a === "--check") opts.mode = "check";
    else if (a === "--baseline" && argv[i + 1])
      opts.baseline = resolve(argv[++i]);
    else if (a === "--out" && argv[i + 1]) opts.out = resolve(argv[++i]);
    else if (a === "--json" && argv[i + 1]) opts.json = resolve(argv[++i]);
  }
  return opts;
}

const sha12 = (text) =>
  createHash("sha256").update(String(text)).digest("hex").slice(0, 12);

const round4 = (v) =>
  typeof v === "number" && Number.isFinite(v) ? Math.round(v * 1e4) / 1e4 : v;

function normalizeDesc(raw) {
  return String(raw || "")
    .replace(/<[^>]+>/g, " ")
    .replace(/\s+/g, " ")
    .trim();
}

function sortObject(obj) {
  if (Array.isArray(obj)) return obj.map(sortObject);
  if (obj && typeof obj === "object") {
    const out = {};
    for (const k of Object.keys(obj).sort()) out[k] = sortObject(obj[k]);
    return out;
  }
  return obj;
}

async function fetchText(url, { timeoutMs = 25000, retries = 3 } = {}) {
  for (let attempt = 0; attempt < retries; attempt++) {
    try {
      const res = await fetch(url, {
        headers: { "User-Agent": UA },
        signal: AbortSignal.timeout(timeoutMs),
      });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return await res.text();
    } catch (err) {
      if (attempt === retries - 1) throw err;
      await wait((attempt + 1) * 1500);
    }
  }
}

async function fetchJson(url, opts) {
  return JSON.parse(await fetchText(url, opts));
}

function extractReferencedItemIds() {
  // Component IDs are now data-driven. Keep tracking them even when their
  // old numeric exceptions disappear from the Rust source.
  const catalog = JSON.parse(
    readFileSync(
      resolve(ROOT, "src-tauri/src/advisor/item-groups.json"),
      "utf8",
    ),
  );
  const ids = new Set([...catalog.purchases, ...catalog.legendary].map(String));
  for (const id of Object.keys(catalog.special)) {
    if (catalog.recipes[id]) ids.add(id);
  }
  const offmeta = JSON.parse(
    readFileSync(resolve(ROOT, "src-tauri/src/advisor/offmeta.json"), "utf8"),
  );
  for (const b of offmeta) {
    for (const field of ["starter", "core", "late", "boots"]) {
      for (const id of b[field] ?? []) ids.add(String(id));
    }
  }
  for (const rel of [
    "src-tauri/src/advisor/planner.rs",
    "src-tauri/src/advisor/styles.rs",
    "src-tauri/src/advisor/health.rs",
  ]) {
    const src = readFileSync(resolve(ROOT, rel), "utf8");
    const re =
      /\b(10\d{2}|20\d{2}|25\d{2}|30\d{2}|31\d{2}|32\d{2}|33\d{2}|35\d{2}|37\d{2}|38\d{2}|40\d{2}|44\d{2}|46\d{2}|63\d{2}|66\d{2}|67\d{2}|123\d{3}|124\d{3}|126\d{3})\b/g;
    for (const m of src.matchAll(re)) ids.add(m[1]);
  }
  // Explicitly include key ARAM / Mayhem items even if dynamically resolved
  for (const extra of ["2051", "3041", "3084", "123430", "124011", "126697"])
    ids.add(extra);
  return [...ids].sort((a, b) => Number(a) - Number(b));
}

function parseWikiAuras(raw) {
  const out = {};
  let currentId = "";
  let currentName = "";
  let depth = 0;
  for (const line of raw.split("\n")) {
    const row = line.split("--")[0].trim();
    const header = line.match(/^\s{2}\["([^"]+)"\]\s*=\s*\{/);
    if (header) {
      currentName = header[1];
      currentId = "";
      depth = 0;
      continue;
    }
    const eq = row.indexOf("=");
    if (eq > 0) {
      const key = row
        .slice(0, eq)
        .trim()
        .replace(/^[\["]+|[\]"]+$/g, "");
      const val = row
        .slice(eq + 1)
        .trim()
        .replace(/,$/, "");
      if (key === "id" && /^\d+$/.test(val)) {
        currentId = val;
        if (!out[currentId]) out[currentId] = { name: currentName, auras: {} };
        continue;
      }
      if (!currentId) continue;
      if (key === "aram" && val.startsWith("{")) {
        depth = 1;
        continue;
      }
      if (depth === 1 && AURA_FIELDS.has(key)) {
        const num = Number(val);
        if (Number.isFinite(num)) out[currentId].auras[key] = round4(num);
      }
    }
    if (depth > 0) {
      const opens = (row.match(/\{/g) || []).length;
      const closes = (row.match(/\}/g) || []).length;
      depth += opens - closes;
      if (depth < 0) depth = 0;
    }
  }
  // Keep only champions with at least one non-empty ARAM aura field
  const compact = {};
  for (const [id, entry] of Object.entries(out)) {
    if (Object.keys(entry.auras).length > 0) {
      compact[id] = { name: entry.name, auras: sortObject(entry.auras) };
    }
  }
  return sortObject(compact);
}

function parseWikiMapAram(raw) {
  const entries = {};
  const re = /\["([^"]+)"\]\s*=\s*\[=\[([\s\S]*?)\]=\]/g;
  for (const m of raw.matchAll(re)) {
    const key = m[1].trim();
    const norm = m[2].replace(/\s+/g, " ").trim();
    entries[key] = { hash: sha12(norm), preview: norm.slice(0, 120) };
  }
  return sortObject(entries);
}

function parseKiwiAugments(kiwi) {
  const spells = new Map();
  for (const [k, v] of Object.entries(kiwi)) {
    if (Array.isArray(v?.mSpell?.DataValues)) {
      spells.set(k.toLowerCase(), v.mSpell.DataValues);
    }
  }
  const augs = {};
  for (const a of Object.values(kiwi)) {
    if (typeof a?.AugmentNameId !== "string") continue;
    const key = a.AugmentNameId;
    const dv = {};
    const rows = spells.get(String(a.RootSpell || "").toLowerCase()) ?? [];
    for (const d of rows) {
      const name = d?.name || d?.mName || "";
      const rawVal = Array.isArray(d?.values)
        ? d.values[0]
        : Array.isArray(d?.mValues)
          ? d.mValues[0]
          : undefined;
      if (name && typeof rawVal === "number" && Number.isFinite(rawVal)) {
        dv[name] = round4(rawVal);
      }
    }
    augs[key] = {
      tags: Number(a.mAugmentTags ?? 0),
      build: Number(a.mBuildTags ?? 0),
      dv: sortObject(dv),
    };
  }
  return sortObject(augs);
}

async function collectLiveSnapshot() {
  const warnings = [];
  const referencedIds = extractReferencedItemIds();

  // 1. Core official endpoints (required)
  const versions = await fetchJson(URLS.ddVersions);
  const ddVersion = versions[0];
  if (!ddVersion || !/^\d+\.\d+\.\d+$/.test(ddVersion)) {
    throw new Error(`Invalid DDragon version: ${ddVersion}`);
  }

  const [ddItemRes, ddChampRes, cdMetaRes, cdKiwiRes, cdItemsRes] =
    await Promise.all([
      fetchJson(URLS.ddItem(ddVersion)),
      fetchJson(URLS.ddChamps(ddVersion)),
      fetchJson(URLS.cdMeta).catch((e) => {
        warnings.push(
          `CommunityDragon content-metadata 抓取失敗: ${e.message}`,
        );
        return null;
      }),
      fetchJson(URLS.cdKiwi, { timeoutMs: 35000 }).catch((e) => {
        warnings.push(`CommunityDragon kiwi.bin.json 抓取失敗: ${e.message}`);
        return null;
      }),
      fetchJson(URLS.cdItems, { timeoutMs: 35000 }).catch((e) => {
        warnings.push(`CommunityDragon v1/items.json 抓取失敗: ${e.message}`);
        return null;
      }),
    ]);

  // 2. Wiki & Telemetry (best-effort; transient failures become warnings)
  const [wikiChampRaw, wikiMapRaw, aramggData, opggRaw] = await Promise.all([
    fetchText(URLS.wikiChampData, { timeoutMs: 30000 }).catch((e) => {
      warnings.push(`League Wiki ChampionData 抓取失敗: ${e.message}`);
      return null;
    }),
    fetchText(URLS.wikiMapAram, { timeoutMs: 25000 }).catch((e) => {
      warnings.push(`League Wiki MapChanges/aram 抓取失敗: ${e.message}`);
      return null;
    }),
    (async () => {
      const cfg = await fetchJson(URLS.aramggCfg, { timeoutMs: 20000 });
      const man = await fetchJson(`https://data.dtodo.cn${cfg.manifest}`, {
        timeoutMs: 20000,
      });
      const file = man.files?.find((f) => f.path === "champions.json");
      const champs = file
        ? await fetchJson(`https://data.dtodo.cn${file.url}`, {
            timeoutMs: 20000,
          })
        : null;
      return { cfg, champs };
    })().catch((e) => {
      warnings.push(`ARAMGG 2400 即時資料抓取失敗: ${e.message}`);
      return null;
    }),
    fetchJson(URLS.opggAram, { timeoutMs: 25000 }).catch((e) => {
      warnings.push(`OP.GG 450 即時資料抓取失敗: ${e.message}`);
      return null;
    }),
  ]);

  // Build normalized tracked items table
  const cdItemMap = new Map();
  if (Array.isArray(cdItemsRes)) {
    for (const row of cdItemsRes) cdItemMap.set(String(row.id), row);
  }
  const trackedItems = {};
  for (const id of referencedIds) {
    const dd = ddItemRes.data?.[id];
    const cd = cdItemMap.get(id);
    if (!dd && !cd) continue; // Skip non-item numeric constants (e.g., 1048, 2000)
    const entry = {
      name: dd?.name || cd?.name || `#${id}`,
      inDDragon: Boolean(dd),
      price: dd?.gold?.total ?? cd?.priceTotal ?? null,
      ha: dd ? dd.maps?.["12"] !== false : null,
      purchasable: dd ? dd.gold?.purchasable !== false : null,
      inStore: dd ? dd.inStore !== false : cd?.inStore !== false,
      stats: dd?.stats ? sortObject(dd.stats) : {},
      descHash: sha12(normalizeDesc(dd?.description || cd?.description || "")),
    };
    if (cd) {
      entry.cdPrice = cd.priceTotal ?? null;
      entry.cdInStore = cd.inStore !== false;
      entry.cdDescHash = sha12(normalizeDesc(cd.description || ""));
    }
    trackedItems[id] = entry;
  }

  // Champion roster
  const champions = {};
  for (const [alias, c] of Object.entries(ddChampRes.data || {})) {
    champions[String(c.key)] = {
      alias,
      name: c.name,
      partype: c.partype,
    };
  }

  // CommunityDragon Mayhem augments (raw client .bin DataValues!)
  const [wiki, game, cass] = await Promise.all([
    fetchText("https://wiki.leagueoflegends.com/en-us/ARAM:_Mayhem?action=raw"),
    fetchJson(
      "https://raw.communitydragon.org/latest/game/items.cdtb.bin.json",
    ),
    fetchJson(
      "https://raw.communitydragon.org/latest/game/data/characters/cassiopeia/cassiopeia.bin.json",
    ),
  ]);
  if (!cdKiwiRes) throw Error("KIWI availability could not be verified");
  const rules = sortObject({
    ...parseMayhem(wiki, champions),
    ...gameOverrides(game, cass, cdKiwiRes),
  });
  const kiwiAugments = cdKiwiRes ? parseKiwiAugments(cdKiwiRes) : null;

  // Wiki ARAM auras & map overrides
  const aramAuras = wikiChampRaw ? parseWikiAuras(wikiChampRaw) : null;
  const aramMapOverrides = wikiMapRaw ? parseWikiMapAram(wikiMapRaw) : null;

  // Live win-rate telemetry
  const opggWr = {};
  if (Array.isArray(opggRaw?.data)) {
    for (const c of opggRaw.data) {
      const s = c.average_stats;
      if (s && typeof s.win_rate === "number") {
        opggWr[String(c.id)] = {
          wr: round4(s.win_rate),
          play: Number(s.play ?? 0),
        };
      }
    }
  }

  const aramggWr = {};
  if (Array.isArray(aramggData?.champs?.data)) {
    for (const c of aramggData.champs.data) {
      if (typeof c.stats?.winRate === "number") {
        aramggWr[String(c.id)] = {
          name: c.name || c.alias,
          wr: round4(c.stats.winRate),
          pick: round4(c.stats.pickRate ?? 0),
        };
      }
    }
  }

  return {
    snapshot: {
      schemaVersion: 2,
      rules,
      ddVersion,
      cdBuild: cdMetaRes?.version ?? null,
      aramggGamePatch: aramggData?.cfg?.gamePatch ?? null,
      aramggDataVersion: aramggData?.cfg?.dataVersion ?? null,
      championCount: Object.keys(champions).length,
      champions: sortObject(champions),
      trackedItemCount: Object.keys(trackedItems).length,
      trackedItems: sortObject(trackedItems),
      kiwiAugmentCount: kiwiAugments ? Object.keys(kiwiAugments).length : null,
      kiwiAugments,
      aramAuras,
      aramMapOverrides,
      telemetry: {
        opgg450: Object.keys(opggWr).length ? sortObject(opggWr) : null,
        aramgg2400: Object.keys(aramggWr).length ? sortObject(aramggWr) : null,
      },
    },
    warnings,
  };
}

function diffSnapshots(base, live, warnings) {
  const sections = {
    patch: [],
    champions: [],
    itemsCritical: [],
    itemsModified: [],
    kiwiStealth: [],
    aramAuras: [],
    aramMapOverrides: [],
    wrAnomalies: [],
    infoOnly: [],
  };
  const affectedFiles = new Set();
  const bundle = sortObject(
    JSON.parse(readFileSync(resolve(ROOT, "data/mayhem.json"), "utf8")),
  );
  if (
    bundle.patch !== live.ddVersion.split(".").slice(0, 2).join(".") ||
    ["bands", "changes"].some(
      (k) => JSON.stringify(bundle[k]) !== JSON.stringify(live.rules[k]),
    )
  ) {
    sections.kiwiStealth.push(
      "Bundled Mayhem catalog differs from the current patch",
    );
    affectedFiles.add("data/mayhem.json");
  }
  for (const key of [
    "bands",
    "changes",
    "values",
    "disabled",
    "serpentineGrace",
  ]) {
    if (JSON.stringify(base.rules?.[key]) !== JSON.stringify(live.rules[key])) {
      sections.kiwiStealth.push("Mayhem / ARAM · " + key + " changed");
      affectedFiles.add("data/mayhem.json");
      affectedFiles.add("src-tauri/src/advisor.rs");
    }
  }

  // 1. Official Patch / Client Build
  if (base.ddVersion !== live.ddVersion) {
    sections.patch.push(
      `DDragon 官方版本變更：\`${base.ddVersion}\` → \`${live.ddVersion}\``,
    );
    affectedFiles.add("scripts/verify-offmeta.mjs");
    affectedFiles.add("src-tauri/snapshot.json");
    affectedFiles.add("data/official-drift-baseline.json");
  }
  if (
    base.aramggGamePatch &&
    live.aramggGamePatch &&
    base.aramggGamePatch !== live.aramggGamePatch
  ) {
    sections.patch.push(
      `ARAMGG 遊戲版本變更：\`${base.aramggGamePatch}\` → \`${live.aramggGamePatch}\``,
    );
    affectedFiles.add("src-tauri/snapshot.json");
  }
  if (
    base.cdBuild &&
    live.cdBuild &&
    base.cdBuild !== live.cdBuild &&
    base.ddVersion === live.ddVersion
  ) {
    sections.infoOnly.push(
      `CommunityDragon 客戶端建置更新（同版本微補丁）：\`${base.cdBuild}\` → \`${live.cdBuild}\``,
    );
  }
  if (
    base.aramggDataVersion &&
    live.aramggDataVersion &&
    base.aramggDataVersion !== live.aramggDataVersion
  ) {
    sections.infoOnly.push(
      `ARAMGG 資料快照更新：\`${base.aramggDataVersion}\` → \`${live.aramggDataVersion}\``,
    );
  }

  // 2. Champion roster
  const baseChampIds = new Set(Object.keys(base.champions || {}));
  const liveChampIds = new Set(Object.keys(live.champions || {}));
  for (const id of liveChampIds) {
    if (!baseChampIds.has(id)) {
      const c = live.champions[id];
      sections.champions.push(
        `新增英雄：\`${c.name}\` (\`${c.alias}\`, ID \`${id}\`, 資源 \`${c.partype}\`)`,
      );
      affectedFiles.add("src-tauri/src/comp.rs");
      affectedFiles.add("src-tauri/src/combos/catalog.rs");
      affectedFiles.add("src-tauri/snapshot.json");
    } else if (base.champions[id].partype !== live.champions[id].partype) {
      const c = live.champions[id];
      sections.champions.push(
        `英雄資源類型變更：\`${c.name}\` (\`${base.champions[id].partype}\` → \`${c.partype}\`)`,
      );
      affectedFiles.add("src-tauri/src/advisor/planner.rs");
    }
  }

  // 3. Tracked Items (Map 12 legality, price, stats, passive hash)
  const allItemIds = new Set([
    ...Object.keys(base.trackedItems || {}),
    ...Object.keys(live.trackedItems || {}),
  ]);
  for (const id of [...allItemIds].sort((a, b) => Number(a) - Number(b))) {
    const b = base.trackedItems?.[id];
    const l = live.trackedItems?.[id];
    if (!b && l) {
      sections.infoOnly.push(`新增追蹤裝備：\`${id}\` ${l.name}`);
      continue;
    }
    if (b && !l) {
      sections.itemsCritical.push(
        `裝備自官方資料消失：\`${id}\` **${b.name}**（原價 ${b.price ?? "?"}g）`,
      );
      affectedFiles.add("src-tauri/src/advisor/offmeta.json");
      affectedFiles.add("src-tauri/src/advisor/planner.rs");
      affectedFiles.add("src-tauri/src/advisor/styles.rs");
      continue;
    }
    const changes = [];
    let critical = false;
    if (b.ha !== l.ha) {
      changes.push(`咆嘯深淵 Map 12 可用性 \`${b.ha}\` → \`${l.ha}\``);
      critical = true;
    }
    if (b.purchasable !== l.purchasable) {
      changes.push(`可購買狀態 \`${b.purchasable}\` → \`${l.purchasable}\``);
      critical = true;
    }
    if (b.inStore !== l.inStore) {
      changes.push(`商店上架 \`${b.inStore}\` → \`${l.inStore}\``);
      critical = true;
    }
    if (b.price !== l.price) {
      changes.push(`價格 \`${b.price}g\` → \`${l.price}g\``);
    }
    if (JSON.stringify(b.stats) !== JSON.stringify(l.stats)) {
      const statKeys = new Set([
        ...Object.keys(b.stats || {}),
        ...Object.keys(l.stats || {}),
      ]);
      const statDiffs = [];
      for (const sk of [...statKeys].sort()) {
        if (b.stats?.[sk] !== l.stats?.[sk]) {
          statDiffs.push(
            `${sk}: ${b.stats?.[sk] ?? 0} → ${l.stats?.[sk] ?? 0}`,
          );
        }
      }
      if (statDiffs.length) changes.push(`屬性（${statDiffs.join(", ")}）`);
    }
    if (b.descHash !== l.descHash) {
      changes.push(
        `被動／說明文案數值變更（\`${b.descHash}\` → \`${l.descHash}\`）`,
      );
    } else if (b.cdDescHash && l.cdDescHash && b.cdDescHash !== l.cdDescHash) {
      changes.push(
        `CommunityDragon 客戶端裝備文案暗改（\`${b.cdDescHash}\` → \`${l.cdDescHash}\`）`,
      );
    }
    if (
      b.cdPrice != null &&
      l.cdPrice != null &&
      b.cdPrice !== l.cdPrice &&
      b.price === l.price
    ) {
      changes.push(
        `CDragon 價格與 DDragon 出現落差（\`${b.cdPrice}g\` → \`${l.cdPrice}g\`）`,
      );
    }
    if (changes.length) {
      const line = `\`${id}\` **${l.name}**：${changes.join("；")}`;
      if (critical) sections.itemsCritical.push(line);
      else sections.itemsModified.push(line);
      affectedFiles.add("src-tauri/src/advisor/offmeta.json");
      affectedFiles.add("src-tauri/src/advisor/planner.rs");
      affectedFiles.add("src-tauri/src/advisor/styles.rs");
      if (critical) affectedFiles.add("src-tauri/src/advisor/health.rs");
    }
  }

  // 4. CommunityDragon kiwi.bin.json (Stealth Mayhem Augment Hotfix Detector!)
  if (base.kiwiAugments && live.kiwiAugments) {
    const bKeys = Object.keys(base.kiwiAugments);
    const lKeys = Object.keys(live.kiwiAugments);
    const bSet = new Set(bKeys);
    const lSet = new Set(lKeys);
    for (const k of lKeys) {
      if (!bSet.has(k)) {
        sections.kiwiStealth.push(`新增海克斯增幅裝置：\`${k}\``);
        affectedFiles.add("src-tauri/src/advisor/affinity.rs");
        affectedFiles.add("src-tauri/snapshot.json");
      }
    }
    for (const k of bKeys) {
      if (!lSet.has(k)) {
        sections.kiwiStealth.push(`移除海克斯增幅裝置：\`${k}\``);
        affectedFiles.add("src-tauri/src/advisor/planner.rs");
        affectedFiles.add("src-tauri/src/advisor/offmeta.json");
      }
    }
    for (const k of lKeys) {
      if (!bSet.has(k)) continue;
      const b = base.kiwiAugments[k];
      const l = live.kiwiAugments[k];
      const diffs = [];
      if (b.tags !== l.tags) diffs.push(`tags \`${b.tags}\` → \`${l.tags}\``);
      if (b.build !== l.build)
        diffs.push(`build \`${b.build}\` → \`${l.build}\``);
      const dvKeys = new Set([
        ...Object.keys(b.dv || {}),
        ...Object.keys(l.dv || {}),
      ]);
      for (const dk of [...dvKeys].sort()) {
        if (b.dv?.[dk] !== l.dv?.[dk]) {
          diffs.push(
            `${dk}: \`${b.dv?.[dk] ?? "無"}\` → \`${l.dv?.[dk] ?? "無"}\``,
          );
        }
      }
      if (diffs.length) {
        sections.kiwiStealth.push(`\`${k}\`：${diffs.join("、")}`);
        affectedFiles.add("src-tauri/src/advisor.rs");
        affectedFiles.add("src-tauri/src/advisor/planner.rs");
        affectedFiles.add("src-tauri/src/advisor/affinity.rs");
        affectedFiles.add("src-tauri/snapshot.json");
      }
    }
  }

  // 5. League Wiki ARAM Balance Auras
  if (base.aramAuras && live.aramAuras) {
    const ids = new Set([
      ...Object.keys(base.aramAuras),
      ...Object.keys(live.aramAuras),
    ]);
    for (const id of [...ids].sort((a, b) => Number(a) - Number(b))) {
      const b = base.aramAuras[id];
      const l = live.aramAuras[id];
      const name = l?.name || b?.name || live.champions?.[id]?.name || `#${id}`;
      const bA = b?.auras || {};
      const lA = l?.auras || {};
      const keys = new Set([...Object.keys(bA), ...Object.keys(lA)]);
      const diffs = [];
      for (const k of [...keys].sort()) {
        if (bA[k] !== lA[k]) {
          diffs.push(`${k}: \`${bA[k] ?? 1}\` → \`${lA[k] ?? 1}\``);
        }
      }
      if (diffs.length) {
        sections.aramAuras.push(`**${name}** (\`${id}\`)：${diffs.join("、")}`);
        affectedFiles.add("src-tauri/src/comp.rs");
        affectedFiles.add("src-tauri/snapshot.json");
      }
    }
  }

  // 6. League Wiki MapChanges/aram overrides
  if (base.aramMapOverrides && live.aramMapOverrides) {
    const keys = new Set([
      ...Object.keys(base.aramMapOverrides),
      ...Object.keys(live.aramMapOverrides),
    ]);
    for (const k of [...keys].sort()) {
      const b = base.aramMapOverrides[k];
      const l = live.aramMapOverrides[k];
      if (!b && l) {
        sections.aramMapOverrides.push(
          `新增 ARAM 專屬改動 **${k}**：${l.preview}`,
        );
      } else if (b && !l) {
        sections.aramMapOverrides.push(`移除 ARAM 專屬改動 **${k}**`);
      } else if (b.hash !== l.hash) {
        sections.aramMapOverrides.push(
          `調整 ARAM 專屬改動 **${k}**（\`${b.hash}\` → \`${l.hash}\`）：${l.preview}`,
        );
      }
    }
    if (sections.aramMapOverrides.length) {
      affectedFiles.add("src-tauri/src/advisor/offmeta.json");
      affectedFiles.add("src-tauri/src/advisor/planner.rs");
    }
  }

  // 7. Statistical Win-Rate Shock Detector (Server-side stealth nerf heuristic)
  if (base.telemetry?.opgg450 && live.telemetry?.opgg450) {
    for (const [id, l] of Object.entries(live.telemetry.opgg450)) {
      const b = base.telemetry.opgg450[id];
      if (
        !b ||
        l.play < WR_SHOCK_OPGG_MIN_GAMES ||
        b.play < WR_SHOCK_OPGG_MIN_GAMES
      )
        continue;
      const diffPp = (l.wr - b.wr) * 100;
      if (Math.abs(diffPp) >= WR_SHOCK_OPGG_PP) {
        const name = live.champions?.[id]?.name || `#${id}`;
        const sign = diffPp > 0 ? "+" : "";
        sections.wrAnomalies.push(
          `[ARAM 450 · OP.GG] **${name}** (\`${id}\`)：${(b.wr * 100).toFixed(2)}% → ${(l.wr * 100).toFixed(2)}%（**${sign}${diffPp.toFixed(2)} pp**，n=${l.play.toLocaleString("en-US")}）`,
        );
      }
    }
  }
  if (base.telemetry?.aramgg2400 && live.telemetry?.aramgg2400) {
    for (const [id, l] of Object.entries(live.telemetry.aramgg2400)) {
      const b = base.telemetry.aramgg2400[id];
      if (!b) continue;
      const diffPp = (l.wr - b.wr) * 100;
      if (Math.abs(diffPp) >= WR_SHOCK_ARAMGG_PP) {
        const sign = diffPp > 0 ? "+" : "";
        sections.wrAnomalies.push(
          `[Mayhem 2400 · ARAMGG] **${l.name}** (\`${id}\`)：${(b.wr * 100).toFixed(2)}% → ${(l.wr * 100).toFixed(2)}%（**${sign}${diffPp.toFixed(2)} pp**）`,
        );
      }
    }
  }
  if (sections.wrAnomalies.length) {
    affectedFiles.add("src-tauri/src/advisor/offmeta.json");
    affectedFiles.add("src-tauri/src/comp.rs");
  }

  const actionableCount =
    sections.patch.length +
    sections.champions.length +
    sections.itemsCritical.length +
    sections.itemsModified.length +
    sections.kiwiStealth.length +
    sections.aramAuras.length +
    sections.aramMapOverrides.length +
    sections.wrAnomalies.length;

  const fingerprint = sha12(
    JSON.stringify({
      patch: sections.patch,
      champions: sections.champions,
      itemsCritical: sections.itemsCritical,
      itemsModified: sections.itemsModified,
      kiwiStealth: sections.kiwiStealth,
      aramAuras: sections.aramAuras,
      aramMapOverrides: sections.aramMapOverrides,
      wrAnomalies: sections.wrAnomalies,
    }),
  );

  return {
    hasDrift: actionableCount > 0,
    actionableCount,
    fingerprint,
    sections,
    affectedFiles: [...affectedFiles].sort(),
    warnings,
    meta: {
      baseDd: base.ddVersion,
      liveDd: live.ddVersion,
      baseCdBuild: base.cdBuild,
      liveCdBuild: live.cdBuild,
      baseAramgg: base.aramggDataVersion,
      liveAramgg: live.aramggDataVersion,
      checkedItems: live.trackedItemCount,
      checkedAugments: live.kiwiAugmentCount,
      checkedChampions: live.championCount,
    },
  };
}

function renderList(title, items, limit = 40) {
  if (!items.length) return "";
  const shown = items.slice(0, limit);
  const rest = items.length - shown.length;
  const lines = shown.map((x) => `- ${x}`).join("\n");
  return `### ${title}（${items.length} 項）\n\n${lines}${
    rest > 0 ? `\n- … 其餘 ${rest} 項請見本次 Actions 執行紀錄` : ""
  }\n\n`;
}

function renderMarkdown(report) {
  const { meta, sections, affectedFiles, warnings, hasDrift, actionableCount } =
    report;
  const statusLine = hasDrift
    ? `偵測到 **${actionableCount} 項** 官方改動、客戶端暗改或勝率異常，建議覆核裝備配搭與推薦邏輯。`
    : `未偵測到需要修改出裝或演算法的官方改動或暗改（所有基線一致）。`;

  let md = `## RiftZero 官方改動與暗改自動監察報告\n\n`;
  md += `${statusLine}\n\n`;
  md += `| 監察來源 | 基線版本 | 即時狀態 |\n`;
  md += `| --- | --- | --- |\n`;
  md += `| Riot Data Dragon | \`${meta.baseDd}\` | \`${meta.liveDd}\`（追蹤 ${meta.checkedItems} 件裝備 · ${meta.checkedChampions} 位英雄） |\n`;
  md += `| CommunityDragon 客戶端二進位 (\`kiwi.bin\`) | \`${meta.baseCdBuild ?? "N/A"}\` | \`${meta.liveCdBuild ?? "N/A"}\`（追蹤 ${meta.checkedAugments ?? 0} 張海克斯原始數值） |\n`;
  md += `| ARAMGG 2400 快照 | \`${meta.baseAramgg ?? "N/A"}\` | \`${meta.liveAramgg ?? "N/A"}\` |\n\n`;

  md += renderList("1. 官方版本更新", sections.patch);
  md += renderList(
    "2. 關鍵裝備失效／移出咆嘯深淵（必須修正）",
    sections.itemsCritical,
  );
  md += renderList("3. 追蹤裝備數值／價格／被動改動", sections.itemsModified);
  md += renderList(
    "4. CommunityDragon 海克斯原始二進位改動（含未公告暗改）",
    sections.kiwiStealth,
  );
  md += renderList("5. 新增英雄或資源改動", sections.champions);
  md += renderList(
    "6. ARAM 英雄平衡光環改動（百分比增減傷／治療／急加速）",
    sections.aramAuras,
  );
  md += renderList(
    "7. ARAM 專屬技能／裝備覆寫改動（MapChanges/aram）",
    sections.aramMapOverrides,
  );
  md += renderList(
    "8. 勝率突變警示（疑似伺服器端純暗改或環境劇變）",
    sections.wrAnomalies,
  );

  if (sections.infoOnly.length) {
    md += renderList(
      "備註（無實質數值改動之建置／快照更新）",
      sections.infoOnly,
    );
  }
  if (warnings.length) {
    md += renderList("上游連線警告（非改動警示）", warnings);
  }

  if (affectedFiles.length) {
    md += `### 建議覆核與修正的專案檔案\n\n`;
    for (const f of affectedFiles) md += `- [ ] \`${f}\`\n`;
    md += `\n修正完成並通過驗證後，執行以下指令更新監察基線：\n\n`;
    md +=
      "```bash\npnpm verify:offmeta && pnpm verify:combos\npnpm watchdog:update\ncargo test --manifest-path src-tauri/Cargo.toml\n```\n";
  }
  return md;
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  const { snapshot, warnings } = await collectLiveSnapshot();

  if (opts.mode === "update") {
    if (
      !snapshot.kiwiAugments ||
      !snapshot.aramAuras ||
      !snapshot.aramMapOverrides
    ) {
      throw new Error(
        `Refusing to write incomplete baseline; warnings: ${warnings.join("; ")}`,
      );
    }
    mkdirSync(dirname(opts.baseline), { recursive: true });
    writeFileSync(
      opts.baseline,
      JSON.stringify(snapshot, null, 2) + "\n",
      "utf8",
    );
    console.log(
      `Updated baseline ${opts.baseline} · DDragon ${snapshot.ddVersion} · ${snapshot.trackedItemCount} items · ${snapshot.kiwiAugmentCount} kiwi augments · ${Object.keys(snapshot.aramAuras).length} ARAM auras · ${Object.keys(snapshot.aramMapOverrides).length} map overrides`,
    );
    return;
  }

  console.log(
    "Mayhem",
    Object.keys(snapshot.rules.changes).length,
    "champions",
    snapshot.rules.bands.length,
    "bands",
    snapshot.rules.disabled.length,
    "disabled augments",
  );
  const base = JSON.parse(readFileSync(opts.baseline, "utf8"));
  const report = diffSnapshots(base, snapshot, warnings);
  const markdown = renderMarkdown(report);

  if (opts.out) {
    mkdirSync(dirname(opts.out), { recursive: true });
    writeFileSync(opts.out, markdown, "utf8");
  }
  if (opts.json) {
    mkdirSync(dirname(opts.json), { recursive: true });
    writeFileSync(opts.json, JSON.stringify(report, null, 2) + "\n", "utf8");
  }

  console.log(markdown);
  if (report.hasDrift) {
    console.log(
      `DRIFT DETECTED: ${report.actionableCount} item(s) [fingerprint=${report.fingerprint}]`,
    );
    process.exitCode = 2;
  } else {
    console.log(
      `CLEAN: DDragon ${snapshot.ddVersion} · ${snapshot.trackedItemCount} items · ${snapshot.kiwiAugmentCount ?? 0} augments · 0 actionable drift`,
    );
  }
}

main().catch((err) => {
  console.error("WATCHDOG FATAL:", err?.stack || err);
  process.exitCode = 1;
});
