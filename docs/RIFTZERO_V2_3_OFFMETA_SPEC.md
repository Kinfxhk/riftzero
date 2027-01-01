# RiftZero v2.3 — Comprehensive ARAM Off-Meta & Cross-Class Playstyle Engine Spec

Upgrade RiftZero from `v2.2.0` to **`v2.3.0`** to provide comprehensive, Riot-Wiki-verified coverage of **off-meta, hybrid, and cross-class ARAM / ARAM: Mayhem builds** (e.g., AP / Ult-CDR Ashe, AP Lucian, AP Twitch, AP Varus, AP Kai'Sa, AP Nasus, AP Rengar, AP Jarvan IV, AP Jax, AP Xin Zhao, AP Malphite/Blitzcrank/Amumu/Nunu/Cho'Gath/Zac, Heartsteel Tank Fizz/Akali/Katarina/Diana/Ekko/Veigar, AD Crit Thresh, AD On-Hit Twisted Fate/Kennen/Neeko/Lulu/Bard/LeBlanc, Lethality Caitlyn/Sivir/Jinx/Xayah, Enchanter Shield Lee Sin/Orianna) with full **LCU Shop + Rune + Skill Order + Hextech Augment** synchronization in **both ARAM (450) and ARAM: Mayhem (2400)**.

> **Non-negotiable invariants**:
> - Preserve ALL existing `v2.0.0` + Grok 4.7 P0/P1/P2 fixes, `v2.1.0` counterfactual route engine, and `v2.2.0` quantitative skill combo engine (`122/122` Wiki combo checks).
> - Authentic **League of Legends Client (Hextech)** aesthetic only — ZERO emojis, ZERO rounded-2xl / AI-slop cards, ZERO raw augment win-rate % displays (Riot policy compliance).
> - Public repo hygiene — ZERO local filesystem paths, personal tags, hostnames, or secrets anywhere in code, docs, or tests.

---

## 1. Root Causes Fixed in `v2.2.0` Playstyle Clustering (`src-tauri/src/advisor/styles.rs`)

Live Patch `16.24.6` ARAMGG audit exposed five concrete gaps that `v2.3.0` must fix:

1. **Hybrid Ult-CDR Builds Torn Apart (Ashe Example)**:
   - On Ashe (`22`), ARAMGG's top 4 items are `3118` 惡意 (`66.0%`), `4005` 帝王命令 (`63.3%`), `4628` 視界專注 (`44.7%`), and `6696` 公理弧刃 (`32.1%`).
   - Strict single-bucket classification sent `3118`/`4628` to `ap_burst`, `4005` to `enchanter` (dropped for `< 2` items), and `6696` to `lethality` (dropped for `< 2` items), destroying the real **主R大招流** build!
   - **Fix**: Add a 9th archetype `StyleId::UltHaste` (`"ult_haste"`, default label `"大招冷卻"`), and support curated hybrid item rosters so cross-bucket synergies (`3118` + `4005` + `4628` + `6696`) stay unified in one coherent playstyle.
2. **Phantom ADC `Bruiser` Clusters Crowding Out Real Off-Meta Builds**:
   - `3072` 嗜血者 and `2517` 無盡飢渴 were classified unconditionally as `Bruiser`, creating fake `"鬥士續戰"` styles on pure marksmen (`Caitlyn`, `Lucian`, `Sivir`) and pushing real off-meta clusters past the style cap.
   - **Fix**: For `role(champ, "marksman")` champions without `fighter`/`tank` roles, treat `3072` (嗜血者) as `Crit` (or sustain extension) rather than spawning a standalone `Bruiser` cluster, and do not promote a `Bruiser` cluster on pure marksmen unless real bruiser anchors (`3078` 三相 / `3161` 朔極 / `3071` 黑切 / `3053` 血手 / `6610` 突破天際 / `3073` 海克斯板甲) are present.
3. **Bridge Item Stripping (`納什之牙 3115`, `海克斯科技槍刃 3146`, `暮夜與黎明 2510`)**:
   - `3115` 納什之牙 was locked exclusively to `Onhit`, removing it from AP-onhit builds like **AP Twitch**, **AP Varus**, **AP Kayle**, **AP Xin Zhao**, **AP Volibear**, and **AP Jax**.
   - **Fix**: Curated off-meta builds define exact ordered `core`/`late`/`boots` (including bridge items like `3115`, `4005`, `6696`, `3146`, `2510`, `3084`) and never have those explicit items stripped out by generic class filters!
