# RiftZero v2.2 — Quantitative Cross-Champion Skill Combo, Timing & Bench Optimizer Spec

Upgrade `riftzero-v2` to **v2.2.0** by adding a **Wiki-verified, quantitatively calculated Cross-Champion Skill Combo, Cast-Order & Timing Window Engine** that powers BOTH **ARAM Champ Select Bench Optimization** and **In-Game Teamfight Execution Timelines**.

> **Preservation Rules**:
> - Keep ALL v2.0.0 + Grok 4.7 P0/P1/P2 fixes + v2.1.0 Playstyle & Counterfactual Route Engine intact!
> - Keep the authentic **League of Legends Hextech** UI aesthetic (deep `#010A13`/`#091428`, matte gold `#C8AA6E`/`#785A28`, crisp `1px` frames, tabular monospace numbers, ZERO emojis, ZERO rounded-2xl AI-slop, no raw augment winrate % in UI).
> - Never add unverified/outdated LoL myths — EVERY single mechanic & timing constant must be grounded in Riot's official `wiki.leagueoflegends.com` spell templates!

---

## 1. Quantitative Timing Physics & Combo Engine (`src-tauri/src/combos.rs`)

Create a pure, deterministic, thoroughly unit-tested Rust module `src-tauri/src/combos.rs`.

### A. Explicit Spell Timing Math (Not Static Strings!)
Model key combo abilities with Wiki-verified numeric timing constants (`cast_s`, `delay_s`, `duration_s`, `leash_units`):
- `Malphite R`: `cast=0.0, delay=0.0, cc=1.50` (airborne)
- `Yasuo R`: `cast=0.0, delay=0.0, cc=1.00` (airborne extension)
- `Orianna E`: `cast=0.0, speed=1850, leash=1225`
- `Orianna R`: `cast=0.50, delay=0.0, cc=0.75` (`Effect at cast time end` — still fires at carrier destination even if carrier leaves `1225` AFTER R is pressed!)
- `Bard R`: `cast=0.50, travel=0.65..1.80, stasis=2.50` (cannot be cleansed)
- `Caitlyn W`: `cast=0.25, arm=1.00` (`total_lead=1.25s`), `root=1.50`
- `Jinx E`: `cast=0.0, land=0.40, arm=0.50` (`total_lead=0.90s`), `root=1.50`
- `Veigar E`: `cast=0.25, delay=0.50` (`total_lead=0.75s`), `cage=3.00`
- `Lux R`: `cast=1.00, delay=0.0` (`total_lead=1.00s`)
- `Fiddlesticks R`: `cast=0.0, channel=1.50` (`total_lead=1.50s`), `duration=5.00`
- `Miss Fortune R`: `cast=0.001, channel=3.00`
- `Taric R`: `cast=0.25, delay=2.50` (`total_lead=2.75s`), `invuln=2.50`
- `Zoe E`: `cast=0.25, drowsy=1.40, sleep=2.25` (non-persistent direct damage wakes; DoTs do NOT wake; interacts with player-created terrain!)
- `Seraphine E`: `cast=0.25, speed=1200, cc=1.10..1.50` (evaluates AFTER simultaneous ally CC!)
- `Cassiopeia E`: `cast=0.125, cd=0.75` (empowered by allied Teemo E/R, Singed Q, Twitch Passive!)
- `Kalista R`: `cast=0.0, hold=4.0, knockup=1.00..2.00` (melee Oathsworn lands at melee base AA range!)
- `Neeko R`: `windup=1.25, knockup=0.60, stun=0.75`
- `Amumu R`: `cast=0.25, stun=1.50`
- `Alistar Q`: `cast=0.25, knockup=1.00`
- `Diana R`: `cast=0.25, pull=1.00, detonate=1.00`
- `Ornn R2`: `knockup=1.00`
- `Wukong R`: `knockup=0.60` (×2 casts)
- `Braum R`: `cast=0.50, knockup=1.00..2.00`
- `Nautilus R`: `knockup=1.00, stun=1.00..2.00`
- `Jarvan IV R`: `cage=3.50`, `EQ knockup=0.75`
- `Samira Passive`: `knockup_ext=0.50` (triggers on ANY ally immobilize, enabling 3-champion `Immobilizer → Samira → Yasuo R` bridge!)
- `Lucian R`: `channel=3.00` (verified Wiki exception: Tahm Kench R Devour does NOT interrupt Lucian R!)
- `Nunu R`: `channel=3.00` (verified Wiki: Tahm Kench R CANNOT devour channeling Nunu!)
- `Renata W`: `buff=5.00` / `Zilean R`: `buff=5.00, revive=3.00` (verified Wiki: both take priority over resurrection — warn NOT to overlap!)

