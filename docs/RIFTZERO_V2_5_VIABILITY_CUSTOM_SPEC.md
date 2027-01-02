# RiftZero v2.5 — Patch-Aware Playstyle Viability, Win-First Auto & Player Customization Spec

Upgrade RiftZero from `v2.4.0` to **`v2.5.0`** so that all 81 curated off-meta builds remain available for fun while RiftZero dynamically evaluates **live patch health** (preventing nerfed/trap builds from hijacking automatic shop recommendations) AND empowers players with **clean preference modes + per-champion pinned custom defaults**.

> **Non-negotiable invariants**:
> - Preserve ALL existing `v2.0`–`v2.4` features and fixes (Grok 4.7 P0/P1/P2 fixes, v2.1 counterfactual routes, v2.2 122/122 Wiki skill combos, v2.3 81/81 Wiki off-meta builds & dual-queue LCU sync, v2.4 zero-obstruction 720p–4K HUD & smart micro-pill).
> - **ZERO static nerfed/strong labels in `offmeta.json`** — every health classification is derived dynamically from live mode-isolated data + item legality.
> - **Authentic LoL Hextech UI** — ZERO emojis anywhere in `src/` (use crisp geometric Hextech status dots & brass/emerald/cyan/amber/crimson pills), ZERO oversized corner radii, ZERO raw Augment win-rate % displays (Riot policy compliance).
> - **Public repo hygiene** — ZERO local paths, personal tags, hostnames, or secrets anywhere in code, docs, or tests.

---

## 1. Dynamic Patch Health Engine (`src-tauri/src/advisor/health.rs`)

Add a pure Rust module `advisor/health.rs` shared across desktop UI, overlays, LCU sync, and counterfactual route previews.

### A. Data Structure
```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Strong,     // 版本強勢 — observed, clearly ahead of baseline, auto-eligible
    Viable,     // 本版可用 — observed, competitive with baseline, auto-eligible
    Weak,       // 本版偏弱 — observed, significantly behind baseline/best, NOT auto-recommended
    Unobserved, // 未觀測／娛樂 — insufficient live sample, NOT auto-switched by default
    Invalid,    // 裝備已失效 — required core item confirmed unavailable/removed, sync blocked
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Freshness { Live, Snapshot, Stale }

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleHealth {
    pub status: HealthStatus,
    pub label: &'static str,           // "版本強勢" | "本版可用" | "本版偏弱" | "未觀測" | "裝備已失效"
    pub freshness: Freshness,
    pub patch: String,                 // e.g. "16.24"
    pub queue: u32,                    // 2400 or 450
    pub estimated_wr: Option<f64>,     // representative item/cluster estimate (NOT raw augment WR)
    pub effective_games: u64,
    pub delta_baseline: Option<f64>,   // pp vs same-source internal baseline
    pub delta_best: Option<f64>,       // pp vs best reliable style in same queue
    pub auto_eligible: bool,
    pub sync_allowed: bool,            // false ONLY when status == Invalid
    pub summary: String,               // concise player-facing reason (never overclaim official nerf)
}
```

### B. Item Legality & Auto-Evolving Tear Item Support (`data.rs` + `health.rs`)
- In `data.rs`, record DDragon item metadata accurately without backfilling removed item stats from stale `snapshot.json` when live DDragon loads:
  - `purchasable`: `dd["gold"]["purchasable"] != false`
  - `ha`: `dd["maps"]["12"] != false` (Howling Abyss map 12)
  - `from`: component IDs
  - `special`: `dd["specialRecipe"]` (optional u64)
- A core item ID is **valid on Howling Abyss** if:
  1. The item exists in live `db["item"]` AND (`ha && purchasable`), OR
  2. It is a known auto-evolving item whose purchasable precursor exists & is valid on HA (specifically: `3040` 熾天使 ← `3003` 大天使, `3121` 芬布爾之冬 ← `3119` 凜冬將至, `3042` 終極魔劍 ← `3004` 魔劍正宗, or any item with `from` containing a valid purchasable HA item when `inStore == false` / `specialRecipe` is set).