4. **Overly Aggressive Pruning (`3` Style Cap + `10%` Cutoff)**:
   - Real ARAMGG clusters (e.g. **AP Varus** 4 items, **AP Zeri** 5 items, **Heartsteel Tank Fizz/Akali/Jarvan**, **AD Twisted Fate**, **Lethality Sivir/MF**, **AP Thresh**) were dropped by the `3`-style cap or `10%` threshold.
   - **Fix**: Lower secondary derived-cluster weight threshold from `10%` to `4%` (still requiring `>= 2` distinct items) and allow up to **`5`** total playstyles per champion (statistical mainstream + statistical niche + curated off-meta).
5. **Playstyles Disabled in Standard ARAM (450)**:
   - `v2.2.0` skipped playstyles in `aram` (`450`) mode in both `advisor.rs` and `src/work.tsx`.
   - **Fix**: Enable `playstyles`, `activeStyle`, `PlaystyleSelector`, LCU Shop syncing, LCU Rune syncing, and Skill Order switching for **BOTH `mayhem` (2400) AND `aram` (450)**!

---

## 2. Comprehensive Wiki-Verified ARAM Off-Meta Compendium (`src-tauri/src/advisor/offmeta.rs` + `src-tauri/src/advisor/offmeta.json`)

Embed a clean, maintainable JSON catalog (`include_str!("offmeta.json")`) covering **at least 70 iconic, distinct ARAM off-meta & cross-class builds across 60+ champions** spanning all 7 categories:

| Category ID | Chinese Label | Examples (must ALL be included & Wiki-verified) |
|---|---|---|
| `ult_cdr` | `大招冷卻` | **Ashe (22)** 主R大招流 (`3118+4005+4628+6696`), **Gangplank (41)** AP全圖核彈 (`3118+6653+4645`), **Karthus (30)** 惡意終極大招 (`3118+4645+3089`), **Nocturne (56)** 公理大招流 (`6696+126697+3073`), **Miss Fortune (21)** 公理穿甲大招 (`6696+126697+6694`) |
| `ad_to_ap` | `AD轉AP` | **Miss Fortune (21)** AP E灼燒 (`2503+6653+4645`), **Kai'Sa (145)** AP W狙擊 (`6655+4645+4628`), **Lucian (236)** AP W消耗 (`6655+3118+4645`), **Twitch (29)** AP E毒爆 (`3115+3089+4645`), **Varus (110)** AP 枯萎秒坦 (`3115+4645+3089`), **Kog'Maw (96)** AP 遠程砲台 (`3040+3118+4645`), **Ezreal (81)** AP W+R秒殺 (`3118+3100+4645`), **Zeri (221)** AP 穿牆雷射 (`3118+4645+3089`), **Nasus (75)** AP E圈灼燒 (`2503+6653+3116`), **Jarvan IV (59)** AP E旗消耗 (`2503+6653+3118`), **Rengar (107)** AP 雙W核彈 (`3100+3118+4645`), **Jax (24)** AP 瞬爆 (`3100+4645+3157`), **Xin Zhao (5)** AP 吸血 (`3115+4633+4645`), **Shyvana (102)** AP 噴火龍 (`2503+4645+4628`), **Shaco (35)** AP 魔盒 (`2503+6653+3118`), **Udyr (77)** AP 鳳凰灼燒 (`2503+6653+3116`), **Volibear (106)** AP 納什峽谷 (`3115+4633+3065`), **Irelia (39)** AP 核爆 (`3118+3100+4645`), **Warwick (19)** AP Q咬秒殺 (`3100+3115+4645`), **Tryndamere (23)** AP 轉轉回血 (`3115+3100+3089`), **Smolder (901)** AP W消耗 (`2503+6653+3116`), **Tristana (18)** AP 跳爆 (`3118+4645+3089`) |
| `tank_to_ap` | `坦轉AP` | **Malphite (54)** AP 核彈撞擊, **Maokai (57)** AP 樹苗灼燒, **Blitzcrank (53)** AP 勾人秒殺, **Amumu (32)** AP 核彈開戰, **Nautilus (111)** AP 勾爆, **Nunu (20)** AP 滾雪球核彈, **Alistar (12)** AP 撞飛瞬殺, **Cho'Gath (31)** AP Q擊飛核爆, **Zac (154)** AP 飛天核彈, **Gragas (79)** AP 炸桶瞬殺, **Tahm Kench (223)** AP 舌舔核爆, **Galio (3)** AP 英雄降臨, **Sejuani (113)** AP 衝撞核爆, **Thresh (412)** AP 燈籠鉤爆, **Sion (14)** 穿甲送死拆塔 (under `adc_lethality` or `tank_to_ap`—categorize Sion Lethality under `lethality_offmeta`!) |
| `heartsteel_tank` | `心之鋼坦` | **Fizz (105)** 心之鋼坦流, **Akali (84)** 心之鋼坦流, **Katarina (55)** 心之鋼特效坦 (`3084+3748+3153`), **Diana (131)** 心之鋼坦流, **Ekko (245)** 心之鋼冰拳坦 (`3084+6662+2502`), **Veigar (45)** 純坦法師 (`3084+3121+3083+3089`), **Swain (50)** 純坦不死魔, **Tryndamere (23)** 心之鋼坦流, **Bard (432)** 心之鋼坦流, **Jarvan IV (59)** 純坦開戰, **Lee Sin (64)** 純坦開戰 |
| `ap_to_ad` | `AP轉AD` | **Twisted Fate (4)** AD 攻速暴擊 (`3153+3094+3124`), **Kennen (85)** AD 攻速暈控 (`3153+3124+3091`), **Neeko (518)** AD 攻速三環 (`3153+3124+3115`), **LeBlanc (7)** AD 拉打暴擊 (`3087+3094+3031`), **Ahri (103)** AD 靈活特效 (`3087+3153+3124`), **Lulu (117)** AD 攻速皮克斯 (`3153+3124+3091`), **Thresh (412)** AD 暴擊一鞭 (`6676+3031+3094`), **Bard (432)** AD 暴擊 (`3094+3031+6676`), **Teemo (17)** 攻速特效 (`3115+3153+3124`), **Kayle (10)** 暴擊射手 (`3032+3031+3085`), **Katarina (55)** AD 特效 (`3153+6672+3302`) |
| `support_offmeta` | `輔助輸出/盾流` | **Karma (43)** AP 核彈RQ, **Sona (37)** AP 巫妖爆發, **Janna (40)** AP 颶風消耗, **Nami (267)** AP 帝王爆發, **Rakan (497)** AP 瞬殺, **Ivern (427)** AP 小菊爆發, **Renata (888)** 攻速被動流, **Bard (432)** AP 爆發, **Lee Sin (64)** 護盾輔助流 (`6617+3107+3065`), **Orianna (61)** 護盾輔助流 (`6617+3504+6616`) |
| `lethality_offmeta` | `穿甲消耗` | **Caitlyn (51)** 穿甲大招一槍, **Sivir (15)** 穿甲Q消耗, **Jinx (222)** 穿甲W+R狙擊, **Xayah (498)** 穿甲Q+E消耗, **Varus (110)** 穿甲Q狙擊, **Kalista (429)** 穿甲Q拔矛, **Sion (14)** 穿甲拆塔核彈 |

### Schema for each entry in `src-tauri/src/advisor/offmeta.json`

```json
{
  "champId": 22,
  "style": "ult_haste",
  "title": "主R大招流",
  "category": "ult_cdr",
  "offmeta": true,
  "starter": [3802, 2003],
  "core": [3118, 4005, 4628],
  "late": [6696, 3137, 3089, 2503],
  "boots": [3158, 3020],
  "skills": ["W", "Q", "E"],
  "runes": {
    "primaryStyleId": 8200,
    "subStyleId": 8100,
    "selectedPerkIds": [8229, 8224, 8210, 8237, 8126, 8106, 5007, 5008, 5001]
  },
  "scalingNote": "R 120% AP 魔傷 · 惡意+帝王命令+公理弧刃極限壓縮大招冷卻",
  "keyAugments": ["ultimaterevolution", "recursion", "eureka", "skilledsniper", "infernalconduit"],
  "antiAugments": ["backtobasics"],
  "wikiChecks": [
    {
      "page": "Ashe/Enchanted_Crystal_Arrow",
      "checks": ["120% AP"]
    }
  ]
}
```

