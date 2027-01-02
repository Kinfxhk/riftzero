# RiftZero v2.10.0 Specification — Full 244-Augment Coverage, Haste-vs-DPS Guardrails & Weird-Mechanic Build Pivots

## Goal

Achieve **100% explicit semantic coverage across all 244 ARAM: Mayhem (KIWI) augments** — fixing 4 verified calculation bugs, adding 16 data-verified Attack Speed & Weird-Mechanic build pivots / EXODIA synergies / trap warnings, integrating full **81 off-meta build compatibility**, and adding a mathematically & empirically grounded **Ability Haste Diminishing-Return ("空有 CD 冇力") Guardrail** across both card scoring and item planning.

---

## 1. Four Verified Bugs to Fix Immediately

1. **`uncaps()` (`src-tauri/src/advisor.rs`)**:
   - Currently only checks `"getexcited" | "criticalrhythm"`.
   - **Fix**: Include `"symphonyofwar"` (`1079`, `dv.ASCap == 10`) AND dynamically check `a["mech"]["dv"]["ASCap"].as_f64().is_some_and(|v| v > 2.5)`.
2. **`crit()` (`src-tauri/src/advisor.rs`)**:
   - Currently hardcodes `"doubletap" => return 0.` and misses `3123` (`jeweledbracelet`) and `1415` (`twinfire` — Riot typo'd `"CrtiChance": 0.25` in `kiwi.bin.json`).
   - **Fix**:
     - `"doubletap"` (`2010`): `0.25` (verified Wiki: *"Additionally, gain 25% critical strike chance."*).
     - `"jeweledbracelet"` (`3123`): `0.25` (verified Wiki: *"Additionally, gain 25% critical strike chance."*).
     - `"twinfire"` (`1415`): `0.25` AND read `dv["CrtiChance"]` fallback in `crit()`.
3. **`backtobasics` (`1004`) in `planner.rs` & `advisor.rs`**:
   - Currently only excludes/replaces `3118` (惡意).
   - **Fix**: Also exclude **`6696` (公理弧刃)** and **`3073` (實驗性海克斯板甲)** when `backtobasics` is active!
   - In `advisor.rs`: Flag `conflict = Some("禁用大絕衝突")` + strong penalty (`-22`) when active style is `UltHaste` OR champion is heavily ult-reliant (`36, 17, 23, 30, 54, 32, 85, 9, 360, 10, 44, 203, 26, 888, 518, 55`).
4. **Cross-Class Build Pivots for `etherealweapon` (`1029`) & `vulnerability` (`1092`)**:
   - Currently only affect already-`Onhit` or already-`Crit` styles. Upgrade to pivot AP/Bruiser/Tank builds cleanly (see Section 3).

---

## 2. Ability Haste Diminishing-Return ("空有 CD 冇力") Guardrail

Mathematical basis: $\Delta\text{DPS}/\text{DPS}_0 = \Delta\text{AH}/(100 + \text{AH}_0)$, bounded by cast-time floors, resource walls, and burst-window opportunity cost. Live Patch `16.24` ARAMGG data proves 75%–95% of champions lose WR on pure-CD augments (`土司系列 -2.7 to -3.2pp`, `老練狙擊手 -3.2pp`, `終極革新 -4.0pp`, `循環利用 -1.0pp`), with clear positive gains concentrated on **Utility/Shield/CC/Trap Enchanters & Controllers** (`薩科/卡瑪/米里歐/索娜/珍娜/瑟雷西/極靈/銳空/埃爾文`) and specific kit outliers (`艾希+大法師 +17.6pp`, `姬亞娜+輸出超負荷 +11.7pp`, `卡爾瑟斯/凱能/蠻王+終極革新`).

### Implementation Rules:
1. **Compute `aug_haste` on `Context` (`advisor.rs`)**:
   - Estimate total effective Ability Haste already provided by picked augments:
     - `recursion`: `60.`, `infiniterecursion`: `75.`, `backtobasics`: `70.`, `eureka`: `(ap * 0.30).max(40.)`, `purist_caster`: `50.`, `specializedrecursion`: `60.`, `breadandbutter | breadandjam | breadandcheese`: `50.`, `dashing`: `45.`, `ultimateawakening`: `40.`, `archmage | overloaded`: `45.`, `skilledsniper`: `40.`, `ultimaterecursion`: `25.`, `withhaste`: `0.` (MS converter).
2. **Identify Haste-Priority Archetypes vs Damage-Carry Archetypes**:
   - `haste_utility(champ, style)` = `matches!(style, Enchanter | Tank | UltHaste)` OR champion ID in utility/CC/trap controllers `[35, 26, 412, 43, 37, 902, 40, 427, 497, 267, 16, 117, 25, 147, 888, 432, 3, 57, 111, 89, 12, 53, 526, 44, 201, 72]`.
   - Known broken exceptions (never penalize!): `(22, "archmage")`, `(246, "overloaded")`, `(30 | 23 | 85 | 54, "ultimaterevolution")`, `(21, "skilledsniper")`, `(35 | 45 | 103 | 1, "eureka")`.
3. **Card Scoring Guardrail (`advisor.rs`)**:
   - When offering a pure-CD augment (`recursion, infiniterecursion, eureka, breadandbutter, breadandjam, breadandcheese, dashing, ultimateawakening, ultimaterevolution, ultimaterecursion, archmage, overloaded, skilledsniper, specializedrecursion`) to a non-utility Damage Carry:
     - If `self.picks` does NOT contain `"onehitwonder"` (`3060`) or `"infernalconduit"` (`1045`) or `"withhaste"` (`1098`):
       - If `self.aug_haste >= 60.`: apply diminishing-return penalty (`-12.` if `< 110.`, `-16.` if `>= 110.`) and push note **`"加速邊際遞減 · 缺乘算增傷，易變空有CD冇力"`**.
       - Else if `matches!(style, Crit | Onhit)` and not a verified exception: apply `-10.` and push note **`"普攻輸出缺增傷 · 純減CD效益偏低"`**.
4. **Build Planner Haste-vs-Damage Optimization (`planner.rs`)**:
   - Expose `aug_haste` on `Context` (and pass to `planner.rs`).
   - When `c.aug_haste >= 60.` AND `!has("onehitwonder")`:
     - On `ApBurst | ApBurn`: prefer **`3020` 法穿鞋** over `3158` CD鞋 (swap to front of `boots`), prioritize **`3089 死帽` / `4645 黯影之炎`** (priority 2–3), and add build note **`"海克斯已提供高技能加速 · 裝備改堆直傷與穿透"`** + a dedicated **`Decision` card (`kind: "breakpoint"`, `title: "加速邊際效益"`)** explaining why stacking more AH items yields diminishing DPS vs multiplicative damage!
     - On `Crit | Lethality`: avoid `3158` CD鞋 in favor of offensive boots and emit the same `"加速邊際效益"` decision card.
   - Conversely, when `has("onehitwonder")` (`3060`):
     - Keep/prioritize **`3158` CD鞋** + Max-AH items (`2503 / 3118 / 4628` for AP; `3161 / 3071 / 6696` for AD), emit note **`"一片歌手 · 每10加速+7.5%傷，極致堆技能加速"`** + decision card explaining that `一片歌手` turns AH into multiplicative damage!

---

## 3. Complete 244-Augment Coverage Module (`src-tauri/src/advisor/augments.rs`)

Create a clean, dedicated module `src-tauri/src/advisor/augments.rs` defining a semantic classification enum `AugmentClass` covering **EVERY SINGLE ONE of the 244 augments** in `snapshot.json` (enforced by a mandatory Rust unit test `all_244_augments_classified`!).

### 3.1 Attack Speed & Conversion Rules (100% Wiki + Patch 16.24 Verified)

| Augment | Key / ID | Scoring, Synergy & Conflict Rules | Build Pivot (`planner.rs`) |
| --- | --- | --- | --- |
| **戰爭交響曲** | `symphonyofwar` (`1079`) | Uncaps AS (`ASCap=10`), boosts AS/Bruiser/Melee fighters (`23, 254, 895, 164, 2`) | Unlock full high-AS scaling (`3032/3153/3124`) without 2.5 cap suppression |
| **狂暴一擊** | `bigshot` (`3018`) | Converts **75% total AS → Crit Dmg** (`0.67%` per `1%` AS). Boosts spell-crit/double-shot (`236, 41, 166, 901`, `+8`, `"技能／雙槍暴擊 · 吃滿暴傷轉換"`); warns normal AS carries (`110, 22, 23, 96, 67, 429`, `-14`, `"沒收75%攻速 · 僅適合技能暴擊／雙槍"`) | Pivot to Crit + High-AS (`3031 無盡`, `3032 雲陶 / 6676 蒐集者 / 3094 火炮`, `3006 攻速鞋`) |
| **搔癢怪獸** | `ticklemonster` (`3058`) | Converts **100% bonus AD → AS** (`1.75%`/AD). **Empirical trap across AD/Crit/Bruiser** (`-18`, `conflict: Some("沒收全部額外物攻")` on Crit/Lethality/Bruiser & `157, 777, 233, 39, 119, 202`) | If already picked: strip pure AD-scaling traps & pivot strictly to **Pure On-Hit** (`3153 殞落, 3091 智慧末刃, 3124 鬼索, 3115 納什`) |
| **純粹 - 法師** | `purist_caster` (`2018`) | Converts **100% bonus AS → 0.65 AH** + 10% CDR. **Hard conflict** (`-22`, `conflict: Some("沒收全部攻速")`) on `Crit / Onhit` & `887, 164, 268, 10, 11, 200`; boosts casters/enchanters/`UltHaste` (`35, 126, 37, 22` UltHaste, `40`). **EXODIA synergy** (`+12`) with `1022 手腳麻利`, `3085 活力流轉`, `3060 一片歌手` | On AP/Hybrid casters: boost **`3115 納什之牙`** (`+47.5 AH`!) + note `"純粹法師 · 攻速全轉技能加速"` |
| **三度傷害** | `thirdtimestheharm` (`3016`) | **Melee 6% vs Ranged 3% Max HP True Dmg** (doubles to 6% if holding `1134 拔劍吧`!). Boosts melee/multi-hit on-hit (`55, 5, 19, 11, 200, 106, 83`, `+10`, `"近戰 6% 最大生命真傷"`); warns pure slow-AA ranged (`104, 119, 202`, `-12`, `"遠程減半為 3% · 僅高頻命中佳"`) | Schedule **`3124 鬼索`** (doubles 3-hit cadence!) + `3153 殞落 / 3091 智慧末刃` |
| **雙刀流 / 颱風 / 雙重命中** | `dualwield` (`1225`), `typhoon` (`1087`), `doubletap` (`2010`) | Full on-hit + crit synergy (`2010` gives `+25%` crit!). **EXODIA synergy** (`+14`) with `1058 祕術拳擊` & `3016 三度傷害` | On `Onhit / Crit` (or bruisers `19, 240, 233, 200, 23, 2`): schedule `3153 殞落 / 3124 鬼索 / 6672 海妖` |
| **輕舞飛揚** | `tapdancer` (`1081`) | MS→AS infinite stack; synergy (`+10`) with `1026 別眨眼` (`dontblink`) & `1098 腳程加速` (`withhaste`) | Note MS/AS synergy |

### 3.2 Weird / Stat-Conversion / Game-Warping Rules (Including 81 Off-Meta Support)

| Augment | Key / ID | Scoring, Synergy & Conflict Rules | Build Pivot (`planner.rs`) |
| --- | --- | --- | --- |
| **祕術拳擊** | `mysticpunch` (`1058`) | On-hit `-1.25s` basic CD. Boosts melee on-hit/spell-weavers (`106, 114, 777, 157, 120, 11, 24, 5, 19, 200, 39, 77`, `+12`, `"命中縮短基礎CD 1.25s"`). **EXODIA synergy** (`+14`) with `1225, 2010, 1029, 1087` | Schedule **`3124 鬼索`** (double CD refund!) + `3153 殞落 / 3115 納什 / 3091 智慧末刃` (respecting Crit Yasuo/Yone `3153 + 123430/3031`) |
| **幻影武器** | `etherealweapon` (`1029`) | Spells apply on-hit (`1s` CD). Boosts DoT/multi-spell/hybrid (`17, 234, 55, 10, 805, 105, 4, 245, 131, 63, 876`, `+10`, `"技能觸發命中效果"`). EXODIA with `1058 祕術拳擊` & `3016 三度傷害` | **Cross-class pivot**: AP/Hybrid → **`3115 納什 + 3100 巫妖`**; AD/Bruiser → **`3153 殞落 + 3078 三相`**; Tank / `heartsteel_tank` → **`3084 心之鋼 + 3748 泰坦九頭蛇`** |
| **射手法師** | `marksmage` (`1129`) | Autos `+75% AP` physical dmg. Boosts AP-AA & off-meta AP (`268, 10, 517, 432, 887, 17, 4, 518, 85, 131, 145, 29, 110`, `+10`, `"普攻附 75% AP 物傷"`). Synergy with AS cards (`1022, 1081, 1225`) | On AP/Hybrid: schedule **`3115 納什 + 3100 巫妖 + 3089 死帽`** |
| **雙修大師** | `masterofduality` (`1054`) | AA→AP, Spell→AD. Boosts hybrid weavers (`5, 804, 10, 106, 24, 145, 55, 81, 42, 110, 29, 77, 102`, `+10`, `"普攻疊AP · 技能疊AD"`) | Schedule **`3115 納什 / 3124 鬼索 / 3146 科技槍 / 3089 死帽`** (when legal & compatible) |
| **沒有魔力也沒問題** | `nomananoproblem` (`3059`) | `10 道具魔力 → 1 AP + 15% 總AP`. Boosts AP/Enchanter/off-meta AP (`432, 35, 9, 876, 13, 38, 103`, `+8`, `"道具魔力直轉 AP +15% 總魔攻"`) | Schedule **High-Mana AP**: **`3003 大天使 (+100 AP!)`**, `2503 黑火 / 6655 盧登`, `6657 時光`, `3089 死帽` (works on manaless AP champs too!) |
| **溺者贈禮** | `giftofthedrowned` (`3063`) | **Removes ALL bonus HP** (`100 HP → 5 Lethality`). **HARD CONFLICT** (`-24`, `conflict: Some("沒收額外生命 · 坦克禁用")`) on `Tank` / `Bruiser` / `heartsteel_tank` / HP augments (`3084, 1041, 1353, 1152`) & `36, 412, 102, 516, 14, 31`. Positive note on Lethality/Crit burst (`29, 895, 23, 119, 166`) | Never schedule `3084/3083`; on Lethality/Assassin add note `"額外生命轉物理致命 · 可搭夜色緣界"` |
| **藍色屏障** | `bluebarrier` (`3051`) | Mana spent → up to 800 stacking shield. Boosts high-mana spenders (`246, 38, 44, 120, 13, 34, 96, 69`, `+10`, `"高耗魔換 800 疊層護盾"`). **EXODIA synergy** (`+16`) with `1311 溢流` (`overflow`)! | Schedule Mana anchors (`3003 大天使 / 3119 凜冬 / 3004 魔劍 / 3110 冰心`) |
| **死亡循環** | `circleofdeath` (`1015`) | Heal/Regen → 70% magic dmg. Boosts self-heal tanks/bruisers & healers (`421, 36, 154, 19, 50, 266, 8, 57, 16, 37, 267`, `+12`, `"治療 70% 轉魔傷"`) | Tank/Bruiser: **`3083 好戰者 + 3065 振奮 + 2502 無盡絕望`**; Enchanter: **`6617 月石 + 6621 黎明核心`** |
| **蛋白飲** | `proteinshake` (`1324`) | +35% H&S per 100 bonus resists (+25% base). Boosts resist-healing hybrids (`235, 44, 432, 497, 12, 223, 72, 19, 57, 154, 106, 77`, `+10`, `"雙防直轉高倍率治護"`); warns zero-resist mages (`99, 61, 350`, `-10`, `"缺雙防裝 · 效益偏低"`) | Schedule **`6665 賈修 + 3110 冰心 + 3065 振奮 + 3190 日輪`** |
| **一片歌手** | `onehitwonder` (`3060`) | 100 AH → +75% dmg on designated skill, disables CDR on it. Boosts burst pokers (`246, 126, 26, 163, 266`, `+10`); warns AA/low-nuke (`23, 223, 498`, `-12`). **EXODIA synergy** (`+12`) with `2018, 1030, 1068, 1388, 1103, 1150, 1151` | Max-AH build pivot + dedicated decision card (see Section 2) |
| **見縫插針 ＆ 大師鑄造** | `vulnerability` (`1092`), `forgedbythemaster` (`2127`) | Cross-synergy EXODIA (`+12`) with each other & `1045 煉獄使者 / 1036 煽風點火`. `1092` boosts `236, 41, 63, 876, 17, 90, 143`; `2127` boosts `33, 55, 497, 89, 154` | `1092` on `ApBurn/ApBurst` schedules `4645 黯影 + 6653 蘭德里 / 2503 黑火`; on `Tank` schedules `3068 / 6664`. `2127` notes `+45% 道具與海克斯傷害` |
| **寶石手鍊** | `jeweledbracelet` (`3123`) | Ult can crit (+25% crit!). Boosts `UltHaste` off-meta builds & big-R nukers (`30, 54, 21, 99, 518, 85, 9, 41`, `+10`) | Same AP/Crit amplification note as `jeweledgauntlet` (`4645 黯影`, `3031 無盡` synergy) |
| **玻璃大砲** | `glasscannon` (`1325`) | Caps max HP at 70%. **Hard conflict** (`-20`, `conflict: Some("血量鎖死 70% · 坦裝衝突")`) on `Tank / Bruiser / heartsteel_tank` or HP augments (`1041, 1353, 1152, 1324`), plus caution note `"全場高風險 · 僅安全長手考慮"` | Never combine with HP tank anchors |
| **不祥契約** | `ominouspact` (`1332`) | Missing HP → up to 150 AP / 50% MS / 20% Omnivamp. Boosts drain AP (`8, 27, 50, 127, 1, 98`) | Schedule sustain AP (`4633 裂縫製造者 / 3003 大天使 / 3065 振奮`) |
| **穿針引線 ＆ 侵蝕裝甲** | `threadtheneedle` (`1084`), `erosion` (`1028`) | Built-in 18% pen / up to 30% resist shred | Add build note `"海克斯已含百分比穿透／削防 · 可延後穿透裝"` |
| **其餘全部海克斯（達 244/244 全覆蓋）** | All remaining IDs (`1001, 1005..3265, 12317`) | Explicitly classified in `augments.rs` into clean semantic classes (`TankCc`, `HealShield`, `SummonerSnowball`, `DashMobility`, `SpellAutoProc`, `StatAnvilRandom`, `UltTrigger`, `ExecuteBurst`, `SustainedCombat`, `DesignatedSkill`, etc.) with appropriate style affinities, cross-synergies (e.g. `1018/1323/1149/1375` Hard-CC tanks; `1104` summoners `35/268/143/74/90/83/427`; `1214` spin champs `86/55/119/141/62/360`; `3131` low-HP fighters `23/2/133/221`; `1389/1053` universal S-tier) | Clean style affinity & zero unhandled orphans |

---

## 4. Mandatory Verification Gates

1. Bump version to **`2.10.0`** across `package.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`, `README.md`, `README_WINDOWS.txt`.
2. Add comprehensive Rust & Frontend tests:
   - **`all_244_augments_classified`**: Assert every single one of the 244 augments in `snapshot.json` maps to an explicit `AugmentClass` in `advisor/augments.rs` (0 unclassified!).
   - **4 Bug-Fix Regression Tests**:
     - `Symphony of War (1079)` uncaps AS (`!as_capped` at speed `2.45`).
     - `Double Tap (2010)`, `Jeweled Bracelet (3123)`, and `Twin Fire (1415, CrtiChance typo)` all contribute `+25%` crit accurately!
     - `Back to Basics (1004)` removes `3118`, `6696`, and `3073` AND flags `UltHaste` / ult-reliant conflict!
   - **Haste-vs-DPS Guardrail Tests**:
     - Damage Carry with `aug_haste >= 60` gets diminishing-return penalty on a 2nd pure-CD card + swaps `3158` → `3020` + emits `"加速邊際效益"` decision card.
     - Utility Enchanter (`37` Sona / `35` AP Shaco) is NOT penalized for stacking AH!
     - `One Hit Wonder (3060)` reverses to Max-AH build + boosts AH card synergy!
   - **AS & Weird-Mechanic Pivot Tests**:
     - `Big Shot (3018)` boosts Lucian/GP & warns Ashe/Varus; pivots to Crit.
     - `Tickle Monster (3058)` warns Yasuo/AD fighters & pivots to pure on-hit when picked.
     - `Purist - Caster (2018)` flags hard conflict on Gwen/Azir/Crit ADC & pivots Nashor's on casters.
     - `Mystic Punch (1058)` & `Third Times the Harm (3016)` pivot Guinsoo's + EXODIA with `Dual Wield (1225)` + `3016` doubles with `Draw Your Sword (1134)`.
     - `Ethereal Weapon (1029)` pivots Nashor's+Lich on AP Teemo/Katarina & Heartsteel+Titanic on tanks!
     - `Marksmage (1129)`, `Master of Duality (1054)`, `No Mana No Problem (3059)`, `Gift of the Drowned (3063)` (hard conflict on Mundo/Tank!), `Blue Barrier (3051) + Overflow (1311)` EXODIA, `Circle of Death (1015)`, `Protein Shake (1324)`, `Vulnerability (1092) + Forged by the Master (2127)`, `Glass Cannon (1325)` conflict on Heartsteel/Tank!
   - **`audit::roster_audit` (42,212 sims: 173 champs × 244 augments)**: MUST pass 100% with zero invalid items, zero duplicate slots, zero `3085` on melee-converted, zero `3118/6696/3073` on `Back to Basics`, zero `3084/3083` on `Gift of the Drowned` / `Glass Cannon`!
3. Pass ALL verification gates:
   - `pnpm verify:drift`, `pnpm verify:offmeta`, `pnpm verify:combos`, `pnpm typecheck`, `pnpm test`, `pnpm build`
   - `(cd src-tauri && cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings)`
4. Cross-compile Windows x64 NSIS installer & Portable ZIP (`dist-windows/RiftZero_2.10.0_x64-setup.exe`, `dist-windows/RiftZero-v2.10.0-Windows-x64.zip`, `dist-windows/riftzero.exe`, `dist-windows/SHA256SUMS.txt`) using `cargo-xwin`, verify PE32+ x64, ZIP integrity, NSIS extraction, SHA-256 sums, 0 emojis in `src/`, 0 oversized corner radii, 0 local paths/secrets, update `FILES.txt`.
5. Do NOT commit, push, or publish to GitHub yet, and do NOT touch `research/`.