- **Important**: If live DDragon failed to load (network error), NEVER mark items `Invalid` based on network failure — mark `Freshness::Snapshot` or `Freshness::Stale` instead.
- If a **late/situational** item is removed in a future patch, silently filter it out rather than invalidating the whole build. Only mark `HealthStatus::Invalid` (`sync_allowed = false`) when a **required core item** is confirmed unavailable in live DDragon!

### C. Mode 2400 (ARAM: Mayhem) Statistical Formula (No Cross-Region or Survivor Bias)
1. **Representative Core Items** (same rules for curated AND data-derived playstyles):
   - Curated styles use their declared `core` items (preserving cross-bucket bridge items such as `3115` 納什之牙 on Twitch/Varus AP, `4005` 帝王命令 on Ashe Ult-CDR).
   - Data-derived styles use their top 2–3 highest-pickRate class-identifying items (excluding boots, components < 1000G, and generic finishers).
   - Pick up to the **first 2** representative items present in live `det["items"]` with `games > 0` (selected by core order / pickRate — NEVER sorted by winRate!).
2. **Sample Shrinkage (No Double Counting)**:
   - With 2 matched core items `(r1, n1)` and `(r2, n2)`:
     - `r = (r1 + r2) / 2.0`
     - `n_eff = n1.min(n2).min(20_000)` (never sum overlapping games!).
   - With 1 matched core item `(r1, n1)`:
     - Only treat as **weak negative evidence** if `n1 >= 1_500` and it is the build's unmistakable anchor (e.g., `3084` Heartsteel on Fizz/Ekko, `3118` Malignance on Jarvan AP, `3153` BotRK on Lulu AD) with `n_eff = (n1 / 2).min(10_000)`; otherwise mark `Unobserved`.
3. **Same-Source Internal Baseline `b` (Fixes ARAMGG CN vs WORLD Mismatch)**:
   - NEVER subtract ARAMGG WORLD item WR from Tencent CN champion overall WR!
   - Compute `b` as the `pickRate`-weighted mean of observed eligible styles for that champion from the **same** `det["items"]` source (falling back to `champ["mayhem"]["winRate"]` only when < 2 styles are observed).
4. **Empirical-Bayes Shrinkage & Conservative Uncertainty**:
   - `mu = (n_eff * r + 400.0 * b) / (n_eff + 400.0)`
   - `sigma = ((mu * (1.0 - mu)) / (n_eff + 401.0) + 0.005_f64.powi(2)).sqrt()`
5. **Conservative Product Thresholds**:
   - Identify `best`: highest `mu` among observed styles with `n_eff >= 1_000` and `>= 2` matched core items (or top reliable style).
   - Uncertainty check between `best` and style `i`: `gap_sig = (best.mu - mu) > 1.64 * (best.sigma + sigma)`.
   - Classification:
     - `Invalid`: required core item confirmed unavailable in live DDragon.
     - `Unobserved`: `< 2` core hits (unless clear 1-item anchor weak signal above), or `n_eff < 400`, or no comparable baseline.
     - `Weak`: `(b - mu >= 0.025 || (best.mu - mu >= 0.0225 && gap_sig))` AND `n_eff >= 400` (and for 1-item anchor: `best.mu - mu >= 0.04 && n_eff >= 750`).
     - `Strong`: `freshness == Freshness::Live` AND `n_eff >= 1_000` AND `mu - b >= 0.015` AND `best.mu - mu <= 0.015` AND `(mu - b) > 1.64 * sigma`.
     - `Viable`: all other observed styles with adequate evidence.
   - Note: Never say `"官方已削弱"` unless comparing historical patch diffs; use honest copy `"本版偏弱 · 低於主流流派"` / `"本版表現估算"`.