### Mandatory `scripts/verify-offmeta.mjs` Live Verification Gate

Create `scripts/verify-offmeta.mjs` (modeled after `scripts/verify-combos.mjs`) and require **100% pass with zero failures**:
1. Fetch live DDragon latest `item.json`, `runesReforged.json`, and `championFull.json`:
   - Every `champId` must exist in `championFull.json`.
   - Every item in `starter`, `core`, `late`, `boots` must exist in `item.json` AND have `maps["12"] === true` (available on Howling Abyss!). Note: use `126697` (Howling Abyss Hubris), NOT `6697`! Also verify `3802` 遺失的章節 / `3112` 守護者寶珠 / `3184` 守護者戰鎚 / `2051` 守護者號角 starter costs `<= 1400G`!
   - Every `runes` object must have valid `primaryStyleId`, `subStyleId` (`!= primaryStyleId`), and 9 `selectedPerkIds`: `[keystone (primary slot 0), primary slot 1, primary slot 2, primary slot 3, secondary minor A, secondary minor B (distinct slots in subStyleId!), shard1 (5008|5005|5007), shard2 (5008|5010|5001), shard3 (5001|5011|5013)]`.
   - Every `keyAugments` / `antiAugments` key must match a real normalized augment key present in `snapshot.json` `db["aug"]` (with a clear check so zero typos sneak in!).
   - Every `(champId, style)` pair must be unique in `offmeta.json`.
2. Fetch live Riot Wiki `https://wiki.leagueoflegends.com/en-us/Template:Data_<page>?action=raw` for EVERY `wikiChecks` entry across all entries in `offmeta.json` (using `User-Agent: RiftZero-OffMetaCheck/2.3 (+https://github.com/Kinfxhk/riftzero)` with polite concurrency & retries) and assert EVERY declared scaling ratio / mechanic pattern matches the live Wiki text! If ANY ratio in our `scalingNote` differs from the live Wiki (e.g. a recent patch changed AP% scaling), **FIX the ratio in `offmeta.json` to match the live Wiki truth**!

---

## 3. Unified Merge, Auto-Resolution & Hextech Augment Math (`src-tauri/src/advisor/`)

1. **`Playstyle` enriched fields** (serialized camelCase in `analysis.playstyles` AND `analysis.activeStyle`):
   - `id`: `StyleId` (including new `"ult_haste"`)
   - `label`: display label — uses curated `title` if available (e.g. `"主R大招流"`, `"AP W消耗流"`, `"AD 暴擊一鞭"`), else default `StyleId::label()`
   - `category`: optional string (`"ult_cdr"`, `"ad_to_ap"`, `"tank_to_ap"`, `"heartsteel_tank"`, `"ap_to_ad"`, `"support_offmeta"`, `"lethality_offmeta"`)
   - `offmeta`: `bool` (`true` when curated off-meta / non-mainstream alternative, `false` when mainstream statistical style; note: if a curated build like Ashe `ult_haste` or Malphite `ap_burst` is ALSO backed by massive ARAMGG stats, keep `category` populated so it shows in the Off-Meta Explorer while `share` reflects its real statistical weight!)
   - `curated`: `bool`
   - `starter`, `core`, `late`, `boots`, `skills`, `runes` (optional overrides when curated)
   - `scalingNote`: optional string
   - `keyAugments`: optional `Vec<u64>` (resolved real augment IDs from `db["aug"]` so the UI can show icons/tooltips for recommended Mayhem augments!)
   - `share`, `winRate` (real ARAMGG numbers when present; `share: 0.0` / `winRate: null` for purely curated niche builds — NEVER invent fake win rates!)

