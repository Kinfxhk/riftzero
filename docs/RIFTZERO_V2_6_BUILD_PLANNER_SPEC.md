# RiftZero v2.6 — Slot-Aware Build Planner, Full Item-Augment & Enemy Counter Engine, and Update Alerts Spec

Upgrade RiftZero from `v2.5.1` to **`v2.6.0`** to resolve every P0 recommendation-credibility defect uncovered across the 173-champion × 244-augment audit, add real **live enemy item + enemy augment counter-building**, fix **1st vs 2nd item sequencing & all 14 item-upgrade/quest augments** (including `1336 升級無盡之刃`), and ship a **prominent, non-obstructive GitHub Update Notification**.

> **Non-negotiable invariants**:
> - Preserve ALL existing `v2.0`–`v2.5.1` features (Grok 4.7 fixes, v2.1 counterfactual routes, v2.2 122/122 Wiki combos, v2.3 81/81 Wiki off-meta builds & dual-queue LCU sync, v2.4/v2.5.1 720p–4K HUD with all 5 shop anchors including `bottom_left` & `bottom_hud`, v2.5 dynamic patch health & 3-policy + per-champion custom pins).
> - **Authentic LoL Hextech UI** — ZERO emojis in `src/`, ZERO oversized corner radii, ZERO raw Augment win-rate % displays (Riot policy compliance).
> - **Public repo hygiene** — ZERO local filesystem paths, personal tags, hostnames, or secrets anywhere in code, docs, or tests.

---

## 1. Fix P0 Classification & Auto-Selection Defects (`styles.rs`, `health.rs`, `affinity.rs`)

1. **Fix `item_style()` Misclassifications**:
   - `123430` 殞落之祭 (Mayhem AP Crit item: 55 AP + 25% Crit) MUST classify as **`ApBurst`**, NEVER AD `Crit`! (Fixes Karthus/Syndra/Rumble/Akali auto-defaulting to Infinity Edge!)
   - `6657` 時光之杖 (Rod of Ages) MUST classify as **`ApBurst` / `ApBurn`**, NEVER `Enchanter`! (Fixes Lux auto-defaulting to Enchanter!)
   - Keep `3003`/`3040` 大天使/熾天使 in AP (`ApBurst`), `3004`/`3042` 魔劍正宗/終極魔劍 in physical (`Lethality`/`Bruiser`), `3119`/`3121` 凜冬/芬布爾 in `Tank`.
2. **Minimum Popularity Floor for Auto Eligibility (`health.rs`)**:
   - Any non-pinned playstyle with **`share < 0.08` (8%)** MUST have `auto_eligible = false` (prevents 0.44% Crit Karthus, 0.86% Crit Syndra, 1.52% Enchanter Lux, 3.23% Tank Zilean from EVER winning Auto!).
   - NEVER pad a champion's core 1–3 with generic `style.anchors()` items that do not appear in the champion's data (unless manually selected curated recipe or explicitly triggered by an item-upgrade/quest augment).
3. **Canonical Purchasable Tear Item Mapping (`data.rs`, `planner.rs`, `domain.ts`)**:
   - Normalize `3040 → 3003`, `3042 → 3004`, `3121 → 3119` in recommended buy paths so the player is always directed to the actual purchasable store item.
   - In both Rust `advisor` AND frontend `plan()` (`domain.ts`), treat owning EITHER the precursor OR evolved ID (`3003`↔`3040`, `3004`↔`3042`, `3119`↔`3121`) as owning that slot — zero duplicate purchases or full-price re-charging!
   - Fix `plan()` component credit cloning bug so owned components are NOT double-credited across multiple future target items!

---

## 2. Unified Slot-Aware Build Planner (`src-tauri/src/advisor/planner.rs`)

Replace the ad-hoc `raw_build()` prepend logic (and REMOVE the `advisor.rs:412` early return that skipped all augment/cap/enemy checks for the 81 curated builds!) with a **single unified `planner::build_plan(...)`** shared by `score()`, `route()`, `pivot()`, and `lcu::item_set`:

### A. True 1st-Item vs 2nd-Item vs 3rd-Item Sequencing (`SlotRole`)
Classify items deterministically by build timing role so **buy order makes sense on ALL 173 champions**:
- **Slot 1 (`OpenerMana` / `OpenerCombat`)**:
  - Mana-reliant mages (`champ["mana"] == "魔力"` and AP build): MUST start with a **Mana Opener** (`6655 盧登`, `2503 黑焰`, `3118 惡意`, `3003 大天使`, `6657 時光之杖`) BEFORE `4645 黯影之炎` or `3089 死亡之帽`!
  - Never put two Lost Chapter items (`6655`, `2503`, `3118`) inside Core 1–3 UNLESS player picked `溢流 (1311)` or `因心成體 (1056)`!
  - Marksmen / Crit ADCs: start with a **1st-item ADC Opener** (`3032 雲陶`, `6676 蒐集者`, `3153 殞落`, `6672 海妖`, `3087 史提克`, `3508 奪魄之鐮`) BEFORE `3031 無盡之刃` (unless Crit >= 50% from `痛恨一擊` — see below!).
  - Bruisers / Fighters: start with a **1st-item Bruiser Opener** (`3078 三相`, `6692 星蝕`, `6610 突破天際`, `6631 步履`, `3074 狂怒九頭蛇`, `3748 泰坦九頭蛇`, `3071 黑切`, `4633 峽谷`, `3084 心鋼`) BEFORE `6333 死亡之舞` or `3156 魔提斯`!
  - Hybrid Mainstream Anchoring: When using a mainstream (non-curated) style, preserve **ordered OP.GG `core_items`** (filtering bare components like Tear `3070` / Dirk `3134` out of full-item slots) when compatible with the active style — fixing **Lux/Syndra/Orianna/Ahri** (`盧登 → 雷霆/黯影 → 死帽`), **Jinx** (`雲陶 → 颶風 → 無盡`), **Ezreal** (`三相 → 魔劍 → 精進/席利妲`), **Yasuo/Yone** (`殞落/雲陶 → 盾弓/無盡 → 死舞`), **Mordekaiser** (`峽谷 → 冰杖 → 振奮`), **Darius/Aatrox** (`三相/星蝕/突破天際 → 死舞`), **Swain** (`黑焰/時光 → 冰杖 → 振奮`)!
- **Slot 2 (`AmplifierMid` / `CritCapstone` when ready)**:
  - Mid-game spikes (`4645 黯影`, `4646 雷霆`, `6653 黎安卓`, `3116 冰杖`, `3085 颶風`, `6675 那歐`, `3031 無盡` when 1+ crit item/augment present, `6333 死舞`, `3075/3110/3065/2502`).
- **Slot 3+ (`ApCapstone` / `PercentPen` / `SituationalDefense`)**:
  - `3089 死亡之帽` belongs at **Slot 3+** (NEVER Slot 1; Slot 2 ONLY with `烏莉特的法帽 1156` free rod!).
  - `3036 多明尼克`, `3033 致死`, `3135 虛空`, `3137 死墓`, `6694 席利妲` belong at **Slot 3–4**, dynamically shifted earlier or later by Enemy Tank/Resist analysis!
  - `3157 中婭`, `3102 女妖`, `3156 魔提斯`, `3814 夜色緣界`, `6673 盾弓` are NEVER forced to Slot 1!

### B. All 14 Verified Item-Upgrade / Quest Augments + Fixed Generic Augment Rules + Slot-1 vs Slot-2+ Timing
Track `owned_completed` (count of completed items >= 2000G already owned by the player) so recommendations adapt cleanly to **Slot 1 (0 items) vs Slot 2+ (1+ items already bought)**:

| Augment ID / Key | Required Item(s) & Exact Slot Timing Rule |
|---|---|
| `1336` `upgrade_ie` (**升級無盡之刃**) | Requires **`3031 無盡之刃`**! If `used_crit >= 0.50` (`痛恨一擊` / 2 crit items) OR `owned_completed >= 1` with any crit item → **Immediate NEXT item** (`"升級無盡 · 立即補無盡之刃"`). If Slot 1 (`0` crit items, `used_crit < 0.50`) → **Slot 1 Crit opener (`雲陶/蒐集者`) → Slot 2 locked `3031 無盡之刃`** (`"升級無盡 · 首件暴擊後第2件鎖定無盡"`). Boosts Crit path toward 100%! |
| `1320` `upgrade_collector` (**升級收藏家**) | Lock **`6676 蒐集者`** at **Slot 1 / immediate next** (early execute & +50G stacking). |
| `1152` `quest_steelyourheart` (**心鋼起來**) | Lock **`3084 雄心之鋼`** at **Slot 1 / immediate next** (warn if picked at Slot 4 late). |
| `1156` `quest_woogletswitchcap` (**烏莉特的法帽**) | Queue **`3089 死亡之帽`** + **`3157 中婭沙漏`** at Slots 2–3 (Slots 1–2 if manaless; free Needlessly Large Rod!). |
| `1318` `upgrade_zh` (**升級中婭沙漏**) | Insert **`3157 中婭沙漏`** at **Slot 2** (never Slot 1 on mana-hungry mages). |
| `1319` `upgrade_immolate` (**升級獻祭**) | Lock **`3068 日炎聖盾`** (or **`6664 虛偽光彩`** if enemy `apPct >= 60%`) at **Slot 1 / next** for gold farming. |
| `1361` `quest_voidimmolation` (**伊卡西亞殞落**) | Lock **`3068 日炎聖盾`** + **`6664 虛偽光彩`** at **Slots 1 & 2**. |
| `1379` `upgrade_swordofblossom` (**升級破曉綻放之劍**) | Lock **`124011 破曉綻放之劍`** at **Slot 1 / next** (only if item legal in catalog). |
| `1996` `upgrade_sheen` (**升級閃耀劍**) | Lock class-matched Sheen item at **Slot 1 / next**: `3100 巫妖` (AP), `3078 三相` (AD/Bruiser/Marksman), `6662 寒冰霸拳` (Tank). |
| `2140` `upgrade_ravenous` (**升級狂怒九頭蛇**) | Lock **`3074 狂怒九頭蛇`** at **Slot 1 / next**. |
| `2141` `quest_ultrahydra` (**究極九頭蛇**) | Queue **`3074 狂怒`**, **`6698 瀆神`**, **`3748 泰坦九頭蛇`** into Slots 1–3. |
| `2143` `upgrade_sunderedsky` (**升級突破天際**) | Lock **`6610 突破天際`** at **Slot 1 / next**. |
| `2157` `upgrade_deathdance` (**升級死亡之舞**) | Lock **`6333 死亡之舞`** at **Slot 2** (after combat opener). |
| `3150` `upgrade_stormsurge` (**升級雷霆風暴**) | Lock **`4646 雷霆風暴`** at **Slot 2** (Slot 1 if manaless). |
| `1047` `itscritical` (**痛恨一擊 +50% Crit**) | On Crit ADCs, elevates **`3031 無盡之刃`** to **Slot 1/2** immediately (already at 50–75% Crit!) and stops crit overbuying past 100%! |
| `1311` `overflow` & `1056` `mindtomatter` (**溢流／因心成體**) | On mana champions (`champ["mana"] == "魔力"`), promote Max-Mana items (`3003 大天使`, `2503 黑焰`, `3118 惡意`, `6657 時光`, `3119 凜冬`, `3110 冰心`) into Slots 1–2! |
| `1002` `apexinventor` (**頂尖發明家**) | **NO LONGER forces Zhonya+Banshee 1st!** Enhances cooldown items matching champion role & proper slot: Tank (`3084 心鋼`, `2502 無盡絕望`, `3119 凜冬`), Bruiser (`6692 星蝕`, `6610 突破天際`, `3053 血手`), Mage (`6655 盧登` 1st → `3157 沙漏` 2nd/3rd), Marksman (`6673 盾弓` 3rd), Enchanter (`3107 贖罪`, `3222 米凱`), Lethality (`3142 妖夢`, `3814 夜色`). |
| `1205` `adapt` (**靈活轉換**) | **NEVER recommends `3004 魔劍正宗` on manaless champions** (Vladimir, Mordekaiser, Katarina, Akali, Rumble, Kennen, etc.)! Keeps champ's AP opener & uses conversion-efficient items cleanly. |
| `1206` `escapade` (**轉換惡作劇**) | **NEVER forces `3115 納什之牙` on non-AS assassins/bruisers** (Zed, Darius, Aatrox)! Only suggests `3115` on AS/on-hit users; otherwise keeps AD core + late defensive AP→AD (`3157` Slot 3–4). |
| `1095` `jeweledgauntlet` (**寶石手套**) | Preserves 1st Mana Opener on mana mages, then elevates `4645 黯影` (Slot 2) → `3089 死帽` (Slot 3)! |
| `backtobasics` (**基本功夫**) | Disables R → **strips `3118 惡意` & `6696 公理弧刃`** from recommended path automatically (replaces `3118` with `6655 盧登` / `2503 黑焰`)! |