### D. Mode 450 (Standard ARAM) Strictly Isolated Evaluation (`data.rs` + `health.rs`)
- In `data.rs`, preserve OP.GG 450 signals inside `detail["aram"]`:
  - `coreSets`: all entries from `op["data"]["core_items"]` (`ids`, `play`, `win`, `pick_rate`) — not just `[0]`!
  - `roles`: entries from `op["data"]["summary"]["roles"]` (e.g., `Marksman`, `Mage`, `Tank`, `Fighter`, `Assassin`, `Support` with `play` and `win_rate`) when present.
  - `opPatch`: OP.GG `meta.version` if present.
- In `health.rs` for `queue == 450`:
  - NEVER borrow 2400 Mayhem health, `det["items"]`, or Hextech augments!
  - Evaluate playstyles using 450 `coreSets` (matching core cluster WR vs same-stage average) cross-checked with 450 `roles` directional WR (e.g., on Ashe 450, OP.GG `Marksman` 54.6% vs `Mage` 42.9% with `> 30,000` games clearly flags `ult_haste` / `ap_burst` as `Weak` on 450!).
  - When 450 sample is insufficient (`< 400` games across matching `coreSets` and no clear role divergence), classify as `Unobserved` (`"450 暫無足夠流派樣本"`) and keep OP.GG mainstream default cleanly intact.

---

## 2. Win-First Auto-Default & Clean Resolution Priority (`styles.rs`, `affinity.rs`, `advisor.rs`, `engine.rs`)

### A. Quality-Adjusted Recommendation Score (Fixes Ashe & Malphite High-Pickrate Traps)
- Keep `share` for informational display, and compute `recommendation_score` per style:
  ```rust
  score = 100.0 * (mu - sigma) + 0.75 * (p_i / p_max).sqrt()
  ```
- Popularity bonus is capped at `+0.75 pp` (breaks close ties within `0.5 pp` in favor of popular mainstream builds, NEVER overrides a real 2.5–5.5 pp win-rate deficit!).
- **Verified expected outcomes on `16.24.6`**:
  - **Ashe (`22`) 2400 Auto**: `暴擊射手` (`~45.6`) beats `主R大招流` (`~43.5`)!
  - **Malphite (`54`) 2400 Auto**: `護甲坦克` (`~50.6`) beats `AP 核彈` (`~45.6`)!
  - **Twitch (`29`) & Jinx (`222`) 2400 Auto**: `暴擊射手` wins cleanly!
  - **Shaco (`35`) & Miss Fortune (`21`) 2400 Auto**: viable/strong AP builds remain eligible!
- **Decouple `styles[0]` from OP.GG fallback (`advisor.rs`)**: Track the mainstream fallback anchor separately instead of assuming `styles[0]` is always the OP.GG core slot.
- Perform full health evaluation BEFORE trimming to the top 5 displayed styles so the best reliable style AND curated styles are never accidentally pruned!

### B. Resolution Priority (`Resolution::resolve`) + Backend Enforcement
Accept `offmeta_policy` (`"balanced"` | `"explore"` | `"strict"`) and `custom_style` (optional user-pinned default for this `(mode, champId)`) in `advisor::analyze` AND `engine::perform`:

| Priority | Condition | Behavior |
|---|---|---|
| 1 | `health.status == Invalid` | **Blocked on BOTH frontend & backend `engine::perform`** (falls back to healthiest valid style for Auto, or returns clear error if manually forced). |
| 2 | Current-match manual click (`manual`) | Always honored (preserves fun!), keeping honest warning if `Weak` or `Unobserved`. |
| 3 | Player's personal pinned custom default (`custom_styles["<mode>:<champId>"]`) | Honored automatically (`reason: "你的自訂預設"`) unless `Invalid` — keeps honest `本版偏弱` / `未觀測` badge so player knows! |
| 4 | Committed owned items (`>= 2,400 G` or 2 curated hybrid core items) | Continues the player's live build (`reason: "依已買裝備延續"`) — never forces wasted gold mid-game! |
| 5 | Hard-pivot Mayhem augment (`ADAPt`, `escAPADe`, Tank anchors, etc.) | In `balanced`/`strict`: chooses best **healthy (`Strong`/`Viable`)** compatible style; if only `Weak`/`Unobserved` AP exists (e.g. Twitch/Lucian + `ADAPt`), provides safe conversion items + clear risk note instead of blindly auto-syncing a weak recipe. In `explore`: allows unlocking curated fun routes with warning badge. (450 ignores all augments!) |
| 6 | Team comp gap / other augment votes | Only chooses among `auto_eligible` (`Strong` / `Viable`) styles (or fun styles in `explore` mode). |
| 7 | General `Auto` | Picks highest `recommendation_score` among `auto_eligible` styles (falling back to mainstream if all styles lack samples). |

