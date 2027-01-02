# RiftZero v2.8.0 Specification — Permanent Bindings, Once-Per-Game Decisions & Partner Combo Advisor

## Goal

Give players clear, mathematically & Wiki-verified guidance for **permanent / irreversible / once-per-game champion mechanics** (and high-switching-cost core partner bindings) in **ARAM (450)** and **ARAM: Mayhem (2400)** — including **which teammate to bind/upgrade**, **the exact partner combo sequence & timing**, **anti-synergy traps to avoid**, and **timely in-game Shop HUD reminders** that automatically disappear once the decision window ends.

---

## 1. Covered Champions (Exhaustive 173-Champion Patch 16.24 Audit)

| Champion | ID | Mechanic | Irreversibility Class | Window / Trigger |
| --- | ---: | --- | --- | --- |
| **克黎思妲 Kalista** | `429` | 漆黑長矛（`3599`）→ 誓約者（`Oathsworn`）＆ `R 命運呼喚` | `permanent_lock`（**3:00 後永久不可更換**） | 選角、載入、開局 `0:00–3:00`（若背包仍有 `3599` 標示急迫提醒） |
| **賽勒斯 Sylas** | `517` | 敵方有克黎思妲（`429`）時商店免費購置漆黑長矛（`3600`） | `permanent_lock`（**3:00 後永久不可更換**） | 僅於敵方陣容含 `429` 時啟用（載入與局內 `0:00–3:00`） |
| **鄂爾 Ornn** | `516` | 活體鍛造 · 傑作裝備升級（`Lv 14/15/16/17`，每人限一次） | `permanent_once_per_ally`（**永久不可撤回**） | 選角、載入、局內（`Lv 14–17` 於浮窗提醒優先順序與已出傳說裝狀態） |
| **慨影 Kayn** | `141` | 冥血鐮刀永久變身（藍凱暗影刺客 vs 紅凱冥血族裔） | `permanent_form`（**全場一次性永久變身**） | 選角說明條件；載入與局內依敵方 5 人＋己方前排即時裁決；浮窗於 `Lv < 11 && time < 600` 顯示 |
| **悠咪 Yuumi** | `350` | 貓咪摯友（`Best Friend` 友誼層數長駐綁定） | `core_partner`（**累積層數後極難更換**） | 選角、載入、局內開局 `0:00–2:00` 於浮窗提醒第一波兵即附身正確輸出核心 |
| **卡力斯 Kha'Zix** | `121` | `R 虛空突襲`（`Lv 6 / 11 / 16` 永久三選進化） | `permanent_evolution`（**永久不可撤回**） | 選角與局內依敵方 5 人動態排序進化順序（預設 ARAM W 優先，警示 Q 孤立陷阱）；浮窗於開局及 `Lv 6 / 11 / 16` 顯示 |