- **Unify `route()` & `pivot()`**: `route(card)` uses the exact same `planner::build_plan` AND filters out already-owned items (including evolved Tear equivalents!) so candidate card previews ONLY list the next 3 unowned items to buy!
- **Ensure Crit budget & AS 2.5 cap apply to BOTH curated AND mainstream builds** (updating the old legacy tests in `advisor.rs:975–1001` that asserted curated builds ignored caps/augments!).

---

## 3. Live Enemy Counter-Building Engine (`engine.rs`, `advisor/planner.rs`, `work.tsx`, `visuals.tsx`)

1. **Richer Live Enemy Telemetry (`engine.rs`)**:
   - In `live()`, extract per enemy: `id`, `owned`, `level`, `kills`, `deaths`, `assists` (from `allPlayers[].scores`) — weighting damage threat toward fed carries!
2. **Enemy Threat Analysis (`advisor.rs` — single source of truth)**:
   - Accept `enemies: [{ id, owned, kills?, deaths?, assists?, level? }]` AND optional `enemyThreats: { giant?: bool, heal?: bool, shield?: bool, resist?: bool }` (for enemy Mayhem augments observed on Tab!) in `advisor::analyze()`.
   - Compute `enemyAnalysis`:
     - `apPct` (damage mix weighted by enemy items + KDA + champion base damage)
     - `tankCount`, `hpStackers` (`3084`/`3083`/`2502`/`3119`/`3121`/`3068`/`6664` or `enemyThreats.giant`), `armorStackers`, `mrStackers`
     - `healCount` (healers + self-heal champs + lifesteal/omnivamp/heal items + `enemyThreats.heal`)
     - `shieldCount` (shielding champs + shield items `6673`/`3156`/`3040`/`3121`/`3053`/`6692`/`3190` + `enemyThreats.shield`)
     - `recommendations`: concise structured counter-build advice array (`[{ kind, label, items, reason }]`, e.g., `"敵方無坦／無疊血 · 延後百分比穿透，優先爆發"`, `"針對敵方多坦／心鋼／巨人 · 第3件提前切坦"`, `"敵方高回復 · 以致死宣告取代多明尼克"`, `"敵方厚盾 · 推薦巨蛇鋒牙破盾"`, `"敵方高魔傷 (74%) · 優先水星靴／魔防"`).