- Apply the **exact same** `Resolution` + `offmeta_policy` inside counterfactual `route` simulation (`advisor.rs`) so candidate card previews always match post-pick builds!

---

## 3. Player-First Settings & Personal Pinning (`store.rs`, `pages.tsx`, `work.tsx`, `useRift.ts`)

### A. Backwards-Compatible `Config` Additions (`store.rs`)
```rust
#[serde(default = "default_offmeta_policy")]
pub offmeta_policy: String, // "balanced" (default) | "explore" | "strict"
#[serde(default)]
pub custom_styles: std::collections::BTreeMap<String, String>, // key: "mayhem:22" or "aram:54" -> StyleId
```
- Existing user `config.json` files deserialize cleanly with defaults (`"balanced"`, empty `custom_styles`).

### B. Clean `PlaystyleSelector` UX (`src/work.tsx`, `src/style.css`)
- Every playstyle button shows a crisp **geometric Hextech status indicator** (ZERO emojis!):
  - `強勢` (emerald dot/border), `可用` (subtle neutral/cyan), `偏弱` (amber dot + tooltip `"本版偏弱 · 估算低於主流"`), `娛樂` (muted brass dot `"未觀測"`), `失效` (disabled crimson `"裝備已失效"`).
- **By Policy Mode**:
  - **`穩健推薦 (balanced, default)`**: Directly shows `自動` + `Strong`/`Viable` styles (plus active/pinned style if chosen); tucks `Weak`/`Unobserved` styles behind a compact 1-click **`更多玩法 (+N)`** toggle button right on the strip so fun builds are never hidden far away!
  - **`自由探索 (explore)`**: Expands all playstyles directly on the strip with live health badges.
  - **`嚴謹上分 (strict)`**: Hides `Weak`/`Unobserved` styles from the in-match strip (still shows an already-committed or pinned style if active; all 81 builds remain browsable in `英雄榜 → 黑科技總覽`).
- **One-Click Personal Custom Default (`設為預設` / `已設為預設`)**:
  - Right next to the active playstyle reason pill, show a sleek brass pin button (`設為本英雄預設` when a non-auto style is active, or `已釘選預設 · 取消` when pinned) so any player who loves AP Ashe or AD Thresh can lock their personal default per `(mode, champId)` in 1 click!
- **Contextual Risk Callout**: When an active style is `Weak` or `Unobserved`, display a calm, non-preachy amber Hextech notice strip (e.g., `本版表現估算偏低（相對主流約 -3.9%），仍可自由遊玩並同步商店`) — never nag or block manual play (only block `Invalid`).

### C. `英雄榜 → 黑科技總覽` Lazy Health Cache & Direct Apply (`src/pages.tsx`, `src-tauri/src/main.rs`)
- **Zero startup network storm**: Do NOT fetch 71 champion details at startup.
- Add a lightweight cached health-summary store in Rust (`health_cache` command / state map keyed by `(queue, gamePatch, dataVersion, champId, itemCatalogVersion, algoVersion)`) that:
  1. Naturally fills whenever any champion is loaded in Work / Tiers / Lab.
  2. Allows `黑科技總覽` to lazily batch-evaluate visible / filtered rows (max 2 concurrent requests, deduplicated by champion, canceled on unmount/tab change).
