# RiftZero v2 — Windows ARAM & ARAM: Mayhem (海克斯大亂鬥) Companion Specification

## 1. Mission & Why v1 Failed

The legacy v1 codebase (synced read-only at `_legacy_v1_reference/`, alongside its two audits `riftzero_audit.md` and `mayhem_audit.md`) was a pure Rust `eframe/egui` + raw Win32 GDI app that felt rough and broke in real gameplay:
1. **Poor Visual UX**: Plain text lists in `egui` with **zero champion portraits, zero item icons, zero augment icons, zero rune icons**, and crude opaque Win32 GDI boxes (`overlay_win.rs`) that looked ugly on 4K HiDPI monitors.
2. **Fake / Weak Mayhem Data**: Used OP.GG *Arena* (2v2v2v2) stats covering only ~30/244 cards per champion + 2,500 lines of hand-tuned heuristics + broken `@Var@` tooltips replaced with `"一定"`.
3. **In-Game Shop Auto-Switch Incomplete**:
   - Only pushed static pre-game builds with `associatedMaps: [12]` (missing Practice Tool / custom map `[11, 12]`), no serialized write queue, no HTTP `413` fallback + read-back verification, and **never configured `ItemShop.CurrentTab = 2`** via LCU `/lol-game-settings/v1/game-settings` so players still landed on Riot's default "Recommended" tab instead of automatically seeing their champion's custom build!
   - Mid-game augment build pivots were invisible inside the match because LoL only loads LCU Item Sets at match start, and v1 lacked a crisp real-time live-gold / next-buy shop companion HUD.
4. **OCR & Overlay Pain Points**: 3-card-only hardcoded layout (modern ARAM: Mayhem can show **3 or 4 cards**!), missing `zh-TW` OCR capability guidance, no automatic augment-round detection, and bloated TFT/Ranked clutter that distracted from ARAM.

**RiftZero v2 Goal**: Build a flagship, ultra-lightweight, zero-ad, 100% Riot-compliant **Windows desktop companion (`Tauri v2` — Rust backend + React 19 / TypeScript / Tailwind CSS v4 frontend + native Win32/WebView2 transparent click-through overlays + native WinRT OCR)** laser-focused on **LoL ARAM (450) & ARAM: Mayhem / 海克斯大亂鬥 (2400 / KIWI)**, cross-compiled into a real verified **Windows x64 `.exe` + NSIS installer + portable zip**.

---

## 2. Target Project Location & Architecture

Create the new project at:
`/Users/m5-studio/.t3/scratch/2026-12-31-m4-m5-project-lol-aram-564a3d48/riftzero-v2`

### Stack
- **Shell & Backend**: **Tauri v2** (`src-tauri/`, Rust edition 2021/2024, `tokio`, `reqwest` with `rustls-tls`, `tokio-tungstenite`, `serde`, `serde_json`, `chrono`, `tracing`, `tracing-appender`, `windows` + `windows-sys` under `[target.'cfg(windows)'.dependencies]`).
- **Frontend**: **React 19 + TypeScript + Vite + Tailwind CSS v4 + Lucide icons** (`src/`).
- **Multi-Window Tauri Architecture**:
  1. `main`: Main Desktop Workbench (1240×800, min 980×660, custom dark/light titlebar or clean native frame, minimizes to system tray on close when enabled).
  2. `overlay-augment`: Transparent, frameless, always-on-top, click-through (`ignoreCursorEvents = true` / `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE`) card-aligned floating overlay positioned directly above the 3 (or 4!) in-game Hextech Augment cards on the LoL monitor!
  3. `overlay-shop`: Compact, transparent, click-through floating **Live Shop & Build Companion HUD** (toggleable via `Alt+B`, auto-shown during active ARAM matches if enabled) showing your adapted build path, owned-item checkmarks, live `currentGold` "可購買" highlight, augment pivot notes, and enemy AP/AD/Heal threat cues.