3. **Concrete Augment & Item Adjustments**:
   - **Augment `1195 巨人殺手 (Giant Slayer)`**:
     - Enemy `tankCount == 0 && hpStackers == 0 && !enemyThreats.giant` → `-14` score + note `"敵方無坦／無變大 · 增傷偏低"`!
     - Enemy `tankCount >= 2 || hpStackers >= 1 || enemyThreats.giant` → `+12` score + note `"針對敵方多坦／變大"`!
   - **Item Path**:
     - **0 tanks / 0 HP stackers / 0 armor-MR stackers / `!giant` / `!resist`**: demote `%Pen` (`3036`/`3135`/`6694`) out of Core 3 to Slot 4–5 (favor burst/flat pen/crit/sustain) and note why!
     - **Multi-tank / Heartsteel / `enemyThreats.giant` / `resist`**: promote class tank-buster (`3036`/`3033` Crit, `3153` On-Hit, `6653`/`3135` AP, `3071` Bruiser, `6694` Lethality) into Slot 3!
     - **High healing (`healCount >= 2 || enemyThreats.heal`)**: auto-swap `3036 → 3033 致死宣告` on Crit/ADC, or slot `3165 黑魔禁書` (AP) / `6609 鍊鋸之劍` (Bruiser/Lethality) / `3075 荊棘` (Tank) into Slot 3–4!
     - **Heavy shields (`shieldCount >= 2 || enemyThreats.shield`)**: elevate `6695 巨蛇鋒牙` (AD/Lethality/Bruiser) or `4645 黯影之炎` (AP)!
     - **Skewed enemy damage (`apPct >= 70%` or `apPct <= 30%`)**: adapt Tank/Bruiser boots (`3111` vs `3047`) and defensive counter slot (`2504`/`4401`/`3156`/`3102` vs `3143`/`3110`/`6333`/`3157`)!
4. **Live UI Clarity & Workflow Honesty (`work.tsx`, `visuals.tsx`, `useRift.ts`)**:
   - In Live Match panel: add a compact **「敵方針對與海克斯威脅」** bar showing detected enemy stats + 4 fast 1-click Mayhem toggle chips (`敵方巨人/疊血`, `敵方吸血海克斯`, `敵方厚盾海克斯`, `敵方雙防海克斯`), immediately recalculating both items and `1195 巨人殺手` score!
   - In `ShopHUD` (expanded drawer): display concise 1-line **live adaptation reason** (e.g., `已記 2/4 · 升級無盡→第2件無盡` or `敵無坦 · 延後穿透`) using `notes` + `pickedCount`!
   - Fix misleading copy:
     - Never label ARAMGG unordered single-item stats as `"首件勝率"` or `"核心出裝順序"` (`lcu.rs`, `work.tsx`) — use `"熱門裝備參考"` / `"建議出裝順序"`!
     - Clarify champ-select `"已儲存開局裝備頁"` vs live `"本局即時出裝請看浮窗（選卡後按 Alt+1–4 記錄以連動）"`!
     - Fix `lastAuto.current` in `useRift.ts` so failed syncs can retry!

---

## 4. Prominent Non-Obstructive Update Notification (`src-tauri/src/updates.rs`, `store.rs`, `main.tsx`, `visuals.tsx`, `pages.tsx`)

1. **Backend (`src-tauri/src/updates.rs` + `store.rs` + `main.rs`)**:
   - Add `Config` fields (`#[serde(default)]`): `check_updates: bool` (default `true`), `dismissed_version: String` (default `""`).
   - Implement `check_update(force: bool)` querying `GET https://api.github.com/repos/Kinfxhk/riftzero/releases/latest` using `reqwest` with `User-Agent: RiftZero/<ver>`, `If-None-Match` ETag support, 24h cache in `riftzero_data/update_cache.json`, 8s timeout, SemVer comparison against `env!("CARGO_PKG_VERSION")`, ignoring drafts/prereleases/older versions, strictly validating `https://github.com/Kinfxhk/riftzero/releases/` URLs, and ZERO telemetry!
   - Expose Tauri commands `update_status`, `check_updates_now`, `open_release_url` (validates strict GitHub repo release URL before opening system browser via `open`/`cmd /C start`), plus return `appVersion: env!("CARGO_PKG_VERSION")` inside `bootstrap` so `main.tsx` NEVER hardcodes the version badge!
   - Run one non-blocking async update check shortly after app startup when `config.check_updates` is `true`, emitting `"update"` event to `"main"`.