Implement quantitative solver functions (with unit tests!):
1. **`solve_chain_cc(setup_cc_s, followup_lead_s, followup_cc_s, safety_margin_s)`**:
   - `optimal_offset_s = (setup_cc_s - followup_lead_s - safety_margin_s).max(0.0)`
   - `effective_cc_s = setup_cc_s + followup_cc_s - safety_margin_s`
   - `gain_vs_mash_s = effective_cc_s - setup_cc_s.max(followup_cc_s)`
   - Example verified outputs:
     - `Malphite R (1.50s) → Yasuo R (0.0s lead, 1.00s cc, 0.15s margin)`: `optimal_offset_s = 1.35s`, `effective_cc_s = 2.35s`, `gain_vs_mash_s = +0.85s`!
     - `Bard R (2.50s) → Caitlyn W (1.25s lead, 1.50s root, 0.05s margin)`: `optimal_offset_s = 1.20s` (safe window `+1.20s ~ +1.85s`), `effective_cc_s = 3.95s`!
     - `Bard R (2.50s) → Jinx E (0.90s lead, 1.50s root, 0.05s margin)`: `optimal_offset_s = 1.55s` (`+1.55s ~ +2.10s`), `effective_cc_s = 3.95s`!
     - `Bard R (2.50s) → Lux R (1.00s lead)`: `optimal_offset_s = 1.45s`!
     - `Bard R (2.50s) → Fiddlesticks R (1.50s lead)`: `optimal_offset_s = 0.95s`!
2. **`solve_channel_coverage(lockdown_s, channel_s)`**:
   - `coverage_pct = ((lockdown_s / channel_s) * 100.0).clamp(0.0, 100.0)`
   - Example: `Amumu R (1.50s) → MF R (3.00s)` = `50%` guaranteed channel; `Jarvan R (3.50s) → MF R (3.00s)` = `100%` zone lock!
3. **`solve_precast_lead(delay_s, engage_travel_s)`**:
   - Computes exact pre-cast lead time (e.g. `Taric R 2.75s delay` vs `1.25s` dive commit → pre-cast **`-1.50s`** before impact; `Orianna R 0.50s delay` → pre-cast **`-0.25s`** before carrier lands inside `1225` leash!).