- **Compliance & Safety**:
  - **100% Riot-compliant**: Zero memory reading, zero DLL injection, zero input automation/macros. Strictly LCU REST/WebSocket (`127.0.0.1:{port}`), Live Client Data (`127.0.0.1:2999`), and local read-only screen capture via Windows WinRT OCR (`Windows.Media.Ocr`).
  - **Exclude from Capture**: Call `SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)` on EVERY RiftZero window on Windows (Win10 2004+) so OCR **never** reads RiftZero's own HUD!
  - **Zero Data Loss**:
    - Never wipe user custom Item Sets on LCU `GET` failure; strip ONLY `riftzero-*` / `[RiftZero]` sets.
    - Never delete a user's personal Rune page before `POST` succeeds; update `[RiftZero]` page in place.
    - Atomic disk writes (`write temp -> rename`) for config & every cache file; validate JSON before trusting any cache!
    - `#[serde(default)]` on all config structs; never overwrite corrupt `config.json` without backing it up first.
    - `panic = "unwind"` + crash hook writing to `riftzero_data/crash.log` and removing tray icon cleanly.
    - Never `.unwrap()` on `RwLock`/`Mutex` (use `.unwrap_or_else(|e| e.into_inner())` or `tokio::sync::RwLock`).

---

## 3. Verified Live Data Sources & Schemas

### A. ARAM: Mayhem Live Stats & Builds (`ARAMGG Client API` — Verified Live on Patch 16.24.6)
Base URL: `https://data.dtodo.cn`
1. **Config / Version Discovery**:
   `GET https://data.dtodo.cn/api/client/v1/config?locale=zh-TW`
   Returns:
   ```json
   {
     "gamePatch": "16.24",
     "dataVersion": "16.24.6",
     "manifest": "/api/client/v1/data/16.24.6/zh-TW/manifest.json"
   }
   ```
   (Also supports `locale=zh-CN` and `locale=en-US`.)
2. **Global Assets** (cached on disk by `dataVersion`, immutable):
   - `GET /api/client/v1/assets/{dataVersion}/zh-TW/champions.json`
     `{ "data": [{ "id": 4, "alias": "TwistedFate", "name": "逆命", "title": "卡牌大師", "roles": ["mage","marksman"], "iconUrl": "https://cdn.dtodo.cn/hextech/champion-icons/4.png", "stats": { "tier": 1, "winRate": 0.5642, "pickRate": 0.1191, "gamePatch": "16.24" } }] }`
   - `GET /api/client/v1/assets/{dataVersion}/zh-TW/augments.json`
     234+ real ARAM: Mayhem augments with official `zh-TW` names, **real resolved numeric `description` & `tooltip`** (NO `@Var@` "一定"!), `rarity` (`0=silver`, `1=gold`, `2=prismatic`), `rarityName`, `rarityDisplayName`, `iconUrl`, `key`, `stats` (`tier`, `winRate`, `pickRate`), and `topChampions`.
   - `GET /api/client/v1/assets/{dataVersion}/zh-TW/items.json`
     All items with `id`, `name`, `description`, `price`, `priceTotal`, `from`, `to`, `categories`, `inStore`, `iconUrl`.
   - `GET /api/client/v1/assets/{dataVersion}/zh-TW/summoner-spells.json`
     `id`, `name`, `iconUrl`.
3. **Per-Champion Mayhem Detail** (fetched on demand & cached per `dataVersion`):
   - `GET /api/client/v1/assets/{dataVersion}/zh-TW/champions/{championId}.json`
   - Contains:
     - `champion`: base info + stats
     - `augments`: ~110+ augments with **per-champion real Mayhem stats** (`stats.tier` 1..5, `stats.wins`, `stats.games`, `stats.winRate`, `stats.pickRate`, `stats.rank`, `stats.total`)
     - `items`: ~25 items with `id`, `isBoots`, `stats.wins`, `stats.games`, `stats.winRate`, `stats.pickRate`
     - `augmentTrios`: top 3-augment winning combinations (`augmentIds: [id1, id2, id3]`, `stats.wins`, `stats.games`, `stats.winRate`)
     - `build` / `builds`: `summonerSpells` (`summonerSpellIds`, `pickRate`, `winRate`), `skillOrders` (`skillKeys`, `pickRate`, `winRate`), `coreItems` (`[{ itemIds: [3031], games, wins, pickRate, winRate }]`), `fullItems`, `itemExtensions`, `situationalItems` (`[{ id, games, wins, pickRate, winRate }]`), `startingItems` (note: often `[]`, so merge starter items + runes from OP.GG ARAM!).

### B. OP.GG Standard ARAM (`450`) API (Verified Live)
- Tier list: `GET https://lol-api-champion.op.gg/api/global/champions/aram`
- Per-champion ARAM build + Runes + Starters + Boots:
  `GET https://lol-api-champion.op.gg/api/global/champions/aram/{championId}/none`
  Provides `runes` (primary/secondary/stat_mod IDs, play/win/pick_rate), `starter_items`, `boots`, `core_items`, `last_items`, `summoner_spells`, `skill_masteries`, `skills`.
  (Reuse parsing pattern from `_legacy_v1_reference/src/data/meta_lol.rs`.)