- Add clean health filter pills in `黑科技總覽`: **`全部`** | **`本版推薦`** (`strong`+`viable`) | **`偏弱慎選`** (`weak`) | **`娛樂實驗`** (`unobserved`).
- When inspecting the **currently-in-match champion** from `黑科技總覽`, offer an explicit **`套用至本場`** action button (while browsing other champions stays strictly read-only and never touches the active match shop!).
- In **Settings (`設定`)**, add a concise **「冷門流派與自訂預設」** section containing:
  1. 3-option segmented selector for `offmeta_policy`: **`穩健推薦（預設）`** | **`自由探索`** | **`嚴謹上分`** (with 1-line description of each).
  2. Compact list of the player's pinned `custom_styles` (showing Mode + Champion + Style label + individual `移除` button & `全部清除` button; shows `"尚未設定個人預設流派"` when empty).

---

## 4. Mandatory Verification Gates

1. **Pure Rust Unit Tests (`cargo test`)**:
   - **Ashe (`22`) 2400 Auto**: resolves to **`暴擊射手`**, NOT `主R大招流`; `主R大招流` is classified `Weak` (not `Invalid`), still manually selectable & syncable!
   - **Malphite (`54`) 2400 Auto**: resolves to **`護甲坦克`**, NOT `AP 核彈`!
   - **Strong off-meta stays eligible**: e.g. Shaco/MF viable/strong AP stays `auto_eligible`.
   - **Unobserved builds** (`Lucian AP`, etc.): classified `Unobserved`, never auto-selected in `balanced`, manually selectable.
   - **Player personal pin (`custom_styles`)**: pinning `mayhem:22 -> ult_haste` makes Ashe automatically select `主R大招流` (`reason: "你的自訂預設"`) while keeping its `Weak` warning badge; clearing restores `暴擊射手`!
   - **Owned-item commitment**: owning `3118 + 4005` on Ashe continues `主R大招流` (`依已買裝備延續`) even in `balanced` mode!
   - **`ADAPt` policy difference**: in `balanced`/`strict`, Twitch + `ADAPt` does NOT blindly auto-sync weak `AP E毒爆`; in `explore`, fun unlock works with risk warning!
   - **450 vs 2400 isolation**: 450 ignores Mayhem augments & 2400 item stats; OP.GG `roles` + `coreSets` evaluate 450 independently.
   - **Auto-evolving Tear items**: `3040` (Kog'Maw AP) and `3121` (Veigar Tank) pass legality via purchasable precursors `3003` / `3119`; removing a real core item marks `Invalid` and causes BOTH `advisor` AND `engine` sync check to reject it!
   - **`Config` backwards compatibility**: legacy v2.4 `config.json` without `offmeta_policy`/`custom_styles` deserializes cleanly.
2. **Frontend Tests (`pnpm typecheck && pnpm test -- --run && pnpm build`)**:
   - Test `PlaystyleSelector` in `balanced` (shows `更多玩法` drawer), `explore` (all expanded), `strict` (hides weak/unobserved), plus Pin/Unpin custom default interaction.
   - Test `Settings` offmeta policy selector & custom defaults list.
   - Test `黑科技總覽` health filter pills & lazy evaluation state.
3. **Full Regressions & Code Quality**:
   - `node scripts/verify-offmeta.mjs` (81/81 PASS)
   - `node scripts/verify-combos.mjs` (122/122 PASS)
   - `cd src-tauri && cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings`
   - Zero emojis in `src/`, zero local paths/secrets anywhere!
4. **Version Bump & Clean Windows x64 Release**:
   - Bump version to **`2.5.0`** in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, and UI header (`RIFTZERO V2.5`); update `README.md` (preserving the polished v2.4 homepage structure while adding the new v2.5 Patch-Aware Viability & Custom Defaults highlights + `v2.5.0` download link), `README_WINDOWS.txt`, and `FILES.txt`.
   - Cross-compile & package Windows x64 cleanly (`LANG=en_US.UTF-8 LC_ALL=en_US.UTF-8 XWIN_ACCEPT_LICENSE=yes pnpm tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc && sh scripts/package-windows.sh`), verifying PE32+ x64, ZIP integrity, NSIS extraction, and SHA-256 checksums in `dist-windows/SHA256SUMS.txt`.