No other champion in Patch `16.24.1` has an irreversible once-per-game ally binding or irreversible form/ally-upgrade lock. (Taric W has a 15s CD to switch freely; Rell E no longer tethers; Viktor eventually upgrades all 4 spells; Kai'Sa evolutions are stat-driven.)

---

## 2. Live Wiki-Verified Mechanics & Anti-Myth Guardrails

1. **Kalista `Black Spear` (`3599`) & `Fate's Call` (`429R`)**:
   - Rebind window is strictly **`< 3:00` (`180s`)** via re-purchasing `Black Spear` for `0g`. After `3:00`, permanently locked.
   - `R Fate's Call` cleanses CC, holds Oathsworn untargetable up to `4.0s`, knocks up `1.0 / 1.5 / 2.0s`, and **bounces the Oathsworn back to their OWN base attack range (`attackrange`)** from the nearest target hit.
   - **Melee engage tanks / AoE CC initiators (`range <= 250`)** land right in the enemy team → immediate follow-up CC chains!
   - **Ranged carries / artillery mages (`range >= 450`)** bounce back `450–650` units away → cannot follow up with melee engage. Only bind a ranged carry when the team has **ZERO** melee/engage champions, and explicitly label the strategy **「保命／淨化控場用，勿把後排丟進敵陣」**!
   - **STRICT ANTI-MYTH RULE — Blitzcrank (`53`)**: Riot patched the old "Balista" cross-screen pull years ago; per live Wiki (`Template:Data_Blitzcrank/Rocket_Grab`), moving Blitzcrank during `Q` pulls the enemy to Blitzcrank's **old** location. Blitzcrank is STILL an A/S-tier Oathsworn (`Kalista R` throws Blitz in → `E` knockup + `R` AoE silence + `Q` pick), NEVER claim `Q + R` drags the enemy back to Kalista!
   - **Channel Interactions (Verified Wiki `Fate's Call` notes)**:
     - `Fate's Call` **cannot be cast** during `Galio R (3)`, `Shen R (98)`, `Pantheon R (80)`, `Twisted Fate R (4)`.
     - `Fate's Call` **defers** during ally channels (`Fiddlesticks R`, `Nunu R`, `Katarina R`) until the channel finishes.
     - `Neeko R (518)` `Pop Blossom` (`1.25s` windup) **can start/complete windup during stasis/untargetability** → S+ unstoppable bomb delivery!
     - `Taric R (44)` `Cosmic Radiance` (`2.50s` delay) **works on untargetable allies** → S+ invulnerable dive delivery!
   - **Anti-Synergy Trap — Yuumi (`350`)**: Always score Yuumi at the bottom with explicit `avoid: true` (`"強烈避雷：附身下難觸發 W 雙標記，R 投出毫無坦度與團控"`).
2. **Sylas (`517`) vs Enemy Kalista (`429`)**:
   - Per live Wiki (`Black_Spear`), Sylas can buy `Black Spear` (**Item ID `3600`**, `0g`) in the shop before `3:00` to bind an ally so hijacked `Fate's Call` is usable.
3. **Ornn (`516`) `Master Craftsman`**:
   - Upgrades 1 ally per level at `Lv 14, 15, 16, 17` (once per ally per game, permanent), adding **`+1,000g`** of upgradeable stats to their **first eligible Legendary item**, and granting Ornn `+4%` bonus Armor/MR/HP per upgrade (up to `30%`).
   - Prioritizes high-scaling carries (ADCs / AP Hypercarries / Scaling Fighters) over pure supports/tanks, and in **Live Match** inspects each ally's live `owned` items + KDA to flag whether they **already own an upgradeable Legendary item** (price ≥ 2000g, non-boots, non-starter) or need to finish their 1st item first!
4. **Kayn (`141`) `The Darkin Scythe`**:
   - Permanent once-per-game transformation: **Rhaast (紅凱)** vs **Shadow Assassin (藍凱)**.
   - Enemy-aware scoring: Counts enemy melee tanks/bruisers (`range <= 300` or tank/juggernaut/fighter) vs squishy ranged/mages/marksmen/enchanters, PLUS checks ally team frontline (`frontline == 0` pushes toward Rhaast). Includes orb-farming tip (melee targets drop Red orbs, ranged targets drop Blue orbs) and matching build style (`鬥士續戰` vs `穿甲消耗`).
5. **Yuumi (`350`) `Feline Friendship`**:
   - Ranks allies by **Attack-Speed / On-Hit / Hypercarry / Dive-Carry** synergy (leveraging W on-hit heal, E AS buff, Q on-hit magic damage, R mouse-guided heal waves). Warns against anchoring to long-range poke/artillery mages (`Xerath, Ziggs, Vel'Koz, Lux`, etc.) who barely auto-attack.
6. **Kha'Zix (`121`) `Void Assault`**:
   - Permanent 3-of-4 evolution order at `Lv 6 / 11 / 16`. Recommends **W first** (`三叉 60%/90% 群體緩速消耗`) as ARAM baseline, dynamically adjusting 2nd/3rd (`E` reset vs squishy comps, `R` stealth vs point-and-click/skirmish, `Q` only vs heavy melee divers) and explicitly explaining why blind Lv 6 Q evolve is a trap in 5v5 single-lane ARAM.

---

## 3. Architecture & Data Contracts

### 3.1 Backend (`src-tauri/src/`)

1. **Enrich Live Ally Data in `src-tauri/src/engine.rs`**:
   - In `live()`, alongside `team: Vec<u64>`, emit `allies: Vec<V>` with `{ id, level, owned, kills, deaths, assists }` for each teammate (matching the existing `enemies` shape!).
   - Also keep `team` unchanged for 100% backwards compatibility.
   - In `src-tauri/src/main.rs` (`team_plan` command), accept optional `allies` (live ally metadata), `time` (seconds), `level` (active player level), and `owned` (active player items) — all with `#[serde(default)]` so existing callers and tests stay 100% compatible!

2. **Expand Kalista Partner Combos in `src-tauri/src/combos/catalog.rs` & `spells.json`**:
   - Expand `OATH` partner roster beyond the original 12 to include all high-impact ARAM Oathsworn engagers (e.g. `32, 12, 518, 85, 54, 89, 111, 526, 3, 44, 201, 497, 72, 516, 154, 57, 79, 53, 412, 223, 131, 127, 50, 62, 875`).
   - Add any new spell timing constants to `spells.json` ONLY with live-verified Wiki checks so `pnpm verify:combos` remains **100% PASS (0 DRIFT)**.
   - Improve `kalista()` in `catalog.rs` with partner-specific verified execution timelines (e.g., `Neeko R` precast windup `T-1.25s`, `Taric R` precast `T-1.50s` invulnerable bomb, `Kennen R` unstoppable delivery, `Amumu R` chain `2.35s`, `Alistar Q` chain, `Malphite R` chain, `Nautilus / Leona / Rell / Rakan / Braum / Galio / Blitzcrank / Thresh / Ornn / Zac / Skarner / Diana / Lissandra / Sett / Wukong` exact verified cues).
   - Add `oath-anti` anti-synergy warning if `429` (Kalista) and `350` (Yuumi) are on the same team (only warning NOT to bind Yuumi; low penalty `0.5` since Kalista simply binds another ally instead!).
   - Keep `entire_snapshot_pair_catalog_is_consistent` test updated with the new exact verified pair count & invariants!

3. **New Pure Module `src-tauri/src/combos/decisions.rs`**:
   - Exported from `combos.rs` and attached as `decisions: Vec<MatchDecision>` inside `TeamPlan` (`#[serde(rename_all = "camelCase")]`).
   - Struct schema:
     ```rust
     #[derive(Clone, Serialize)]
     #[serde(rename_all = "camelCase")]
     pub(crate) struct DecisionOption {
         pub key: String,              // champId string (e.g. "518") or choice key ("rhaast", "shadow_assassin", "W-E-R")
         pub champ_id: Option<u64>,    // Some(ally_id) for ally-target decisions (Kalista, Sylas, Ornn, Yuumi)
         pub label: String,            // Display title (e.g. "妮可", "紅凱 · 冥血族裔", "Lv6 W → Lv11 E → Lv16 R")
         pub grade: &'static str,      // "S+" | "S" | "A" | "B" | "避雷"
         pub score: f64,               // 0..100
         pub recommended: bool,        // true for #1 pick
         pub avoid: bool,              // true for traps (e.g. Yuumi Oathsworn)
         pub ready: Option<bool>,      // Ornn live check: true if ally has eligible Legendary item right now
         pub reason: String,           // Concise 1-line why
         pub combo_headline: Option<String>, // e.g. "妮可 R 蓄力 → 克黎思妲 R 投擲引爆"
         pub combo_timing: Option<String>,   // e.g. "T-1.25s 妮可開 R，T+0.00s 落地擊飛接暈"
     }

     #[derive(Clone, Serialize)]
     #[serde(rename_all = "camelCase")]
     pub(crate) struct MatchDecision {
         pub kind: &'static str,       // "kalista_oath" | "sylas_spear" | "ornn_upgrade" | "kayn_form" | "yuumi_best_friend" | "khazix_evolve"
         pub lock_badge: &'static str, // "3:00 後永久鎖定" | "每人限一次 · 永久" | "全場永久變身" | "摯友長駐綁定" | "永久不可逆進化"
         pub title: String,            // e.g. "漆黑長矛 · 誓約者綁定推薦"
         pub subtitle: String,         // Mode/mechanic summary & timing rule
         pub urgent: bool,             // true when action is immediately needed right now (e.g. Kalista <3:00 holding 3599, Ornn Lv14-17, Sylas <3:00 vs Kalista)
         pub hud_callout: Option<String>, // Compact 1-line HUD text (<= 34 CJK chars) when timely, None when window passed!
         pub options: Vec<DecisionOption>, // Ranked best -> worst
         pub warning: Option<String>,  // Anti-myth / fallback / channel-conflict note
     }
     ```
   - **Strict HUD Noise Control**:
     - `hud_callout` MUST ONLY be `Some(...)` during the relevant action window:
       - `kalista_oath`: `phase == "live"` and `time < 180.0` (stronger text if `owned.contains(&3599)`, gentle rebind reminder if not; `None` once `time >= 180.0`!)
       - `sylas_spear`: `phase == "live"` and `enemies.contains(&429)` and `time < 180.0` (`None` once `time >= 180.0`)
       - `ornn_upgrade`: `phase == "live"` and `(14..=17).contains(&level)` (`None` before Lv 14 or at Lv 18)
       - `kayn_form`: `phase == "live"` and `level < 11 && time < 600.0`
       - `yuumi_best_friend`: `phase == "live"` and `time < 120.0`
       - `khazix_evolve`: `phase == "live"` and (`time < 45.0` || `matches!(level, 6 | 11 | 16)`)

### 3.2 Frontend (`src/`)

1. **`src/domain.ts` & `src/useRift.ts`**:
   - Add `AllyState`, `DecisionOption`, `MatchDecision` TypeScript types and include `decisions?: MatchDecision[]` on `TeamPlan` and `allies?: AllyState[]` on `Frame`.
   - Pass `allies`, `time`, `level`, `owned`, and `phase` into `invoke("team_plan", ...)` in `useRift.ts` (avoid unnecessary re-invokes every second: pass coarse bucketed `windowKey` or throttle when `time` crosses decision thresholds `45s / 120s / 180s / 600s` or when `level`, `owned`, `team`, `enemies`, or ally item counts change!).
   - Pass `decisionCallout?: { badge: string; text: string; urgent: boolean }` into `ShopData` in `shopData()`.

2. **Desktop Panel (`PermanentDecisions` in `src/visuals.tsx`, rendered in `Select` & `Live` in `src/work.tsx`)**:
   - Authentic LoL Hextech styling (sharp brass border `#c8aa6e`, dark hextech surface, cyan accent for S+/recommended, muted crimson for `避雷`, **ZERO emojis**, **ZERO oversized corner radii**).
   - Shows:
     - Header: decision title + crisp lock badge (`3:00 後永久鎖定` / `每人限一次 · 永久` / `全場永久變身` etc.) + urgent gold tag if in-game action is pending right now.
     - Ranked options row/list: `#1 推薦` highlighted card with ally portrait (`<Icon />`), grade (`S+` / `S` / `A` / `B` / `避雷`), 1-line reason, **exact partner combo headline & timing**, and (for Ornn live) ready badge (`可立即鍛造` / `待出傳說裝`).
     - Secondary options (#2–#4) compactly underneath so the player immediately sees the full fallback ranking (e.g. if #1 teammate is AFK or refused) + any `避雷` warning!
   - Renders cleanly in BOTH **Champ Select** and **Live Match** (`Select` & `Live` in `src/work.tsx`). When `plan.decisions` is empty (other 167 champions), renders `null` (zero layout change).

3. **In-Game Shop HUD (`ShopHUD` in `src/visuals.tsx`)**:
   - Inside `.tactical-drawer` (expanded opening / death / `Alt+B` drawer — NEVER bloating the `< 1%` combat micro-pill!), if `d.decisionCallout` is present, render a crisp single-line `.shop-decision` strip (brass highlight when `urgent`) right in `.shop-context` without breaking zero-scroll height budgets across 720p–4K!

4. **Demo / Practice Support**:
   - Make sure the existing demo works seamlessly AND add a quick unit/component test verifying `Kalista` (`429`) + `Amumu (32)` / `Neeko (518)` / `Yuumi (350)`, `Ornn (516)`, `Kayn (141)`, `Sylas (517) vs Kalista`, `Yuumi (350)`, and `Kha'Zix (121)`!

---

## 4. Mandatory Verification Gates

1. Bump version to **`2.8.0`** across `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `README.md`, `README_WINDOWS.txt` (keep `Cargo.lock` synced).
2. Run ALL verification gates cleanly:
   - `pnpm verify:offmeta` (81/81 PASS)
   - `pnpm verify:combos` (100% PASS, 0 DRIFT on live Wiki!)
   - `pnpm verify:drift` (0 actionable drift)
   - `pnpm typecheck`
   - `pnpm test` (add frontend tests for `PermanentDecisions` + `ShopHUD` decision callout!)
   - `pnpm build`
   - `(cd src-tauri && cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings)` — including comprehensive Rust unit tests for ALL 6 champions, all-squishy Kalista fallback, Blitzcrank anti-myth check, Kalista+Yuumi trap, Ornn live Legendary readiness check, Kayn enemy-comp switch, Sylas-vs-Kalista conditional activation, Kha'Zix evolution order, HUD window auto-expiry (`time >= 180s`), and `entire_snapshot_pair_catalog_is_consistent`!
3. Cross-compile Windows x64 NSIS installer + Portable ZIP (`dist-windows/RiftZero_2.8.0_x64-setup.exe`, `dist-windows/RiftZero-v2.8.0-Windows-x64.zip`, `dist-windows/riftzero.exe`, `dist-windows/SHA256SUMS.txt`) with `cargo-xwin`, verify PE32+ x64, ZIP integrity, NSIS payload extraction, SHA-256 sums, 0 emojis in `src/`, 0 local paths/secrets.
4. Do NOT commit, push, or publish to GitHub yet — leave clean local changes in the shared workspace so the parent agent can run independent verification, publish Release `v2.8.0`, and deploy to Windows!