2. **Safe Auto-Resolution (`Resolution::resolve`)**:
   - **Rule 1 (Never hijack mainstream default silently)**: Purely curated niche builds (`curated && share == 0.0`, like AP Lucian or AD Thresh) MUST NOT become the `"auto"` default at 0 items / 0 augments! `"auto"` always picks the champion's real statistical mainstream style first (`reason: "版本主流"`).
   - **Rule 2 (Manual selection always wins)**: Clicking any off-meta pill locks immediately (`reason: "手動切換流派"`).
   - **Rule 3 (Live owned-item detection locks off-meta!)**: In `commitment(db, owned, styles)`, check BOTH standard item-style gold AND curated hybrid signatures (e.g. owning `3118` 惡意 + `4005` 帝王命令 on Ashe -> locks `ult_haste`; owning `>= 2400G` of AP items on Lucian -> locks curated `ap_burst` `"AP W消耗流"`!).
   - **Rule 4 (Hard-pivot augment unlocks curated off-meta!)**: Picking `ADAPt` (`1205`) on an AD champion with a curated AP off-meta build (`Lucian`, `Twitch`, `Varus`, `Kai'Sa`, `Ashe`, `Zeri`, `Jax`, `Rengar`, `Xin Zhao`, etc.) auto-resolves straight to that curated AP build with its real items/skills/runes!
   - **Rule 5 (Team comp tie-breaker)**: Only uses statistically-backed styles (`share >= 0.12`) so auto-comp doesn't randomly force AD Thresh when a team lacks AD.