2. **Three Clean LoL Hextech UI Surfaces (ZERO emojis!)**:
   - **Main Window Prominent Gold Banner** (directly below top `<header>`, visible across ALL tabs when `latest > current` and not dismissed/snoozed):
     - Crisp Hextech brass/gold bar: `新版本可用 · vX.Y.Z` (currently `v2.6.0`) + release headline + `[前往下載更新]` (primary Hextech button) + `[稍後提醒]` (snoozes this session) + `[略過此版]` (saves `dismissed_version`).
   - **In-Game Shop Drawer (DEAD + EXPANDED + NO AUGMENT OFFER ONLY)**:
     - Ultra-slim gold status line inside the existing fixed drawer geometry: `有新版 vX.Y.Z · 賽後查看` — strictly hidden while alive, in micro-pill mode, or while augment crown plates are open! Click-through preserved, never steals focus, never pops a browser!
   - **Settings Page (`設定 → 版本與更新`)**:
     - Shows current version, latest status (`已是最新` / `有新版 vX.Y.Z` / `暫時無法檢查`), last checked time, auto-check toggle, `[立即檢查更新]`, and `[恢復已略過版本]` (if any).

---

## 5. Mandatory Verification Gates

1. **Full 173-Champion × 244-Augment Invariant Test Suite (Rust `cargo test`)**:
   - Assert across ALL 173 champions (and snapshot + unit fixtures):
     - `123430 殞落之祭` classifies as `ApBurst`, NEVER `Crit`; Karthus, Syndra, Rumble, Akali NEVER default to Infinity Edge; Lux NEVER defaults to Enchanter!
     - No style with `share < 0.08` can win Auto!
     - Mana mages (`Lux`, `Syndra`, `Orianna`, `Ahri`) place a Mana Opener BEFORE `黯影之炎`/`死亡之帽` and NEVER place `死亡之帽` at Slot 1!
     - `1336 升級無盡之刃`: Slot 1 (0 crit items) → Crit opener 1st + `3031` 2nd; Slot 2+ (already owns 1 crit item or `痛恨一擊`) → `3031` immediate next item!
     - ALL 14 item-upgrade / quest augments (`1152`, `1156`, `1318`, `1319`, `1320`, `1336`, `1361`, `1379`, `1996`, `2140`, `2141`, `2143`, `2157`, `3150`) + `1311`/`1056` mana + `1002` Apex Inventor (no Zhonya+Banshee 1st!) + `1205` ADAPt (never Manamune on Vladimir/Mordekaiser/Akali!) + `1206` escAPADe (never Nashor's on Zed/Darius!) + `backtobasics` (strips `3118`/`6696`!) have dedicated passing assertions!
     - Enemy counter-building tests: 0-tank squishy enemy demotes `3036`/`3135` & penalizes `1195 巨人殺手`; Heartsteel / `enemyThreats.giant` promotes `3036`/`3153`/`6653` & boosts `1195 巨人殺手`; 2+ healers swap `3036 → 3033`; heavy shields recommend `6695`; skewed AP/AD adapts tank boots & resists!
     - Curated builds ALSO obey augment upgrades, Crit budget, AS 2.5 cap, and enemy counters!
     - Tear precursor/evolved equivalence (`3003`/`3040`, `3004`/`3042`, `3119`/`3121`) prevents double-buying!
     - SemVer update comparison, strict release URL validation, and legacy `Config` deserialization tests pass!
2. **Frontend Tests (`pnpm typecheck && pnpm test -- --run && pnpm build`)**:
   - Test Update Banner (main window + dismiss/snooze), Shop Drawer dead-only update badge (hidden when alive or collapsed!), Enemy Threat toggles + live adaptation line, `plan()` Tear equivalence & non-double-crediting of components!
3. **Full Regressions & Quality**:
   - `pnpm verify:offmeta` (81/81 PASS) & `pnpm verify:combos` (122/122 PASS)
   - `cd src-tauri && cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings`
   - Zero emojis in `src/`, zero local paths or secrets anywhere!
4. **Version Bump & Clean Windows x64 Release (`2.6.0`)**:
   - Bump version to **`2.6.0`** in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` (and dynamic version in `main.tsx`!), update `README.md`, `README_WINDOWS.txt`, and `FILES.txt`.
   - Cross-compile & package Windows x64 cleanly (`LANG=en_US.UTF-8 LC_ALL=en_US.UTF-8 XWIN_ACCEPT_LICENSE=yes pnpm tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc && sh scripts/package-windows.sh`), verifying PE32+ x64, ZIP integrity, NSIS extraction, and SHA-256 checksums in `dist-windows/SHA256SUMS.txt`.