### B. Verified Cross-Champion Combo Catalog (~45+ Rules across 14 Families + 5 Anti-Synergy Families)
Cover ALL verified KR ARAM mechanical families (keyed by official Riot Champion IDs so it is 100% locale-independent!):
1. **Knockup → Yasuo R** (Tier-1 AoE reliable knockups: Malphite `54`, Diana `131`, Alistar `12`, Orianna `61`, Wukong `62`, Ornn `516`, Braum `201`, Nautilus `111`, Kalista `429`, Cho'Gath `31`, Zac `154`, Gragas `79`, Janna `40`, Jarvan IV `59`, Lee Sin `64`, Neeko `518`, Blitzcrank `53`, Rakan `497`, Sion `14`, Galio `3`, Yone `777`, Vi `254`, Xin Zhao `5`, Zyra `143`, Azir `268`, Nami `267`, Swain `50`, Rell `526`, K'Sante `897`; PLUS micro-terrain knockups flagged `0.25s 極短窗口` with lower reliability `0.45`: Trundle `48`, Anivia `34`, Taliyah `163`)
2. **Immobilize → Samira (`360`) Passive (`+0.5s` knockup)** — AND **3-Champion Bridge (`Immobilizer → Samira → Yasuo R`)**!
3. **Orianna (`61`) Ball Delivery (`오리볼`, E `1225` leash → R `0.50s` cast)** with reliable divers (`54, 131, 59, 56, 107, 154, 12, 62, 120, 32, 89, 254, 64, 98, 3, 157, 164, 84, 91, 80`) — noting `E` must attach BEFORE any untargetability!
4. **Shared Poison → Cassiopeia (`69`) E (`0.125s`)**: Teemo (`17`), Singed (`27`), Twitch (`29`) — verified works!
5. **Seraphine (`147`) E (`0.25s`) Upgrade**: Ally Slows (`22, 75, 48, 27, 63, 143, 26, 43, 96, 21, 34, 68, 90, 50`) → Root; Ally Hard CC/Ground (`99, 25, 69, 27, 32, 518, 143, 89, 111, 45`) → Stun!
6. **Bard (`432`) R (`2.50s` Stasis) Timed Wombo**: Caitlyn (`51`), Jinx (`222`), Veigar (`45`), Lux (`99`), Fiddlesticks (`9`), Miss Fortune (`21`), Rumble (`68`), Orianna (`61`), Brand (`63`), Ziggs (`115`), Gangplank (`41`) — each with its OWN computed cast offset!
7. **Taric (`44`) W+R (`2.75s` lead → `2.50s` Invuln) + Divers**: Master Yi (`11`), Samira (`360`), Katarina (`55`), Diana (`131`), Nilah (`895`), Yasuo (`157`), Yone (`777`), Jax (`24`), Bel'Veth (`200`), Briar (`233`), Olaf (`2`), Tryndamere (`23`), Irelia (`39`), Kennen (`85`), Swain (`50`)
8. **Player-Created Terrain (`34, 59, 48, 83, 163`) + Wall-Slam / Extend**: Vayne (`67`), Poppy (`78`), Ornn (`516`), Bard (`432`), Zoe (`142`), and Qiyana (`246`, explicitly noting artificial wall must touch bridge wall!)
9. **Kalista (`429`) R (`1.0–2.0s` knockup) + Melee AoE Engage**: Amumu (`32`), Alistar (`12`), Neeko (`518`), Kennen (`85`), Malphite (`54`), Leona (`89`), Nautilus (`111`), Rell (`526`), Galio (`3`), Taric (`44`), Braum (`201`), Rakan (`497`)
10. **Tahm Kench (`223`) R + Lucian (`236`) R (`3.0s`)** — verified Wiki exception works!
11. **Zoe (`142`) E (`1.40s` Drowsy + `2.25s` Sleep) + High Single-Hit Nuke**: Nidalee (`76`), Jayce (`126`), Caitlyn (`51`), Jhin (`202`), Lux (`99`), Varus (`110`), Ezreal (`81`), Xerath (`101`), Kai'Sa (`145`) — noting DoTs do NOT wake sleep!
12. **Braum (`201`) Passive (`4-hit` Stun) + Rapid Multi-Hit**: Lucian (`236`), Ashe (`22`), Twitch (`29`), Tristana (`18`), Ezreal (`81`), Master Yi (`11`), Kai'Sa (`145`), Urgot (`6`), Akshan (`166`), Bel'Veth (`200`)
13. **Cage / AoE Lockdown → Channel/Zone Melt**: (`59, 32, 89, 45, 526, 518, 888, 85`) → (`21, 68, 63, 9, 161, 115, 41, 112, 61, 55, 360, 29`) with computed `coveragePct`!
14. **Hypercarry Enabler / Save Chains**: Lulu (`117`), Milio (`902`), Renata (`888`), Zilean (`26`), Karma (`43`), Janna (`40`), Soraka (`16`), Yuumi (`350`) + Hypercarries (`96, 222, 29, 67, 523, 221, 10, 11, 122, 120, 75`)
15. **Hook/Pick → Trap Lockdown**: Blitzcrank (`53`), Thresh (`412`), Nautilus (`111`), Pyke (`555`) → Caitlyn (`51`), Jinx (`222`), Morgana (`25`), Lux (`99`), Veigar (`45`)
16. **Verified Mechanical Anti-Synergies (防雷提醒 + Score Deduction)**:
    - `Bard (432)` + Instant AoE Dive Burst (`54, 32, 61, 30, 55, 85`) → warn never to stasis targets allies just committed ult onto (`-4`)
    - `Renata (888)` + `Zilean (26)` → warn NOT to stack W & R simultaneously (`-3`)
    - `Tahm Kench (223)` + `Nunu (20)` → explicit Wiki myth-bust: Devour CANNOT swallow channeling Nunu R! (`-2`)
    - `Zoe (142)` + Rapid Low-Damage AA/Tick Spammers (`22, 222, 236, 29`) → warn not to auto-wake sleep before big burst (while reminding DoT doesn't wake!) (`-2`)
    - Knockback Displacers (`79 Gragas / 40 Janna / 18 Tristana / 78 Poppy / 64 Lee Sin`) + Stationary Zone Ults (`9 Fiddlesticks / 21 MF / 68 Rumble / 85 Kennen / 32 Amumu`) → warn not to knock enemies OUT of ally AoE zone (`-3`)

### C. Quantitative 5-Man Teamfight Timeline & Bench Optimizer
Implement `analyze_team(db, mode, my_id, team_ids, bench_ids)` (exposed via Tauri command `team_plan`):
1. **Optimal Teamfight Timeline (`timeline`)** for the active 5-man team `[my_id, ...team_ids]`:
   - Evaluates all active 2-man and 3-man combos, selects the highest-value non-conflicting engage chain (up to 4 steps), and outputs an ordered execution sequence with computed timestamps:
     ```json
     "timeline": {
       "headline": "墨菲特 R → 奧莉安娜 R → 亞索 R（連控 2.85s）",
       "totalCcS": 2.85,
       "gainS": 1.35,
       "steps": [
         { "at": "T-0.20s", "champId": 61, "skill": "E 附身", "note": "先掛球予墨菲特（牽引 1225）" },
         { "at": "T+0.00s", "champId": 54, "skill": "R 進場", "note": "擊飛 1.50s 鎖定後排" },
         { "at": "T+0.00s", "champId": 61, "skill": "R 衝擊波", "note": "0.50s 延遲落地聚怪" },
         { "at": "T+1.35s", "champId": 157, "skill": "R 狂風絕息斬", "note": "卡最後 0.15s 接大，延長擊飛 +0.85s" }
       ]
     }
     ```
2. **Quantitative Bench Optimizer (`benchRanking`)**:
   - Evaluates EVERY candidate `c` in `[my_id, ...bench_ids]` inside hypothetical 5-man team `[c, ...team_ids]`:
     - `baseScore`: mode winrate (`(wr - 0.50) * 160`) + tier bonus + ARAM balance adjustment (`dmg_dealt - dmg_taken`)
     - `compScore`: rewards filling missing Frontline (`+9`), AP/AD balance (`+7`), Hard Engage (`+5`), Poke/Heal (`+3`); penalizes 4+ single-damage-type (`-6`)
     - `comboScore`: diminishing-return sum of unlocked mechanical combos (`weight_i * reliability_i * [1.0, 0.55, 0.25, 0.10][rank]`, capped cleanly at `+22` so combo synergy is impactful without drowning out a 42% WR trap!)
     - `antiPenalty`: sum of mechanical anti-synergies (capped at `-10`)
     - `totalScore = (50.0 + baseScore + compScore + comboScore - antiPenalty).clamp(0.0, 100.0)`
     - Includes explicit `deltaVsCurrent`, `breakdown` (`{ base, comp, combo, anti }`), `combos` (top 2 unlocked mechanical combos with timing), and `warnings`!
   - Marks `bestId` (highest `totalScore`) and `shouldSwap = bestId != my_id && deltaVsCurrent >= 3.0`!

---

## 2. Automated Riot Wiki Verification Script (`scripts/verify-combos.mjs`)

Add `scripts/verify-combos.mjs` and `"verify:combos": "node scripts/verify-combos.mjs"` to `package.json`:
- Fetches live `https://wiki.leagueoflegends.com/en-us/Template:Data_*?action=raw` for core anchor abilities (`Orianna R`, `Bard R`, `Taric R`, `Caitlyn W`, `Jinx E`, `Veigar E`, `Lux R`, `Fiddlesticks R`, `Zoe E`, `Cassiopeia E`, `Tahm Kench R`, `Lucian R`, `Seraphine E`, `Neeko R`, `Samira Passive`).
- Verifies our key numeric constants & interaction flags match the live Wiki templates and prints a crisp PASS/DRIFT verification report (exiting non-zero on drift). Run it once during verification!

---

## 3. Clean LoL Hextech Frontend Integration (`src/`)

1. **Upgraded Bench Advisor (`src/work.tsx`)**:
   - Calls `invoke("team_plan", { p: { mode, myId, team, bench } })` (debounced / reactive to `game.id`, `game.team`, `game.bench`, `activeMode`).
   - Displays the calculated `totalScore`, exact score delta (`+12 聯動` / `+8 補前排` / `成隊最優`), and crisp mechanical combo badges on each bench card (e.g., `墨菲特 R → 亞索 R · T+1.35s · 連控 2.35s`)!
2. **Team Skill Combo & Timing Panel (`src/work.tsx` + `src/visuals.tsx`)**:
   - Shown cleanly in **Champ Select** AND **Live Match** (so players can review exact cast order & timing windows before the first teamfight and during respawns!).
   - Displays:
     - **Optimal Teamfight Timeline (`最優連招時間軸`)**: horizontal/stacked crisp `T-0.20s` → `T+0.00s` → `T+1.35s` step strip with `28px` square champion portraits, skill key badge, exact timing note, and computed `連控 X.XXs (+X.XXs)` / `覆蓋 XX%` tabular mono metric!
     - **Active Mechanical Pairs (`隊伍技能聯動`)**: top verified pairs with cast order, exact timing window, reliability badge (`穩定` / `高難度 0.25s`), and `Wiki 已覆核` micro-tag.
     - **Anti-Synergy Warnings (`反配合防雷`)**: crisp crimson/amber bordered alert row when a mechanical conflict exists (e.g., Bard R vs Malphite R, Renata W vs Zilean R, Tahm R vs Nunu R myth).
3. **Enhanced Demo Mode (`src/domain.ts`)**:
   - Upgrade `selectDemo` so Demo Mode showcases the full v2.2 combo optimizer right out of the box (e.g., ally team includes **墨菲特 54 + 奧莉安娜 61 + 提摩 17 + 巴德 432** while player holds **吉茵珂絲 222** and bench offers **亞索 157**, **卡西奧佩婭 69**, **凱特琳 51**, **貪啃奇 223** — instantly demonstrating Knockup/Ball Delivery 3-man timeline, Shared Poison, Bard+Caitlyn Trap timing, AND Bard+Malphite anti-synergy warning!).
   - Ensure `snapshot.json` includes any newly featured demo champions cleanly if needed (all 173 champions are already in `snapshot.json`'s `db.champ`!).

---

## 4. Mandatory Verification & Windows Packaging

1. Bump version cleanly to **`2.2.0`** in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `README.md`, `README_WINDOWS.txt` (and `scripts/package-windows.sh` dynamically reads version or updates to `2.2.0`!).
2. Comprehensive unit tests:
   - Rust tests in `src-tauri/src/combos.rs`: verify `solve_chain_cc` math (`Malphite→Yasuo 1.35s / 2.35s / +0.85s`, `Bard→Caitlyn 1.20s / 3.95s`, `Bard→Jinx 1.55s`, `Bard→Lux 1.45s`, `Bard→Fiddle 0.95s`), 3-man bridge (`Morgana→Samira→Yasuo`), Orianna+Malphite+Yasuo timeline ordering, Cassiopeia+Teemo/Singed/Twitch poison, Tahm+Lucian positive vs Tahm+Nunu anti-myth, Renata+Zilean anti-synergy, diminishing returns cap, and bench optimizer ranking!
   - Frontend tests in `src/domain.test.ts` & `src/views.test.tsx` covering the new Team Combo Timeline & Bench Combo badges.
3. Run live `pnpm verify:combos` against `wiki.leagueoflegends.com` and confirm all timing assertions pass!
4. Run ALL build & quality gates with UTF-8 locale:
   - `pnpm typecheck`
   - `pnpm test -- --run`
   - `pnpm build`
   - `(cd src-tauri && cargo test && cargo clippy --all-targets -- -D warnings)`
   - Clean Windows x64 cross-compile + NSIS + Portable ZIP (`dist-windows/RiftZero_2.2.0_x64-setup.exe`, `dist-windows/RiftZero-v2.2.0-Windows-x64.zip`, `dist-windows/riftzero.exe`, `dist-windows/SHA256SUMS.txt`)!
5. Keep zero local absolute paths in `FILES.txt` or docs (since `Kinfxhk/riftzero` is now a PUBLIC repo!).