3. **Hextech Augment Scoring (`advisor.rs`)**:
   - **`UltHaste` affinity**: Matches augments with `tags & 1024` (大招連鎖), `build & 2048` (技能加速), `burn_haste(k)`, `ultimaterevolution`, `adapt`, `jeweledgauntlet`.
   - **`Back to Basics` (`基本功夫`) conflict**: Whenever `active.id == UltHaste` OR active style's `antiAugments` contains `k`, set `conflict = Some("禁用大招，與大招流衝突")` and apply `-45` (`tier = "避雷"`)!
   - **Curated `keyAugments` synergy**: If an offered card matches the active playstyle's `keyAugments`, add `+6` and note `"流派核心海克斯"`.
   - **`pivot()` & `build` output (BOTH 2400 and 450!)**:
     - Always emit `playstyles` and `activeStyle` in BOTH `mayhem` AND `aram` modes.
     - In `build`, also emit `starter`, `boots`, `core`, `late`, `counter`, `skills`, `runes` reflecting the active playstyle (using the curated off-meta build's exact `starter`/`core`/`late`/`boots`/`skills`/`runes` when selected, preserving hybrid items like `4005` + `6696` on Ashe and `3115` on AP Twitch/Varus without stripping them!).

4. **LCU Full Sync (`src-tauri/src/engine.rs` + `src-tauri/src/lcu.rs`)**:
   - **`lcu::item_set`**: Uses `advice["build"]` (including `starter`, `boots`, `core`/`path`, `late`, `counter`) and active style's display `label` in the Item Set title (e.g. `[RiftZero] 艾希 · 主R大招流 16.24`) in **BOTH 2400 and 450**!
   - **`engine::perform` (`"runes"` and `"auto"`)**: Computes `advice = advisor::analyze(&db, &detail, &inputs)` and uses `advice["build"]["runes"]` if it has valid `selectedPerkIds`, falling back to `b["runes"]`! That way, switching to `主R大招流` on Ashe or `AP W消耗流` on Lucian and syncing runes pushes the **exact matching off-meta rune page**!
   - **Catalog exposure (`data.rs` / `main.rs`)**: Expose a lightweight `offmetaIndex` summary map in `bootstrap` (or via a dedicated `offmeta_catalog` Tauri command) listing every curated off-meta build (`champId`, `style`, `title`, `category`, `scalingNote`, `core`) so the Champion Tiers page can filter/browse all off-meta champions instantaneously without fetching 173 champion detail files!

---

## 4. Authentic LoL Hextech Frontend Upgrades (`src/`)

1. **Playstyle Selector in BOTH 2400 & 450 (`src/work.tsx`)**:
   - Remove the `u.activeMode !== "mayhem"` guard in `PlaystyleSelector`!
   - Display mainstream styles first, followed by a subtle brass divider or compact `[黑科技]` / `[冷門]` tag on `offmeta === true` buttons so the player can immediately distinguish mainstream vs off-meta builds without visual clutter.
   - Underneath the selector strip, when the active style has a `scalingNote` (or `keyAugments` in Mayhem), render a compact recessed LoL Hextech callout bar showing:
     - Mechanism & Wiki-verified scaling note (e.g. `R 120% AP 魔傷 · 惡意+帝王命令+公理弧刃極限壓縮大招冷卻`)
     - Up to 4 tiny `22px` Mayhem `keyAugments` icons with hover tooltips (when in Mayhem 2400 mode)
2. **Dynamic `BuildPanel` (`src/work.tsx`, `src/domain.ts`, `src/useRift.ts`)**:
   - When switching playstyle, immediately update displayed **Starter**, **Boots**, **Core/Path**, **Late/Counter**, **Skill Max Order (`skills`)**, and **Runes (`runes`)** in `BuildPanel`!
   - In Champ Select, when the user manually clicks a playstyle and clicks `套用符文` (or `立即同步至遊戲商店`), pass the active `style` to BOTH `"shop"` AND `"runes"` commands so LCU receives the matching playstyle's items AND runes!
3. **Off-Meta / Black-Tech Explorer on Champion Tiers Page (`src/pages.tsx`)**:
   - Add a clean filter strip on `英雄榜` allowing one-click filtering by:
     - `全部英雄` | `黑科技總覽` | `AD轉AP` | `大招冷卻` | `坦轉AP` | `心之鋼坦` | `AP轉AD` | `輔助輸出/盾` | `穿甲消耗`
   - When viewing any off-meta filter, display each matching champion's portrait, curated build `title`, `category` tag, `core` 3 item icons (`24px` square), and concise `scalingNote` — clicking any row opens that champion's full inspector **pre-selected to that exact off-meta playstyle** so the user can inspect or immediately sync it!
4. **Demo Mode & Offline Snapshot (`src-tauri/snapshot.json`, `src/domain.ts`)**:
   - Ensure `Ashe (22)` and `Lucian (236)` (and existing 12+ champions) are present in `snapshot.json` with real ARAMGG items so offline mode & tests verify Ashe's hybrid `主R大招流` (`3118 + 4005 + 4628 + 6696`) and Lucian's curated `AP W消耗流` seamlessly!

---

## 5. Mandatory Verification Gates

1. `node scripts/verify-offmeta.mjs` — **100% pass** (live DDragon 16.24 items on HA map 12 + legal rune pages + valid augment keys + live Riot Wiki scaling verification with **ZERO drift**).
2. `node scripts/verify-combos.mjs` — **122/122 pass** (regression check).
3. Rust unit tests (`cargo test`) — add comprehensive tests covering:
   - Ashe (`22`) derives unified `ult_haste` (`主R大招流`) containing `3118`, `4005`, `4628`, `6696` + `Crit` + `Onhit`, and flags `backtobasics` as `避雷`!
   - Lucian (`236`) has NO phantom `Bruiser` cluster, defaults to `Crit` on `"auto"`, exposes curated `ap_burst` (`AP W消耗流`), auto-pivots to `AP W消耗流` on `ADAPt` or `>= 2400G` AP items, and outputs matching AP runes + `W > E > Q` skills!
   - Twitch (`29`) & Varus (`110`) AP builds preserve `3115` 納什之牙 as core item #1 and are never dropped by style caps!
   - Standard ARAM (`450`) returns `playstyles`, `activeStyle`, and style-specific `build` (items + runes + skills)!
   - `offmeta.json` structural integrity test (count >= 70 builds across >= 60 champions, zero duplicate `(champId, style)`, valid rune arrays).
   - All existing `v2.1` + `v2.2` tests still pass (updating the single legacy `aram["activeStyle"].is_null()` test to verify ARAM 450 playstyle support).
4. Frontend tests (`pnpm typecheck`, `pnpm test -- --run`, `pnpm build`) — add tests for ARAM 450 `PlaystyleSelector`, off-meta badge/scalingNote rendering, and Champion Tiers off-meta category filtering.
5. Rust lint & format (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`).
6. Update version to **`2.3.0`** in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, and UI header badge (`RIFTZERO V2.3`) + update public `README.md` / `README_WINDOWS.txt` / `FILES.txt`.
7. Rebuild Windows x64 artifacts cleanly with UTF-8 locale (`LANG=en_US.UTF-8 LC_ALL=en_US.UTF-8 XWIN_ACCEPT_LICENSE=yes pnpm tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc && sh scripts/package-windows.sh`), verify NSIS payload + ZIP integrity + PE32+ x64 + SHA-256 (`dist-windows/SHA256SUMS.txt`), and verify ZERO emojis / ZERO local path leaks!