### C. Riot Data Dragon (Always-Current Patch & Reliable Icons/Metadata)
- `https://ddragon.leagueoflegends.com/api/versions.json` (never overwrite cached version with a hardcoded string on error!)
- `championFull.json`, `item.json`, `runesReforged.json`, `summoner.json` (`zh_TW`)
- Icon URLs (fallback if `cdn.dtodo.cn` fails):
  - Champion: `https://ddragon.leagueoflegends.com/cdn/{ver}/img/champion/{alias}.png`
  - Item: `https://ddragon.leagueoflegends.com/cdn/{ver}/img/item/{id}.png`
  - Spell: `https://ddragon.leagueoflegends.com/cdn/{ver}/img/spell/{key}.png`
  - Rune: `https://ddragon.leagueoflegends.com/cdn/img/{iconPath}`

### D. CommunityDragon KIWI Augment Mechanics (`kiwi.bin.json` + `cherry-augments.json`)
- `https://raw.communitydragon.org/latest/game/maps/modespecificdata/kiwi.bin.json`
- Extract official `mAugmentTags`, `mBuildTags`, and `mSpell.DataValues` (`CritChance`, `BaseCritChance`, `CritAPRatio`, `AttackSpeed`, etc.) so our local synergy/crit-overflow/AS-cap/build-pivot engine uses **exact Riot patch values** (fixing v1's DoubleTap phantom crit and Zealot missing AP ratio from `mayhem_audit.md`!).
- Also serves as resilient offline fallback if `data.dtodo.cn` is unavailable!

### E. League Wiki Official ARAM Hidden Balance Modifiers
- `https://wiki.leagueoflegends.com/en-us/Module:ChampionData/data?action=raw`
- Reuse the verified brace-aware Lua parser from `_legacy_v1_reference/src/data/aram_balance.rs` (`dmg_dealt`, `dmg_taken`, `healing`, `shielding`, `ability_haste`, `tenacity`, `energy_regen`, `total_as`).

---

## 4. Core Features & Detailed Requirements

### Feature 1: ARAM & ARAM: Mayhem Champion Select + Bench Advisor ("提示我可以出咩選")
- Automatically detects Queue `450` (ARAM), Queue `2400` / `KIWI` (海克斯大亂鬥 / ARAM: Mayhem), and custom Howling Abyss (Map 12).
- **My Champion Hero Card**:
  - Large champion portrait, `zh-TW` name & title, mode badge (`海克斯大亂鬥 2400` vs `隨機單中 450`), real Tier (`S+` / `S` / `A` / `B` / `C`) & Winrate %, Pick Rate.
  - **Official ARAM Hidden Balance Pills**: clearly highlight buffs in verified-green (`+10% 造成傷害`, `-10% 承受傷害`, `+20 技能加速`) and nerfs in alert-red (`-15% 造成傷害`, `+10% 承受傷害`, `-20% 治療`) so the user spots trap champions immediately!
  - **Quick Actions**: 1-click Re-Sync Shop Item Set, 1-click Apply Runes, 1-click Apply Spells, open Mayhem Augment Guide.
- **Team Comp Balance & Smart Bench Advisor**:
  - Analyzes all 5 teammates' roles & damage profiles (`AP`, `AD`, `前排坦克`, `開戰`, `消耗 Poke`, `軟輔/回復`).
  - Displays a clean **Team Comp Diagnosis Strip** (e.g., `⚠️ 隊伍缺少前排坦克 · 全隊物理傷害過高 (4 AD)`).
  - Ranks **every Bench Champion + your current champion** by a composite **Pick Recommendation Score**:
    - Base real mode Winrate & Tier (Mayhem WR for 2400; ARAM WR for 450)
    - ARAM Balance buff/nerf adjustment
    - **Team Comp Gap Bonus** (e.g., +bonus to AP/Tank/Engage champions when team lacks them, with explicit reason badge like `補前排`, `補法傷`, `版本T1`)
  - **1-Click Bench Swap** button (`POST /lol-champ-select/v1/session/bench/swap/{championId}`), clearly labeled and safe.
- **Auto-Apply Runes & Summoner Spells** (configurable toggles; Auto-Accept defaults to **OFF** for Riot compliance!):
  - **Runes**: Reuses/updates `[RiftZero]` page in place via `PUT /lol-perks/v1/pages/{id}` + `PUT /lol-perks/v1/currentpage`. If no `[RiftZero]` page exists and slots are full, warns cleanly without deleting any user page!
  - **Summoner Spells**: Orders Flash (`4`) strictly on user's preferred key (`D` or `F`), replaces invalid ARAM spells (Smite `11` / Teleport `12`) with Snowball (`32`), uses mode-accurate high-WR pair (e.g. Flash + Ghost/Snowball/Barrier/Exhaust/Heal).

### Feature 2: Automatic In-Game Shop Switching & Champion Build Sync ("遊戲內既商店自動切去我隻英雄要跟住出咩裝")
THIS IS A TOP PRIORITY REQUIREMENT. Implement a rock-solid **3-Layer Shop Sync Engine**:

1. **Layer 1 — Safe, Serialized LCU Item Set Push (`PUT /lol-item-sets/v1/item-sets/{summonerId}/sets`)**:
   - **Serialized Async Queue**: Rapid bench swaps in ARAM Champ Select are debounced (250ms) and executed strictly one at a time so concurrent `GET -> PUT` calls never race or duplicate sets.
   - **Zero-Data-Loss Guard**: Always `GET /lol-item-sets/v1/item-sets/{summonerId}/sets` first. If `GET` fails or `itemSets` is missing/non-array, **abort immediately and return error** — NEVER overwrite with an empty array!
   - **Clean Managed Replacement**: Remove ONLY sets where `uid` starts with `"riftzero-"` OR `title` starts with `"[RiftZero]"`. Keep 100% of user custom sets intact.
   - **Insert at Index 0** (`unshift`) with Riot-verified schema:
     - `uid`: `"riftzero-aram-current"`
     - `title`: `"[RiftZero] {champNameZh} · {modeLabel} {patch}"` (e.g. `[RiftZero] 吉茵珂絲 · 海克斯大亂鬥 16.24`)
     - `associatedChampions`: `[championId]`
     - `associatedMaps`: `[12, 11]` (works on ARAM, ARAM: Mayhem, Custom Howling Abyss, AND Practice Tool!)
     - `map`: `"any"`, `mode`: `"any"`, `sortrank`: `0`, `sortRank`: `0`, `startedFrom`: `"blank"`, `type`: `"custom"`, `preferredItemSlots`: `[]`
   - **Rich Phased Shop Blocks** (crystal clear to buy top-to-bottom in-game):
     - Block 1: `① 起手裝備 (1400G) · 技能主點 {Q > W > E}` (OP.GG ARAM starter items + Refillable/Guardian items fallback)
     - Block 2: `② 推薦鞋子 ({topBootsWinRate}%)` (Mayhem boots from `items` where `isBoots == true`, or OP.GG ARAM boots)
     - Block 3: `③ 核心出裝順序 Core Build (勝率 {wr}% · {games}場)` (Top 3–4 core items in purchase order!)
     - Block 4: `④ 後期成型與延伸裝備` (Top Mayhem `situationalItems` / `fullItems` / `itemExtensions`, deduplicated)
     - Block 5: `⑤ 局勢針對裝（重傷 / 穿透 / 保命）` (Smart role-tailored anti-heal, armor/MR pen, Zhonya/GA/Maw/Banshee/QSS!)
   - **HTTP 413 Fallback & Read-Back Verification**: If full `PUT` returns `413` (huge user item-set library), fall back to `POST` with the primary single set (`uid: "riftzero-aram-fallback-{champId}"`) and verify via `GET`!
   - **Automatic Triggers**:
     - Immediately on Champ Select entry
     - Immediately on **every Bench Swap / Reroll / Champion Trade**
     - Manual 1-click **"立即同步至遊戲商店"** button with live verified badge (`✓ 商店已就緒 · 吉茵珂絲 · 16.24` + timestamp + last method `PUT/POST`).

2. **Layer 2 — Auto-Switch In-Game Shop Default Tab to "Item Sets" (`ItemShop.CurrentTab = 2`)**:
   - In League of Legends, pushing an Item Set alone still opens the in-game shop on Riot's `"Recommended"` tab (`0`) unless `ItemShop.CurrentTab` is set to `2` (`Item Sets / 自訂裝備配置`).
   - Add a dedicated setting **`auto_switch_shop_tab: bool` (default: `true`)**:
     - Whenever RiftZero pushes a champion Item Set (or on 1-click "切換商店預設分頁"), query `GET /lol-game-settings/v1/game-settings`.
     - If `ItemShop.CurrentTab` exists and is not `2`, send `PATCH /lol-game-settings/v1/game-settings` with `{ "ItemShop": { "CurrentTab": 2 } }` followed by `POST /lol-game-settings/v1/save`.
     - Wrap defensively: if the client doesn't expose `ItemShop.CurrentTab` or returns non-2xx, log cleanly and **never** fail the Item Set sync!
     - Show an explicit status indicator in the Shop Sync Card:
       - `商店分頁：已自動設為「自訂裝備 (Tab 2)」` (green badge) or clear fallback hint if game settings couldn't be patched.

3. **Layer 3 — Real-Time In-Game Floating Shop & Augment-Pivot Companion (`overlay-shop`, `127.0.0.1:2999`)**:
   - Because Riot's game engine loads LCU Item Sets once at match load, mid-game Hextech Augments (`ADAPt`, `escAPADe`, `Jeweled Gauntlet`, `Heartsteel Quest`, `Crit Overflow`, `Apex Inventor`, `Dual Wield`) can dramatically change what you should buy next!
   - During live matches, poll Live Client Data `https://127.0.0.1:2999/liveclientdata/allgamedata` (every 1.5s, ONLY validating live when `activePlayer.riotId` or `summonerName` is non-empty so replays/spectate never falsely trigger!).
   - The **Live Build Adapter** dynamically re-ranks your `第1件 → 第2件 → 第3件 → 第4件+` based on:
     - Picked Hextech Augments (using real `kiwi.bin` DataValues — fixing v1's DoubleTap crit bug, Zealot AP crit scaling, Yasuo/Yone 2× crit, Tryndamere Fury crit, AS 2.5 cap, and late-item core-fill bug!)
     - Already-owned items (crossed off / green check!)
     - Live `currentGold` (highlights the next affordable item with gold badge & gold deficit e.g. `還差 350G` or `✓ 金幣足夠可買`!)
     - Enemy team composition & built items (shows `敵方 AP 68% / AD 32%` bar, `⚠️ 敵方高回復 → 建議重傷`, and enemy survivability icons like Zhonya/GA/Banshee — phrased strictly as neutral tactical information, compliant with Riot policy!).
   - Also triggers a background LCU Item Set update if the adapted build changed (so reconnects / next games reflect it too).

### Feature 3: Hextech Augment Advisor & Card-Aligned Overlay ("選咩海克斯")
- **Real Data + Synergy + Stat-Cap Hybrid Scorer** (fixes ALL P0/P1/P2 bugs from `mayhem_audit.md`):
  1. **Primary Signal (Real ARAM: Mayhem Data)**: Champion-specific real Mayhem winrate (empirical-Bayes shrunk toward champion baseline: `(wr - champ_baseline) * weight * n / (n + 250)`), real tier (`1..5`), and real rank (`rank / total`) from `data.dtodo.cn`.
  2. **Combo Trio Bonus**: Checks real `augmentTrios` for this champion! If an offered card completes or advances a proven high-WR 3-augment trio with your already-picked augments (e.g. `62.6% WR · 174場`), award a clear **`EXODIA / 實戰神組合`** badge naming the exact trio & winrate! (Never award `EXODIA` on raw score alone without an actual synergy pair/trio!)
  3. **Mechanics Synergy & Conflict Engine**: Uses official `kiwi.bin` `mAugmentTags`, `mBuildTags`, and `DataValues`:
     - Fixes `4c` bug (only skips axis fallback when a family actually matched).
     - Exact Crit Budget (`ItsCritical 0.50`, `JeweledGauntlet 0.25 + 0.00045*AP`, `Zealot 0.25 + 0.0005*AP`, NO phantom crit on `DoubleTap`, Yasuo/Yone 2× crit).
     - Attack Speed 2.5 Cap modeling (penalize pure-AS when `live_as >= 2.4` and uncapped not picked; reward cap-removal augments).
     - Late-slot Heartsteel/stacking quest conflict warnings (`避雷`), sorted by `(conflict.is_some(), -score)` so a `避雷` card can **NEVER** rank #1!
  4. **Calibrated Reroll Advisor**:
     - Computes score distribution across the full 234+ augment pool in the same `(champion, picked, slot)` context.
     - Recommends Reroll (`🎲 建議重骰`) ONLY when `best_score < pool_p65` AND `best` has no synergy/trio match AND `>= 3` cards were recognized!
     - Suppresses reroll verdict when `< 3` cards were recognized; shows `平手` when top two scores are within `1.5` pts!
     - Clamps displayed score cleanly to `0–100`.
- **Windows Native WinRT OCR Engine (`src-tauri/src/platform/ocr_win.rs`)**:
  - Uses `Windows.Media.Ocr` cached in a `OnceLock` (zero external 100 MB ONNX binaries!).
  - Captures strictly the League of Legends game window's monitor (`FindWindowW("RiotWindowClass")` -> `MonitorFromWindow` -> physical monitor rect), calls `GdiFlush()`, `SetBrushOrgEx`, and `BitmapAlphaMode::Ignore`, and detects all-black buffers (reporting `"偵測到獨佔全螢幕，請切換為「無邊框視窗」"`).
  - Supports **3-card AND 4-card** ARAM: Mayhem offers via word-level `OcrWord.BoundingRect` x-clustering (aspect-ratio independent: works on 16:9, 21:9, 32:9, 1080p, 1440p, 4K!).
  - Tightened capture band avoiding chat/kill-feed (`y: 20%..68%`, `x: W/2 ± 0.56*H`, dynamically clear of overlays; plus `WDA_EXCLUDEFROMCAPTURE` guarantees RiftZero overlays are invisible to capture!).
  - **Multi-language**: Auto-detects `zh-Hant` / `zh-Hans` / `en-US` OCR engines; if `zh-Hant` is missing on Windows, surfaces a clear one-click copy PowerShell fix (`Add-WindowsCapability -Online -Name "Language.OCR~~~zh-TW~0.0.1.0"`).
  - **Accurate Fuzzy Matcher**:
    - Tallest-glyph line per column gets title priority.
    - Exact full-line match required for 2-char names (fixes `恐懼`, `虹吸`, `救贖` description false positives!).
    - Superstring preference (fixes `巨人殺手 -> 巨人`, `靈魂虹吸 -> 虹吸`, `升級死亡之舞 -> 死亡之舞`, `能力值堆起來 -> 能力值`).
    - Damerau-Levenshtein edit distance `<= 1` for 3–4 char names + CJK variant normalization map (`悪/恶 -> 惡`, etc.).
    - **Must include comprehensive Rust unit tests** covering all 21 short names, all 5 superstring pairs, 3-card & 4-card clustering, and 16:9 / 21:9 / 32:9 coordinates!
  - **Dual Trigger Mode**:
    - Instant Hotkey `F8` (configurable, captures IMMEDIATELY in `spawn_blocking` before any network call; coalesces duplicate presses!).
    - Optional Smart Auto-Watch (polls lightweight title-band check every ~1.2s ONLY while in active ARAM: Mayhem match when `picked.len() < 4` and player reaches level 1/7/11/15 or recently died, auto-showing the card-aligned overlay and auto-hiding once cards disappear!).
- **Card-Aligned Transparent Overlay (`overlay-augment`)**:
  - Always displays cards in **exact physical screen order (左 → 中 → 右, or 1 → 2 → 3 → 4)** — NEVER shuffled by rank!
  - Each column aligns directly above its corresponding in-game card with:
    - Tier badge (`EXODIA` / `S+` / `S` / `A` / `B` / `C` / `避雷`) + 0–100 score
    - Real Mayhem winrate (`57.8% · 3,420場`) + Rank (`#4 / 113`)
    - Crown highlight on `#1 推薦首選` (or `平手` / `🎲 建議重骰`)
    - Synergy/Trio pills + Conflict/Cap warning pills
    - Quick confirm hint (`Alt+1` / `Alt+2` / `Alt+3` / `Alt+4` — dynamically registered ONLY while an offer is active, unregistered immediately after pick/dismiss!).
  - Click-through by default (`WS_EX_TRANSPARENT`); `Alt+I` toggles interactive mode; `Esc` hides overlay; state automatically clears on new Champ Select / champion change!

### Feature 4: Full ARAM & Mayhem Browser + Interactive Demo Mode + Clean Settings
1. **Live Match / Champ Select Workbench Tab (`對戰中 / 選角`)**:
   - Auto-switches between Idle Quick-Launch, ARAM Champ Select + Bench Advisor, and Live Match Tactical View (with your build progress, picked augments, enemy damage composition & survivability items, and Shop Sync status).
2. **Hextech Augment Lab Tab (`海克斯選卡助手`)**:
   - Pick/search any champion, click/record your 1–4 picked augments with icons, compare 3 or 4 candidate cards side-by-side in physical order, browse real `augmentTrios` combos, and see real-time **Adapted Build Order (`第1件 → 第4件+`)** + 1-click **"同步動態出裝到商店"**.
3. **Champion & Augment Tier List Tab (`英雄 / 海克斯榜`)**:
   - Toggle between **海克斯大亂鬥 (2400)** and **普通單中 (450)**, filter by role/tier/search (`zh-TW` / English alias), view portraits, winrates, ARAM balance buffs/nerfs, and click any champion to inspect full build, top augments, trios, and 1-click push to shop!
4. **Built-in Rich Interactive Demo Mode (`模擬預覽模式`)**:
   - Accessible from the top bar even without LoL running (works on both Windows and macOS!):
     - **Demo 1: ARAM: Mayhem 選角 + 板凳推薦** (simulates Jinx + 4 teammates lacking frontline + 5 bench champs including Tahm Kench S+ & Malphite with ARAM balance tags + live Shop Sync preview!).
     - **Demo 2: 局內 3 選 1 / 4 選 1 海克斯浮窗 + 動態出裝重算** (simulates live Jinx with 1,850G, 1 picked augment, 3-card or 4-card offer including an EXODIA trio match + crit-overflow warning + live floating overlay preview!).
5. **Clean Settings & Diagnostics Tab (`設定與診斷`)**:
   - LCU Connection status (with manual LoL install folder override if auto-discovery fails), Flash key (`D` / `F`), Auto-Sync Shop Item Set (`ON`), **Auto-Switch Shop Tab to Item Sets (`CurrentTab = 2`) (`ON`)**, Auto-Apply Runes (`ON`), Auto-Apply Spells (`ON`), Auto-Accept Match (`OFF` by default!), Auto-Watch Augment Cards (`ON`), Hotkeys (`F8`, `Alt+B`, `Alt+H`, `Alt+I`, `Esc`), OCR Language Diagnostic + 1-click PowerShell copy button, Theme (`深色黑金` / `淺色紙墨`), Close-to-Tray (`ON`), and live Event Log / Diagnostics export.

---

## 5. Visual Aesthetic — Authentic League of Legends Client / Hextech UI (ZERO AI-Slop!)

**USER OVERRIDE (STRICT REQUIREMENT):** Do **NOT** use generic AI/SaaS dark-mode card styling (`rounded-2xl` bubbles, purple/indigo neon gradients, emoji spam, bloated marketing headers, or generic Tailwind dashboard chrome). Follow the **authentic League of Legends Client (Hextech) visual language** — crisp, dense, game-native, restrained, and immediately recognizable to any LoL player:

- **Authentic LoL Hextech Palette (Default Dark Theme)**:
  - Canvas & Surfaces: `#010A13` (deepest LoL client obsidian navy), `#091428` (Hextech panel navy), `#0F1C2E` (elevated surface), `#1E2328` (Riot dark slate control), `#1E282D` (active/hover row)
  - Hextech Brass / Gold Trim: `#C8AA6E` (primary matte gold), `#C89B3C` (active brass button/frame), `#785A28` (1px hairline border), `#463714` (recessed slot border)
  - Parchment Ink: `#F0E6D2` (primary headings & values), `#A09B8C` (secondary labels), `#5B5A56` (muted captions)
  - Hextech Magic Cyan (sparingly for active state / ARAM frost / LCU live indicator / Runes): `#0AC8B9`, deep press `#0397AB` / `#005A82`
  - Semantic LoL Colors: Buff / High WR `#1FC79A`, Nerf / Avoid / Trap `#E84057`, Silver Augment `#9AA4AF`, Gold Augment `#D4A843`, Prismatic Augment thin crisp metallic multi-stop border (`#E8C670` → `#6BE5D9` → `#C68BFF`, 1.5px hairline — NO garish neon bloom!)
- **Optional Light Theme**: LoL Lore Parchment (`#EFE9DC` canvas, `#F7F3E9` surface, `#1C1B18` ink, `#785A28` brass rules) — never sterile white SaaS.
- **LoL Client Geometry & Anti-AI Discipline**:
  - **Sharp architectural corners**: `0px`–`2px` radius (`rounded-none` / `rounded-[2px]`), crisp `1px` brass-gold borders (`#785A28` / `rgba(200, 170, 110, 0.28)`), subtle vertical navy bevels (`linear-gradient(180deg, #0D1B2E 0%, #091428 100%)`), gold active tab underline + subtle chamfered primary CTA button (exact League Client Play/Confirm feel).
  - **ZERO emojis anywhere in the UI** (`👑`, `🎲`, `🔥`, `✨`, `⚠️`, `⚔️`, etc. are strictly banned). Use crisp `12px`–`16px` monochrome/gold Lucide/SVG icons only.
  - **Game-Native Controls & Density**:
    - Top bar modeled on the real LoL Client navigation bar (`對戰`, `海克斯選卡`, `英雄榜`, `設定` with gold active indicator + right-side LCU live status dot, summoner tag, patch badge, compact `模擬預覽` trigger).
    - Square `1px` brass-framed Champion portraits (`40px–56px`) with crisp corner tier badge (`S+`/`S`/`A`/`B`/`C`), square recessed Item slots (`36px–44px`, `#010A13` bg, `#463714` border, `>` arrows between core items, crisp monospace gold cost below), and LoL-authentic Augment frames (Silver / Gold / Prismatic thin metallic border + circular/hex icon slot).
    - Compact, dense, scannable layout — NO marketing hero banners, NO walls of filler prose, NO colorful pill soup.
  - **Typography**:
    - Headings: `"Beaufort for LOL", "Cinzel", "Noto Serif TC", "PingFang HK", "Microsoft JhengHei", serif` (clean authoritative LoL title feel, crisp CJK rendering)
    - UI Body: `"PingFang HK", "PingFang TC", "Microsoft JhengHei", "Segoe UI", sans-serif`
    - Numbers / WR% / Gold / Patch: `"JetBrains Mono", "Consolas", ui-monospace, monospace` with `font-variant-numeric: tabular-nums`.
  - **Motion**: Crisp `140ms` hardware-accelerated transitions, zero bouncy animations, zero flicker.

---

## 6. Windows Build, Cross-Compilation & Verification Requirements

The macOS M5 host is equipped with:
- Rust (`rustc` / `cargo` via `/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin`), target `x86_64-pc-windows-msvc`, and `cargo-xwin`
- LLVM (`clang-cl`, `lld-link`, `llvm-rc` at `/opt/homebrew/opt/llvm/bin`)
- NSIS (`makensis` at `/opt/homebrew/bin/makensis`)
- Node.js + `pnpm`

**Required Deliverables & Verification (ALL must pass!)**:
1. **Frontend Verification**:
   - `pnpm install`
   - `pnpm typecheck` (`tsc --noEmit`)
   - `pnpm test` (Vitest unit tests covering UI formatters, build ordering, tier badges, bench ranking, overlay column alignment)
   - `pnpm build` (clean Vite production build)
2. **Backend Rust Verification (macOS native + Windows cross-check)**:
   - `cargo test` (comprehensive Rust unit tests: OCR 2-char/superstring/Damerau/3-card & 4-card clustering/aspect ratios, LCU item set merge/413/data-loss guard, `ItemShop.CurrentTab` patcher, Mayhem scorer/trio/reroll percentile/conflict-never-#1/crit budget/AS cap, ARAM balance Lua parser, spell ordering)
   - `cargo clippy --all-targets` (clean, no errors)
3. **Real Windows x64 Production Build (`x86_64-pc-windows-msvc`)**:
   - Build Windows release binary & NSIS installer using Tauri v2 + `cargo-xwin`:
     `PATH="/opt/homebrew/opt/llvm/bin:/opt/homebrew/opt/rustup/bin:/opt/homebrew/bin:$HOME/.cargo/bin:$PATH" pnpm tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc`
   - Produce BOTH:
     1. **Windows NSIS Installer**: `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/RiftZero_*_x64-setup.exe`
     2. **Windows Portable Package**: `dist-windows/RiftZero-v2-Windows-x64.zip` containing `riftzero.exe` + `README_WINDOWS.txt` (with clear Traditional Chinese usage & `Language.OCR~~~zh-TW~0.0.1.0` one-liner).
   - Verify the produced `riftzero.exe` is a valid PE32+ x86-64 Windows executable (`file riftzero.exe`) and check `nsis` setup exe exists and is non-empty!
   - Also build the native macOS bundle or dev check so we can launch & visually verify the UI on M5 if needed.
4. **Clean Code & SSD-Safe Logging**:
   - Redirect long build output to `/tmp/agy-logs/` where appropriate, keep repo clean (no committed `node_modules` or `target`).
   - Write a concise `README.md` (Traditional Chinese) documenting installation on Windows, hotkeys, shop auto-switch behavior, OCR language pack check, and Riot compliance.
