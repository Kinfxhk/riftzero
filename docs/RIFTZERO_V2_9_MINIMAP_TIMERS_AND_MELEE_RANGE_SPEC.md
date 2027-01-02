# RiftZero v2.9.0 Specification — ARAM Minimap Timers (Inhibitors + Health Relics) & `Draw Your Sword` / Range Breakpoint Engine

## Goal

Build on the v2.8.0 checkpoint (`230c1b6`) to add two high-impact ARAM / Mayhem capabilities and ship as **RiftZero v2.9.0**:
1. **Minimap ARAM Timers Overlay (`overlay-minimap`)**: Live Inhibitor respawn countdowns (exact from Riot Live Client API `:2999`) + 4 Health Relic spawn/respawn countdowns (exact Wiki initial spawns + pure GDI screen-pixel pickup detection + manual fallback), auto-aligned to the player's `PersistedSettings.json` `MinimapScale` & `FlipMiniMap` across 720p–4K and 21:9.
2. **Data-Verified `拔劍吧` (`Draw Your Sword` #1134) Melee-Conversion Build Pivot & Attack-Range (`1170 / 1071 / 1115`) Breakpoint Intelligence**: Turns our 173-champion live ARAMGG `16.24` study + Wiki melee/ranged item math into automatic shop pivots, Runaan's lockout, cross-augment EXODIA detection (`1134 + 1115/1071/1170`), and melee breakpoint vs trap annotations.

---

## Part A: ARAM Minimap Timers Overlay (`overlay-minimap`)

### A.1 Verified Map 12 Timings & Normalized Coordinates

All 3 Map 12 skins (`Howling Abyss`, `Butcher's Bridge`, `Koeshin's Crossing / Bloom`) share identical normalized minimap geometry `(u, v) ∈ [0, 1]²`:

| Objective | Key | Event / Detection Source | Initial Spawn | Respawn | Minimap `(u, v)` |
| --- | --- | --- | ---: | ---: | --- |
| **藍方兵營 (Order)** | `inhib_blue` | Live Client API `InhibKilled` (`Barracks_T1_C1`), `InhibRespawningSoon`, `InhibRespawned` | N/A | **`300s` (5:00)** | `(0.245, 0.755)` |
| **紅方兵營 (Chaos)** | `inhib_red` | Live Client API `InhibKilled` (`Barracks_T2_C1`), `InhibRespawningSoon`, `InhibRespawned` | N/A | **`300s` (5:00)** | `(0.760, 0.255)` |
| **藍方內塔補血包** | `relic_blue_inner` | Auto `gameTime` initial + GDI pixel pickup + manual fallback | **`2:30` (`150s`)** | **`92.5s`** (`2.5s` beam + `90s`) | `(0.382, 0.695)` |
| **藍方外塔補血包** | `relic_blue_outer` | Auto `gameTime` initial + GDI pixel pickup + manual fallback | **`1:45` (`105s`)** | **`92.5s`** | `(0.485, 0.610)` |
| **紅方外塔補血包** | `relic_red_outer` | Auto `gameTime` initial + GDI pixel pickup + manual fallback | **`1:45` (`105s`)** | **`92.5s`** | `(0.560, 0.545)` |
| **紅方內塔補血包** | `relic_red_inner` | Auto `gameTime` initial + GDI pixel pickup + manual fallback | **`2:30` (`150s`)** | **`92.5s`** | `(0.695, 0.382)` |

### A.2 Exact Minimap Bounding Box & `PersistedSettings.json` Calibration

1. **Read LoL HUD config (read-only) from `<install_dir>/Config/PersistedSettings.json` (fallback `game.cfg`)**:
   - Parse `Game.cfg -> HUD -> MinimapScale` (float, default `1.0`, valid range `0.0..=3.5`) and `FlipMiniMap` (`"1"` / `true` → bottom-left, else bottom-right).
   - Store in `Shared` / config helper (`lcu::read_minimap_prefs(install_dir)`).
2. **Minimap Physical Rect Formula (`desktop::compute_minimap_layout(v: Viewport, dpi: f64, minimap_scale: f64, flip_left: bool) -> HudLayout`)**:
   - Calibrated directly against real in-game `16:9` Howling Abyss / Butcher's Bridge frames (`2000×1125` measured inner minimap square = `264×264` = `0.2347 * vh`, margin `13px` = `0.0115 * vh`):
   - Riot's `MinimapScale` (`0.0` → `~0.190 * vh`, `1.0` → `~0.242 * vh`, scaling smoothly for `>1.0` like `2.0`/`3.0` on 1440p/4K, clamped safely to `[0.16 * vh, 0.48 * vh]`):
     - Specifically: `base_ratio = 0.190 + 0.052 * minimap_scale.clamp(0.0, 3.5)` (at `scale=1.0`, `0.242 * vh`; at `scale=0.85`, `0.234 * vh`; at `scale=2.0`, `0.294 * vh`; at `scale=3.0`, `0.346 * vh`), clamped to `(vh * 0.48).min(vw * 0.38)`.
     - Margin from bottom & right (or left if `flip_left`): `margin = (vh * 0.0115).round()`.
     - Add user fine-tune offset settings (`minimap_scale_override: f64` where `0.0` = auto from LoL config, `minimap_flip: String` `"auto" | "right" | "left"`, and `minimap_timers: bool` default `true`).
   - **Zero-overlap with `overlay-shop`**: `overlay-minimap` is always click-through (`set_ignore_cursor_events(true)`), `transparent: true`, `alwaysOnTop: true`, `skipTaskbar: true`, `focus: false`, `shadow: false`, `decorations: false`, registered in `src-tauri/tauri.conf.json` (url `index.html#overlay-minimap`) alongside `overlay-augment` & `overlay-shop`!

### A.3 Backend Timer Engine (`src-tauri/src/timers.rs` + `engine.rs` + `platform/ocr_win.rs`)

1. **Pure State Machine (`src-tauri/src/timers.rs`)**:
   - Tracks `match_generation` (resets cleanly on new match / when `gameTime` drops back near 0).
   - **Inhibitors** (100% deterministic from `allgamedata["events"]["Events"]`):
     - Scans `EventName == "InhibKilled"` → extracts `InhibKilled` (`contains("T1")` → Blue, `contains("T2")` → Red) → sets `respawn_at = event_time + 300.0`.
     - Scans `EventName == "InhibRespawningSoon"` → if matching inhib is down and remaining > 16s or missing, syncs `respawn_at = event_time + 15.0`.
     - Scans `EventName == "InhibRespawned"` → clears timer if `event_time >= killed_time`.
     - Never depends on polling order — recomputed idempotently from the event list on every tick!
   - **Health Relics** (`relic_blue_inner`, `relic_blue_outer`, `relic_red_outer`, `relic_red_inner`):
     - Before initial spawn (`game_time < 105.0` for outer, `game_time < 150.0` for inner): exact automatic countdown (`initial_spawn - game_time`, state = `"initial"`).
     - After initial spawn:
       - Default state = `"ready"` (shown subtly as ready dot or hidden on minimap to keep minimap clutter-free, while showing `"就緒"` on desktop!).
       - **Auto Visual Pickup Detection (Windows GDI, ZERO memory reading)**:
         - In `platform/ocr_win.rs`, add lightweight `sample_minimap_relics(rect, coords: &[(f64, f64); 4]) -> Option<[RelicSample; 4]>` capturing ONLY the minimap square (`256×256` via `StretchBlt`), sampling a `14×14` patch around each `(u, v)`:
           - `Ready` if bright green/yellow-green cross pixels (`g > 115 && g > b + 20 && r < 210`) exceed threshold.
           - `Cooldown` if neutral grey hourglass pixels or absence of green cross (AND NOT occluded by a bright saturated red/blue champion portrait ring!).
         - State machine debounce: requires `seen_ready` AND `2` consecutive non-occluded absent ticks to start `respawn_at = game_time + 92.5` (`state = "respawning"`). If `Ready` returns with `remaining < 22.0`, snaps back to `"ready"`.
       - **Manual Trigger Command (`trigger_relic`)**: Tauri command `trigger_relic(slot: String)` lets the user click any relic button in the Desktop Live panel (or press optional hotkey) to start/reset its `92.5s` countdown immediately (or clear it if already counting).
   - Emits `timers` inside the live `frame` payload (`frame.timers: { inhibs: [...], relics: [...], minimapScale, flipLeft }`) so BOTH the Desktop Live view AND `overlay-minimap` stay 100% synchronized!

### A.4 Minimap Overlay UI (`MinimapHUD` in `src/visuals.tsx`) & Settings (`src/pages.tsx`)

- **`MinimapHUD` (`#overlay-minimap`)**:
  - Transparent square container positioned EXACTLY over the minimap inner area.
  - **Only renders active countdown badges** (never obscures the minimap when relics/inhibs are ready!):
    - **Inhibitor Badge** at `(u*100%, v*100%)`: compact crisp pill (`M:SS`, e.g. `4:12`), blue border for Blue inhib, crimson border for Red inhib; turns gold pulsing `< 30s` and crimson `< 15s`!
    - **Health Relic Badge** at `(u*100%, v*100%)`: compact emerald/teal pill (`1:28` / `0:45`), turns bright cyan `< 15s` (`即將刷新`)!
    - Strict readability: dark translucent obsidian backing (`rgba(7, 13, 20, 0.88)`), 1px brass/colored border, crisp monospace bold text (`tabular-nums`), zero overlap, scales smoothly with minimap size across 720p–4K!
- **Desktop Live Panel (`src/work.tsx`)**:
  - Compact **「地圖物件計時（兵營 ＆ 補血包）」** bar showing both Inhibitors (`存活 / M:SS`) and all 4 Health Relics (`就緒 / M:SS`, clickable to manually trigger/reset a `90s` countdown if a teamfight obscured the minimap icon!).
- **Settings (`src/pages.tsx`)**:
  - Add **小地圖計時浮窗（兵營＋補血包）** toggle (`minimap_timers`, default `true`), **小地圖位置** (`自動偵測 / 右下 / 左下`), and **小地圖縮放微調** (`自動讀取遊戲設定` or manual `0.6–3.0` slider).

---

## Part B: `拔劍吧` (`Draw Your Sword` #1134) & Attack Range (`1170 / 1071 / 1115`) Intelligence

### B.1 Verified Empirical & Mechanical Rules (Patch 16.24, 500k+ Mayhem Games + Live Wiki)

1. **`拔劍吧` (`drawyoursword`, ID `1134`, Prismatic)**:
   - Mechanics (verified Wiki `Module:MayhemAugmentData/data`): Becomes **Melee**, sets base attack range to **`200 (+ 100% bonus attack range from augments)`**, grants `+24% AD / +20% AS / +24% HP / +20% MS / +20% Lifesteal`, scaled **+0% to +100%** linearly from base range `500 → 650` (Caitlyn `650` receives full **2× = +48% AD/HP, +40% AS/LS/MS**!).
   - **Verified Melee Item Pivots in `src-tauri/src/advisor/planner.rs`**:
     - When `has("drawyoursword")` is active:
       - **STRICTLY EXCLUDE `3085` (颶風箭 Runaan's Hurricane)** — Wiki-verified ranged-only item! Replace with melee-empowered damage/bruiser option.
       - **Schedule Melee-Empowered Core/Sustain Items** (priority 2, respecting opener & quest priorities):
         - Bruiser / Drain-Tank / Shotgun / Close-Range (`360` 煞蜜拉, `104` 葛雷夫, `6` 烏爾加特, `42` 庫奇, `81` 伊澤瑞爾): prioritize **`6333` 死亡之舞（近戰 30% 緩傷 vs 遠程 10%）**, **`6610` 突破天際（近戰 90% 基礎物攻回血）** or **`6692` 星蝕（近戰 8% 最大生命）**, and **`3053` 史特拉克手套** / **`3748` 泰坦九頭蛇** (Urgot/Ezreal/Graves scaling off `+24–48%` bonus HP!).
         - On-Hit (`110` 法洛士, `29` 圖奇, `145` 凱莎, `67` 汎): prioritize **`3153` 殞落王者之劍（近戰 9% 當前生命 vs 遠程 6%）**, **`6333` 死亡之舞**, **`6672` 海妖殺手（近戰 100% vs 遠程 80%）**.
         - Crit / High-AD (`51` 凱特琳, `523` 亞菲利歐, `119` 達瑞文, `18` 崔絲塔娜, `236` 路西恩): prioritize **`6333` 死亡之舞**, **`6673` 不朽盾弓（近戰 400–700 護盾）** / **`3072` 飲血戰斧**, **`3031` 無盡之刃**.
       - Emit clear build note: `"拔劍吧（近戰化）· 啟用近戰 30% 死舞／9% 殞落，移除颶風箭"`.
   - **Cross-Augment EXODIA Synergy (`advisor.rs`)**:
     - If player ALREADY has `1134` (`drawyoursword`) and is offered `1115` (`scopiestweapons`, +250 melee range → **450 range**!), `1071` (`scopierweapons`, +150 → **350**), or `1170` (`scopedweapons`, +75 → **275**), OR vice versa: add strong synergy bonus (`+14 / +10 / +6`) and explicit card note **`"拔劍＋射程聯動 · 保留滿額近戰加成且恢復射程"`**!
   - **Champion-Specific Card Evaluation & Notes (`advisor.rs`)**:
     - **S+ Elite (`360, 51, 523, 81, 42, 104, 110, 6, 119, 29`)**: Add clear tactical note explaining WHY (e.g. Caitlyn `"650 滿檔雙倍屬性＋夾子爆頭維持 1300 射程"`, Ezreal `"Q 維持 1200 射程並吃近戰特效"`, Urgot `"W 維持固定 350 射程＋解鎖近戰死舞／血手"`, Twitch `"R 仍額外 +300 射程"`, Samira/Graves `"貼臉爆發吃滿近戰死舞 30%＋免費吸血"`).
     - **Verified Traps (`4` 逆命, `96` 寇格魔, `429` 克黎思妲, `145` 凱莎)**: Add clear caution note (`"遠程風箏／黃牌失靈 · 拔劍風險極高"`).

2. **Attack Range Augments (`1170` 射程強化改造, `1071` 超狙武器, `1115` 頂狙武器) — Melee Breakpoint vs Trap**:
   - In `advisor.rs` (when scoring `scopedweapons` / `scopierweapons` / `scopiestweapons` on melee champions `range <= 300`):
     - **5 Empirically Verified Melee Breakpoint Champions (`23` 泰達米爾, `48` 特朗德, `904` 薩亨, `75` 納瑟斯, `164` 卡蜜兒)**:
       - Add crisp mechanical note:
         - `23`: `"質變射程 · 大招 5 秒無法被風箏，暴擊無限刷 E"`
         - `48`: `"質變射程 · Q 強化普攻隨射程延伸，站樁啃咬"`
         - `75`: `"質變射程 · Q 汲魂痛擊隨射程延伸（最高 425–650）"`
         - `164`: `"質變射程 · Q2 真傷隨射程延伸，遠距安全換血"`
         - `904`: `"質變射程 · 近戰普攻型輸出核心，拉滿輸出空間"`
     - **Verified Fixed-Spell-Range Melee Traps (`157` 犽宿, `777` 犽凝, `82` 魔鬥凱薩, `875` 賽特, `895` 淣菈, `234` 維爾戈, `122` 達瑞斯, `56` 夜曲)**:
       - Add honest caution note (and mild de-bias when stats are missing/offline): `"技能距離不隨普攻延伸 · 實戰偏向娛樂"`!

---

## Part C: Version Bump & Mandatory Verification Gates

1. Bump version to **`2.9.0`** (`package.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`, `README.md`, `README_WINDOWS.txt`).
2. Add comprehensive unit & component tests:
   - **Rust (`src-tauri`)**:
     - `timers::tests`: `InhibKilled` (`Barracks_T1_C1` / `Barracks_T2_C1`) exact 300s countdown, `InhibRespawningSoon` 15s sync, `InhibRespawned` clear, Health Relic initial spawns (`105s` outer / `150s` inner), debounced visual pickup transition (`ready -> absent x2 -> 92.5s`), occlusion immunity, manual trigger/reset, and match reset.
     - `desktop::tests`: `compute_minimap_layout` across `720p / 1080p / 1440p / 4K / 3440×1440` × `MinimapScale` (`0.5 / 1.0 / 2.0 / 3.0`) × `flip_left`, verifying zero overlap with `compute_shop_layout(..., "bottom_hud", ...)`.
     - `advisor::tests`: `Draw Your Sword (1134)` removes `3085` Runaan's, promotes `6333` Death's Dance / melee items, triggers `1134 + 1115` cross-augment synergy, surfaces Caitlyn/Samira/Urgot/Ezreal notes & TF/Kog'Maw trap warnings, and surfaces Tryndamere/Trundle/Nasus/Camille/Zaahen breakpoint notes vs Nocturne/Yasuo/Yone fixed-spell caution notes.
     - `audit::roster_audit` (42,212 sims) continues to pass 100%!
   - **Frontend (`src`)**: `MinimapHUD` rendering (only active timers visible, inhib `<15s` warning state, relic `<15s` imminent state) + Desktop Live timers strip & manual trigger button + Settings minimap toggles.
3. Pass ALL verification gates:
   - `pnpm verify:drift`
   - `pnpm verify:offmeta`
   - `pnpm verify:combos`
   - `pnpm typecheck`
   - `pnpm test`
   - `pnpm build`
   - `(cd src-tauri && cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings)`
4. Cross-compile Windows x64 NSIS installer + Portable ZIP (`dist-windows/RiftZero_2.9.0_x64-setup.exe`, `dist-windows/RiftZero-v2.9.0-Windows-x64.zip`, `dist-windows/riftzero.exe`, `dist-windows/SHA256SUMS.txt`) using `cargo-xwin`, verify PE32+ x64, ZIP integrity, NSIS payload extraction, SHA-256 sums, 0 emojis in `src/`, 0 oversized corner radii, 0 local paths/secrets.
5. Do NOT commit, push, or publish to GitHub yet — leave clean local changes in the shared workspace.
