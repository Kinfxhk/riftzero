# RiftZero v2.7.0 Specification — Live Team Comp Win-Rate Engine, 5v5 Matchup Probability & Research-Verified Fact-Check Fixes

**Target Version**: `2.7.0` (`package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `README.md`, `README_WINDOWS.txt`)
**Aesthetic & Policy Guardrails**:
- Authentic League of Legends Client (Hextech dark `#091428` / brass `#C8AA6E` / light parchment) UI — **ZERO emojis in `src/`**, **ZERO oversized corner radii**, crisp beveled Hextech borders & tabular numerals.
- **Riot Developer Policy**: Never display raw Augment win rates anywhere in UI (augment win rates stay strictly internal to Rust scoring; UI shows Tier / Fit / Rank / Games). Champion & Team Comp model win rates ARE permitted and transparent (`陣容預估勝率 · 模型推算`).
- **Public Repo Hygiene**: Never embed local paths, usernames, Tailscale IPs, Riot IDs, or tokens anywhere in source or docs.

---

## Part 1: Empirical Research Fact-Check Fixes (From 125-Source & 20-Claim Audit)

### 1.1 Giant Slayer (`1195`) — True Size-Tier Mechanics (`advisor.rs`, `advisor/enemy.rs`)
- **Verified Wiki Mechanic (`Module:MayhemAugmentData/data`)**: `1195 巨人殺手` shrinks holder to 25% size (+20% MS) and grants `+10% / +15% / +25% / +30%` bonus damage against larger **small / medium / large / extra-large** targets — it is NOT a pure HP-only threshold.
- **Fix in `enemy.rs`**:
  - Add `large_count: usize` and `small_count: usize` to `enemy::Analysis`:
    - `large_count`: count enemies who are naturally large-model / size-scaling champions (e.g., `31` Cho'Gath, `14` Sion, `54` Malphite, `36` Mundo, `223` Tahm Kench, `516` Ornn, `111` Nautilus, `12` Alistar, `154` Zac, `72` Skarner, `3` Galio, `82` Mordekaiser, `6` Urgot, `106` Volibear, `89` Leona, `113` Sejuani, `201` Braum, `57` Maokai, `79` Gragas, `136` Aurelion Sol, `53` Blitzcrank, `526` Rell, `897` K'Sante, `875` Sett, `122` Darius, `420` Illaoi, `75` Nasus, `58` Renekton, `50` Swain, `266` Aatrox, `77` Udyr, `48` Trundle, `33` Rammus, `120` Hecarim, `245`? no Ekko is medium) OR own Heartsteel (`3084`), plus `usize::from(flags["giant"] == true) * 2`.
    - `small_count`: count enemies who are naturally small/yordle-tier champions (`17` Teemo, `18` Tristana, `45` Veigar, `117` Lulu, `115` Ziggs, `85` Kennen, `68` Rumble, `78` Poppy, `42` Corki, `74` Heimerdinger, `105` Fizz, `32` Amumu, `1` Annie, `142` Zoe, `350` Yuumi, `902` Milio, `901` Smolder, `711` Vex, `240` Kled, `150` Gnar).
- **Fix in `advisor.rs` (`score` for `id == 1195`)**:
  - `self.enemy.large_count >= 2 || self.enemy.giant_flag()` → `score += 12.0`, note `"針對敵方大體型／變大 · 最高 +25–30%"`.
  - `self.enemy.large_count == 1` → `score += 4.0`, note `"含大體型目標 · 穩定 +15–25%"`.
  - `self.enemy.known() && self.enemy.large_count == 0`:
    - If `self.enemy.small_count >= 3` → `score -= 6.0`, note `"多小型目標 · 體型增傷約 +10%"`.
    - Else (medium targets) → `score += 0.0` (NO false `-14` penalty!), note `"按體型分級 · 中型目標仍享 +15% 與 20% 跑速"`.

### 1.2 `123430` Rite of Ruin (`殞落之祭`) — Dual-Rule Precision (`advisor/styles.rs`, `advisor/planner.rs`)
- Keep `123430` classified as `ApBurst` for all 171 non-Windshitter champions so mages NEVER get pushed into AD Crit / Infinity Edge.
- **Exception for Yasuo (`157`) & Yone (`777`) in ARAM: Mayhem (`2400`) ONLY**:
  - Live 16.24 worldwide data (`n=282,622` Yasuo `62.57% WR`, `73.61% PR`; `n=166,204` Yone `57.78% WR`, `51.90% PR`) confirms `123430` is their #1 Mayhem core item due to `25% × 2 = 50%` crit + spammable Q/E shield.
  - Pass champion ID + `mayhem` context to `champion_item_style` (or handle cleanly): for `matches!(cid, 157 | 777) && mayhem`, classify `123430` as `Crit`.
  - Ensure `planner::item_crit(db, 123430)` returns `0.25` (DDragon `FlatCritChanceMod` or fallback `0.25`) so Yasuo/Yone's double-crit budget (`mult = 2.0`) accurately accounts for `50%` crit from `123430` (preventing crit overflow when paired with IE/Yun Tal/Shieldbow!).
  - In `planner.rs`, for `matches!(cid, 157 | 777) && c.mayhem && style == Crit`, preserve observed `123430` in slot 2 after `3153` (BotRK) when legal, followed by `6333` (Death's Dance) / `3031` (IE), and add a concise note `"海克斯雙倍暴擊 · 殞落之祭高頻洗盾"`.

### 1.3 Ashe (`22`) `ult_haste` Outdated Imperial Mandate Trigger (`advisor/offmeta.json`, `advisor.rs`)
- Live Wiki confirmed `Ashe W` only slows while `Imperial Mandate (4005)` now requires **immobilizing** (only R triggers it).
- Update `offmeta.json` entry for `champId: 22`, `style: "ult_haste"`:
  - `core`: `[3118, 4628, 6696]` (Malignance → Horizon Focus → Axiom Arc; remove `4005` from core!).
  - `late`: `[2503, 3137, 3089, 3157]`.
  - `scalingNote`: `"R 120% AP 魔傷 · W 已不觸發帝王命令，改用惡意＋視界專注＋公理弧刃循環冰箭"`.
- Update any unit tests referencing Ashe's old `[3118, 4005, 4628, 6696]` order.

### 1.4 Queue-Specific Mode Legality (`data.rs`, `advisor/planner.rs`, `advisor/health.rs`)
- **Exhaust (`3`) is DISABLED in ARAM: Mayhem (`2400`)**:
  - In `data.rs::build(..., mayhem: true, ...)`: NEVER return summoner spell `3` (Exhaust) for Mayhem! Filter out any summoner spell pair containing `3`; if every candidate contains `3` or fallback is empty, replace `3` with `32` (Mark/Snowball) for melee/tanks/fighters/assassins or `21` (Barrier) for ranged carries/mages/enchanters (preserving Flash `4`).
- **Mejai's Soulstealer (`3041`) is DISABLED on Map 12 (Howling Abyss)**:
  - Ensure `planner.rs::legal` explicitly excludes `3041` (`id != 3041`).
- **Heartsteel (`3084`) Queue Scaling Awareness**:
  - Classic 450 converts `5%` vs Mayhem 2400 converts `10%` — surface this cleanly in counterfactual decision notes when `3084` is in the build!

### 1.5 One-Line Counterfactual Decision Cards & Bias Notes (`advisor/planner.rs`, `domain.ts`, `work.tsx`)
- Add `decisions: Vec<Decision>` to `build_plan` output (serialized as `build.decisions`):
  ```ts
  export type Decision = {
    kind: "breakpoint" | "bias" | "queue" | "antiheal";
    title: string;
    rule: string;
  };
  ```
- Generate up to **3 crisp, relevant, mathematically verified one-line rules** based on the planned build, active style, mode, and enemy analysis (zero fluff, zero bloat in live `ShopHUD` pill — shown cleanly in Desktop `BuildPanel` and Live Match Build section!):
  - Collector (`6676`) or LDR (`3036`) / Mortal (`3033`) in plan → `kind: "breakpoint"`, `title: "收集者 vs 穿透"`, `rule: "Lv11 +500血：護甲 >64 選多明尼克（吃不到斬殺線 >41 即勝收集者）；高回復改致死宣告"`.
  - Deathcap (`3089`) or Void (`3135`) / Cryptbloom (`3137`) in plan → `kind: "breakpoint"`, `title: "死帽 vs 虛空杖"`, `rule: "前置 100 AP：目標魔抗 >90 虛空杖反超死帽；對手多魔防時先穿後帽"`.
  - Shadowflame (`4645`) or Stormsurge (`4646`) in plan → `kind: "breakpoint"`, `title: "黯影 vs 雷霆"`, `rule: "目標低於 40% 血黯影之炎領先；最大生命 >2,165 時雷霆風暴單套難觸發"`.
  - Healing counter active or `3165`/`6609`/`3075` in plan → `kind: "antiheal"`, `title: "重創節奏"`, `rule: "800G 重創小件已具完整 40% 減療，前期先卡散件保核心裝，後期再合大件"`.
  - Heartsteel (`3084`) in plan → `kind: "queue"`, `title: "心之鋼模式倍率"`, `rule: if mayhem { "海克斯 2400 疊層轉換 10%（經典僅 5%），搭鋼化任務收益翻倍" } else { "經典 450 疊層轉換僅 5% 且無雙防，逆風或對面多百分比傷慎首出" }`.
  - Hubris (`6697` / `126697`) or Collector (`6676`) in plan → `kind: "bias"`, `title: "順風偏誤提醒"`, `rule: "狂妄／收集者原始勝率含「贏先買」倖存偏誤，逆風或對面多前排優先穿透／核心"`.
  - Tank / Bruiser vs high pen / mono damage → `kind: "breakpoint"`, `title: "血抗配比"`, `rule: "雙防無 200 遞減上限；對面出 35% 穿透時提高生命值預算比例效益最佳"`.

---

## Part 2: Real-Time Team Comp Win-Rate Engine & 5v5 Matchup Probability (`src-tauri/src/comp.rs`)

Create a dedicated, pure, fast (<1ms), thoroughly unit-tested Rust module `src-tauri/src/comp.rs` integrated directly into `combos::analyze_team` (so `TeamPlan` carries everything in ONE clean IPC call!).

### 2.1 Champion Role & Capability Classification (All 173 Champions)
Using `db["champ"][id]` (`roles`, `damage`, `tags`, `range`, `mayhem`, `aram`, `balance`) plus curated capability sets where DDragon tags alone are imprecise:
- **Damage weights `(ad_w, ap_w)`**:
  - Carry/Damage dealers contribute full weight `1.0`, Tanks/Enchanters contribute `0.45` damage weight (so 4 ADCs + 1 Nautilus is `~89% AD / 11% AP`, NOT falsely "balanced"!).
  - Mixed-damage champions (e.g., Kai'Sa `145`, Kayle `10`, Kog'Maw `96`, Corki `42`, Jax `24`, Katarina `55`, Shyvana `102`, Volibear `106`, Udyr `77`, Ezreal `81`, Varus `110`, Akali `84`, Yone `777`, Warwick `19`, Shaco `35`, Teemo `17`, Smolder `901`, Twitch `29`, Briar/Gwen? Gwen is Magic+True) split `(0.55, 0.45)` or `(0.45, 0.55)`.
- **8 Structural Capabilities per Champion**:
  1. `frontline`: Tanks + Juggernauts/Tanky Bruisers (true damage-soakers).
  2. `hard_engage`: Reliable teamfight initiation / catch (Vanguards, Initiators, Divers with hard CC/engage like Malphite, Amumu, Nautilus, Leona, Ornn, Rell, Alistar, Zac, Sejuani, Rakan, Maokai, Sion, Skarner, Blitzcrank, Thresh, Kennen, Neeko, Wukong, Jarvan, Diana, Lissandra, Galio, Hecarim, Vi, Nocturne, Gragas, Sett, Briar, Ambessa, Pantheon, Kled, Swain, Urgot, Pyke).
  3. `sustained_dps`: Consistent tank-killing / tower-pushing DPS (Marksmen + Azir, Cassiopeia, Ryze, Kayle, Gwen, Brand, Lillia, Master Yi, Yasuo, Yone, Tryndamere, Bel'Veth, Kindred, Aurelion Sol, Karthus, Heimerdinger, Shyvana, Viego, Gwen, Jax, Fiora, Camille).
  4. `marksman`: Pure/primary Marksmen (`roles` contains `"marksman"` and not tank/fighter, plus Kindred/Graves/Akshan/Senna).
  5. `assassin`: Primary Assassins (`roles[0] == "assassin"` or pure burst diver without frontline durability).
  6. `waveclear`: Reliable safe lane clear (Mages + most Marksmen + Sivir/Jinx/Hwei/Viktor/Anivia/Lux/Xerath/Ziggs/Brand/Seraphine/Morgana/Orianna/Syndra/Aurelion Sol/Malzahar/Ryze/Azir/Taliyah/Vel'Koz/Mel/Aurora/Smolder/Caitlyn/Xayah/Varus/Tristana/Corki/Jayce/Gangplank/etc.).
  7. `sustain_peel`: Enchanters + Wardens + strong ally heal/shield/peel (Soraka, Sona, Nami, Lulu, Janna, Milio, Yuumi, Karma, Seraphine, Senna, Taric, Braum, Tahm Kench, Shen, Poppy, Thresh, Renata, Bard, Rakan, Alistar, Ivern, Zilean).
  8. `poke`: Long-range artillery / siege (`Long Range`/`Artillery`/`Poke` + Jayce, Varus, Ezreal, Kai'Sa, Caitlyn, Corki, Ashe, Nidalee, Zoe, Xerath, Vel'Koz, Ziggs, Lux, Hwei, Kog'Maw, Jhin, Karma, Seraphine).
  9. `tank_shred`: Dedicated %HP / True-damage anti-tank kits (Vayne, Kog'Maw, Brand, Gwen, Fiora, Varus, Kai'Sa, Vel'Koz, Lillia, Aurelion Sol, Smolder, Cassiopeia, Malzahar, Master Yi, Kayn, Camille, Darius, Sett, Trundle, Mordekaiser, Red Kayn, Vi, Bel'Veth, Evelynn, Amumu, Rumble, Cho'Gath).
  10. `anti_ad_tank`: Malphite, Rammus, Ornn, Leona, Braum, Tahm Kench, Taric, K'Sante, Poppy, Sejuani, Shen, Amumu, Nautilus.
  11. `anti_ap_tank`: Galio, Dr. Mundo, Maokai, Ornn, Kassadin, Tahm Kench, Zac, Shen, Cho'Gath.
  12. `pure_tank_support`: Tanks & Enchanters/Utility Supports without hyper-carry sustained DPS (used to detect "4+ 坦輔缺輸出"!).

### 2.2 Calibrated Team Win-Rate Model (Transparent Log-Odds)
Let `logit(p) = ln(p / (1 - p))` and `sigmoid(x) = 1 / (1 + e^-x)`.
1. **Individual Base Term (`L_ind`)**:
   - Queue-specific champion WR from `c[mode]["winRate"]` (default `0.50`), shrunk via Empirical Bayes toward `0.50`:
     - If `games > 0`: `p_i = (wr * games + 200.0 * 0.50) / (games + 200.0)`.
     - Else: `p_i = 0.85 * wr + 0.15 * 0.50`.
   - `naive_avg_wr = mean(p_i)`.
   - `L_ind = 0.72 * sum(logit(p_i))` (calibrated so individual champ strength contributes ~70% of draft signal, scaled proportionally when team size < 5).
2. **Structural Composition Term (`L_struct`, active once team size ≥ 3, scaled linearly for 3–4 champs and full weight at 5 champs)**:
   Each triggered rule produces a transparent `CompFactor { kind: "bonus" | "penalty", label: String, delta_pp: f64 }`!
   - **Damage Split** (using weighted `ap_pct` / `ad_pct`):
     - `ap_pct < 12` (Mono-AD, e.g., 5 AD / 0 AP): `-0.26` (~`-6.5 pp`) — `"純物傷陣 · 敵方堆護甲即克制"`
     - `12 <= ap_pct < 22` (Heavy-AD): `-0.12` (~`-3.0 pp`) — `"物傷過重 · 缺乏魔法威脅"`
     - `ad_pct < 12` (Mono-AP, e.g., 5 AP / 0 AD): `-0.22` (~`-5.5 pp`) — `"純魔傷陣 · 敵方堆魔防即克制"`
     - `12 <= ad_pct < 22` (Heavy-AP): `-0.10` (~`-2.5 pp`) — `"魔傷過重 · 缺乏物理持續傷"`
     - `30 <= ap_pct <= 70`: `+0.05` (~`+1.2 pp`) — `"混傷結構均衡"`
   - **Frontline & Fragility** (directly handles "5隻AD 勁快輸"):
     - `frontline == 0` (at ≥4 champs): `-0.24` (~`-6.0 pp`) — `"無前排 · 缺乏扛傷與進場空間"`
     - `marksmen >= 4` (4–5 Marksmen!): additional `-0.18` (~`-4.5 pp`) — `"多射手極脆 · 遭強開易瞬間崩盤"`
     - Else if `frontline == 0 && hard_engage == 0 && sustain_peel == 0` (5 glass-cannon zero-peel): additional `-0.12` (~`-3.0 pp`) — `"全脆皮零開團零保排"`
   - **All-Tank / Carry Deficit** (directly handles "全坦但得 0–1 輸出"):
     - `pure_tank_support >= 4 && sustained_dps == 0`: `-0.28` (~`-7.0 pp`) — `"全坦輔無持續輸出 · 難切坦與推塔"`
     - `pure_tank_support >= 4 && sustained_dps == 1`: `-0.14` (~`-3.5 pp`) — `"單核輸出 · 唯一 C 位倒下即乏力"`
   - **Role Coverage & Archetype Balance**:
     - `frontline >= 1 && hard_engage == 0` (at 5 champs): `-0.08` (~`-2.0 pp`) — `"缺乏先手硬開"`
     - `assassins >= 3`: `-0.16` (~`-4.0 pp`) — `"多刺客正面 5v5 團戰乏力"`
     - `waveclear == 0` (at 5 champs): `-0.10` (~`-2.5 pp`) — `"缺乏遠程清兵線權"`
     - `frontline >= 1 && hard_engage >= 1 && sustained_dps >= 1 && waveclear >= 1 && (25..=75).contains(&ap_pct)`: `+0.09` (~`+2.2 pp`) — `"前排／開戰／輸出／清兵齊全"`
     - `sustain_peel >= 1 && (marksmen >= 1 || frontline >= 2)`: `+0.06` (~`+1.5 pp`) — `"保排／續航放大團戰上限"`
3. **Mechanical Skill Combo & Anti-Synergy Term (`L_combo`)**:
   - Uses the exact verified 412 pair rules & 5 anti-synergy families from `combos.rs`!
   - `L_combo = (0.008 * team_combo_score).min(0.14) - (0.015 * team_anti_penalty).min(0.12)` (records a `"技能連招協同"` bonus or `"技能排斥風險"` penalty factor when nonzero).
4. **Solo-Side Estimated Team Win Rate (Champ Select)**:
   - `L_solo = L_ind + L_struct + L_combo`
   - `estimated_wr = sigmoid(L_solo).clamp(0.25, 0.75)`
   - `comp_delta_pp = (estimated_wr - naive_avg_wr) * 100.0` (exact difference showing how much comp synergy/imbalance lifts or drags down the raw individual average!)
   - `grade`: `S` (`>= 55%`), `A` (`>= 51.5%`), `B` (`>= 48.5%`), `C` (`>= 44.5%`), `D` (`< 44.5%`).

### 2.3 Bench Swap Live Counterfactual Team Win Rate (`combos.rs`)
- For EVERY candidate (your current champ + every bench champ), evaluate the FULL 5-ally team (`allies + candidate`) through `comp::evaluate_team`!
- Populate on every `Ranking` row in `TeamPlan.bench_ranking`:
  - `projected_team_wr: f64` (e.g., `0.534` → `53.4%`)
  - `team_wr_delta_pp: f64` (exact difference vs keeping current champion, e.g. `+8.2` pp!)
  - `individual_wr: f64` (queue-specific champion WR)
  - `projected_grade: &'static str` (`"S" | "A" | "B" | "C" | "D"`)
- **Bench Ranking Sort**: Rank by `projected_team_wr` (with tie-breaking by `total_score` / preserving current champion on ties), and set `should_swap = best_id != my_id && best.team_wr_delta_pp >= 1.5`!
- **Crucial Test Case**: 4 Ally ADCs + Current ADC (all ~53.5% individual WR) + Bench Nautilus (~50.5% individual WR) → Current team WR MUST be `< 47%` (strongly penalized despite high individual WRs!), swapping to Nautilus MUST yield `team_wr_delta_pp >= +5.0 pp`, and `best_id == 111` (Nautilus), `should_swap == true`!
- **Second Crucial Test Case**: 4 Ally Tanks + Current Tank (0 carries) + Bench Jinx → Current team WR MUST be penalized for zero DPS, swapping to Jinx MUST jump `team_wr_delta_pp >= +5.0 pp`!

### 2.4 Loading Screen + In-Game 5v5 Head-to-Head Matchup Win Probability (`comp.rs`, `engine.rs`)
- **Loading Screen Support (`engine.rs`)**:
  - When LCU `/lol-gameflow/v1/session` has `phase` in `["GameStart", "InProgress", "Reconnect"]` and `:2999/liveclientdata/allgamedata` is not online yet, parse `flow["gameData"]["teamOne"]` & `flow["gameData"]["teamTwo"]` (identifying our team via `summonerId`, `puuid`, or matching our `prev["id"]` championId) to populate `frame["enemies"]` (5 enemy `{id, owned: []}`) and `frame["team"]` (4 ally IDs) while keeping `frame["phase"] = "live"` (or `"select"` with `enemies` populated — wait: using `"live"` with `loading: true` or keeping `"select"`? Let's keep `frame["phase"] = "live"` with `loading: true` ONLY when all 10 IDs are resolved from `teamOne`/`teamTwo` so the user IMMEDIATELY sees the 5v5 Matchup Win Probability + Enemy Counter panel during Loading Screen, and when `:2999` responds `loading` becomes `false` with full gold/items/level!). Keep `prev` fallback safe when `teamOne`/`teamTwo` is absent!
- **Strictly Antisymmetric 5v5 Matchup Math (`comp::evaluate_matchup`)**:
  - `L_matchup(A, E) = (L_solo(A) - L_solo(E)) + L_cross(A, E)` where `L_cross(A, E) = -L_cross(E, A)`.
  - **5 Cross-Team Counter Terms (`L_cross`)** (each emitting a plain Traditional Chinese `MatchupFactor`):
    1. **Dive/Engage vs No-Frontline**: Side has `hard_engage >= 2 || (hard_engage >= 1 && assassins >= 2)` vs opponent `frontline == 0` → `+0.14` (`"強開／突進壓制無前排脆皮"`).
    2. **Armor/MR Wall vs Mono-Damage**: Opponent Mono-AD (`ap_pct < 15`) vs side `anti_ad_tank >= 1 || frontline >= 2` → `+0.16` (`"護甲前排完克純物傷陣"`). Opponent Mono-AP (`ad_pct < 15`) vs side `anti_ap_tank >= 1 || frontline >= 2` → `+0.14` (`"魔防前排克制純魔傷陣"`).
    3. **Tank-Shred vs Multi-Tank / Single-Carry All-Tank**: Opponent `frontline >= 3` vs side `tank_shred >= 2` (or `>= 1` top shredder `67|96|63|887|114`) → `+0.14` (`"百分比切坦克制多前排"`). Conversely, side `frontline >= 2` vs opponent `tank_shred == 0 && sustained_dps <= 1` → `+0.12` (`"敵方欠切坦火力 · 前排極難處理"`).
    4. **Poke vs Engage/Sustain Triangle**: Side `poke >= 3` vs opponent `hard_engage == 0 && sustain_peel == 0` → `+0.12` (`"長手消耗壓制無開戰無回復"`). Conversely, side `hard_engage >= 2 && frontline >= 2` vs opponent `poke >= 3 && frontline == 0` → `+0.10` (`"硬開前排 6 等後克制純消耗陣"`).
    5. **Sustain/Peel Edge**: Side `sustain_peel >= 2` vs opponent `hard_engage == 0 && assassins == 0` → `+0.08` (`"高續航保排拉長團戰優勢"`).
  - `ally_win_pct = (sigmoid(L_matchup) * 100.0).clamp(20.0, 80.0)` (rounded to 1 decimal), `enemy_win_pct = round1(100.0 - ally_win_pct)`.
  - Verify exact symmetry in unit tests: `evaluate_matchup(A, E).ally_win_pct + evaluate_matchup(E, A).ally_win_pct == 100.0` (within `0.15` rounding)!
  - Include `gameplan: String` (actionable 1-line tactical advice tailored to the strongest matchup factor!).

---

## Part 3: Frontend Hextech UI Integration (`src/domain.ts`, `src/useRift.ts`, `src/work.tsx`, `src/visuals.tsx`, `src/style.css`)

1. **Champ Select (`Select` view — `Team` + `Bench`)**:
   - **Live Team Comp Win-Rate Header inside `Team` panel**:
     - Shows bold Hextech readout: **`整隊預估勝率 54.6%`** + Grade badge (`S/A/B/C/D`) + subline **`個人均勝 51.2% · 陣容修正 +3.4%`** (or stark red warning when 5 ADCs: **`整隊預估 43.8%` · `個人均勝 53.2%` · `陣容修正 -9.4%`**!).
     - Compact factor tags showing exact causes (e.g., `純物傷 -6.5%`, `無前排 -6.0%`, `多射手極脆 -4.5%`, `技能連招 +2.4%`) + muted tooltip/caption `"模型推算 · 隊友換角即時重算"`.
     - Damage split bar (`物傷 XX% / 魔傷 YY%`) right above the Radar!
   - **Bench Swap Table (`候選區分析`)**:
     - Replace opaque score-only first column with **`換後整隊勝率 / 變化`** (e.g., **`53.4%`** with green **`+8.2%`** delta, or muted `-2.1%`), keeping individual champion WR in the `個人勝率` column so players immediately see when a lower-WR tank lifts the whole team by `+8%`!
     - In Demo Mode (`模擬選角`), allow clicking `交換` on any bench champion to **live-simulate the swap locally** (updating `demo.id` & `demo.bench`) AND provide a quick preset button or unbalanced demo starting roster (e.g., 4 ADCs / fragile comp with Nautilus & Orianna on bench!) so the user can experience live team-WR swings immediately!
2. **In-Game & Loading Screen (`Live` view — 5v5 Matchup Card)**:
   - Add a sleek Hextech **`雙方陣容勝率對比` (`MatchupPanel`)** right above `EnemyPanel` when `teamPlan.matchup` is present:
     - **Tug-of-war Hextech brass/cyan vs crimson split bar**: `我方 57.4%` ◄━━━╋━━━► `42.6% 敵方` (with both 5-champion portrait strips!).
     - Compact side-by-side comparison line: 我方 (`AD/AP% · 前排 · 開戰 · 切坦 · 等級`) vs 敵方 (`AD/AP% · 前排 · 開戰 · 切坦 · 等級`).
     - Top matchup counter tags (`+3.5% 強開克制無前排`, `+4.0% 護甲前排完克純物傷`) + 1-line actionable `開局打法提示` (`gameplan`)!
     - Transparent muted caption: `"模型依版本勝率、陣容結構、412 組連招與雙方克制推算"`.
   - Ensure Demo Mode `模擬海克斯` (`liveDemo`) populates 5 realistic enemies so `MatchupPanel` renders immediately in demo too!
3. **Counterfactual Decision Strip in `BuildPanel` & Live Build**:
   - Render `analysis.build.decisions` as compact Hextech brass/muted 1-line callouts below `Path` (max 3 concise lines) — NEVER added to the compact live `ShopHUD` pill so zero HUD obstruction!
4. **Update Header/Version & Public Docs**:
   - Bump `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` to `2.7.0`.
   - Update `README.md`, `README_WINDOWS.txt`, and `FILES.txt` cleanly (no private info!).

---

## Part 4: Mandatory Verification & Packaging Gates

1. `pnpm typecheck` — PASS
2. `pnpm test -- --run` — ALL existing + new frontend unit/component tests PASS (including Team WR panel, Bench swap team-WR delta, 5v5 Matchup panel, Decision cards)
3. `cd src-tauri && cargo test` — ALL existing + new Rust tests PASS:
   - `comp.rs` tests: 5 high-WR ADCs drops dramatically below naive avg & recommends bench Tank swap (+5pp+); 5 Tanks zero-DPS recommends bench Carry swap (+5pp+); 5v5 matchup strict antisymmetry (`P(A,E) + P(E,A) == 100.0`); Armor-tank vs Mono-AD counter swing; Tank-shredder vs Multi-Tank swing; Loading Screen `teamOne`/`teamTwo` parser.
   - Research fact-check tests: `1195` Giant Slayer size-tier scoring (no `-14` on medium 0-tank comps, `+12` on large/giant, `-6` on small yordles); `123430` Rite of Ruin kept `ApBurst` on mages (zero mage IE!) AND promoted to `Crit` for Yasuo/Yone in Mayhem 2400 with doubled `50%` crit tracking; Ashe `ult_haste` excludes `4005` Imperial Mandate; Mayhem 2400 summoner spell builder NEVER emits Exhaust (`3`); `audit.rs` 173×244 = **42,212** simulations ALL PASS; Decision cards generated accurately.
4. `pnpm verify:offmeta` (81/81) & `pnpm verify:combos` (122/122) — PASS
5. `cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings` — PASS
6. `pnpm build` — PASS
7. Windows x64 cross-compile (`cargo tauri build --target x86_64-pc-windows-msvc --bundles nsis` with UTF-8 env & Homebrew LLVM/Rustup PATH), assemble `dist-windows/RiftZero_2.7.0_x64-setup.exe`, `dist-windows/RiftZero-v2.7.0-Windows-x64.zip`, `dist-windows/riftzero.exe`, `dist-windows/SHA256SUMS.txt` (verify PE32+ x64, ZIP integrity, NSIS payload extraction, SHA-256, zero emoji in `src/`, zero local path/secret leaks).
