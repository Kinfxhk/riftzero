# RiftZero v2.1 — Playstyle-Aware & Counterfactual Route Engine Spec

Upgrade the Hextech Augment & Build calculation engine in `/Users/m5-studio/.t3/scratch/2026-12-31-m4-m5-project-lol-aram-564a3d48/riftzero-v2` to solve all 6 strategic blind spots identified in v2.0.0.

> **Important**: Preserve ALL v2.0.0 + Grok 4.7 P0/P1/P2 fixes already in the repository (`.manage(shared)` before `.setup()`, clean Tauri click-through without manual `WS_EX_LAYERED`, `ItemShop.CurrentTab` int/string support + `{}` save, `Alt+Esc`, tray left-click, `GetClientRect` capture, etc.) and keep the authentic LoL Hextech UI (ZERO emojis, ZERO rounded-2xl AI-slop).

---

## 1. Rich Item Stats & Per-Champion Item Distribution (`src-tauri/src/data.rs`)

1. In `catalog()`, store clean item stat fields on `db["item"][id]` from Data Dragon `item.json` (`stats` + `tags`):
   - Keep `id`, `name`, `icon`, `fallback`, `price`, `from`, `crit`, `tags`
   - Add concise numeric stats: `ap` (`FlatMagicDamageMod`), `ad` (`FlatPhysicalDamageMod`), `as` (`PercentAttackSpeedMod`), `hp` (`FlatHPPoolMod`), `armor` (`FlatArmorMod`), `mr` (`FlatSpellBlockMod`) (only when > 0, or `0.0` defaults via `f()`).
2. In `detail(gg, op, champ)`, preserve the real ARAM: Mayhem per-champion item list from `gg["items"]` as `items`:
   ```json
   "items": [
     { "id": 3084, "isBoots": false, "winRate": 0.5003, "pickRate": 0.278, "games": 82938 }
   ]
   ```
   (Limit to top 30 entries sorted by `pickRate` desc; gracefully tolerate older cached details without `items` by falling back to `core + late`.)
3. Update `snapshot.json` (using live ARAMGG/OP.GG/DDragon data if reachable, or preserving/enriching the bundled 10+ champions including `54` Malphite, `21` Miss Fortune, `222` Jinx, `223` Tahm Kench, `81` Ezreal, `157` Yasuo, and adding `57` Maokai & `145` Kai'Sa if clean) so offline mode and unit tests exercise real multi-playstyle `items` data!

---

## 2. Automatic Playstyle Archetype Derivation (`src-tauri/src/advisor.rs`)

Define 8 clean LoL ARAM: Mayhem playstyle archetypes (`StyleId`):
- `crit` — `暴擊射手`
- `onhit` — `攻速特效`
- `lethality` — `穿甲消耗`
- `ap_burst` — `AP 爆發`
- `ap_burn` — `AP 灼燒`
- `tank` — `護甲坦克`
- `bruiser` — `鬥士續戰`
- `enchanter` — `治療護盾`

Implement pure deterministic `derive_playstyles(db, det, champ)` that classifies items (using `db["item"][id]` stats + `tags` + well-known anchor item IDs such as Burn `2503`/`6653`/`3116`, Tank `3084`/`2502`/`3083`/`6665`/`3075`/`3110`/`3065`/`2504`, On-Hit `3153`/`3124`/`3091`/`3302`/`3115`/`6672`, Lethality `6697`/`126697`/`6701`/`3142`/`6696`/`6694`/`3004`/`3042`, Enchanter `6617`/`6616`/`3504`/`3107`/`6621`/`6620`, Crit `3031`/`6676`/`3085`/`3036`/`3033`/`3032`/`3094`/`6675`) and clusters the champion's real `det["items"]` into **1–3 pure, distinct playstyles** (no more mixed Tank+AP soup like Maokai `[3084, 6653, 2503]`!):
- Each playstyle contains:
  ```json
  {
    "id": "tank",
    "label": "護甲坦克",
    "core": [3084, 2502, 3075],
    "late": [3083, 3065, 6665, 3110],
    "boots": [3047, 3111],
    "share": 0.44,
    "winRate": 0.506
  }
  ```
- Real sanity invariants (add unit tests!):
  - **Malphite (`54`)**: derives BOTH `ap_burst` (`惡意/影焰/風暴浪湧`) AND `tank` (`心之鋼/無盡絕望/...`), cleanly separated!
  - **Maokai (`57`)** or **Miss Fortune (`21`)**: derives TWO cleanly separated playstyles (e.g., Maokai `tank` vs `ap_burn`; Miss Fortune `ap_burn` vs `crit`/`lethality`) — never mixing `心之鋼` and `黯炎火炬` into the same core!
  - **Jinx (`222`)**: primary playstyle is `crit` (`無盡/收集者/颶風箭`).

---

## 3. Dynamic Playstyle Resolution + Manual Override (`style` parameter)

Accept optional `p["style"]` (`"auto"` or explicit `StyleId`, default `"auto"`) and `p["team"]` (array of ally champion IDs) in `advisor::analyze` AND in `engine::perform` (`shop` / `pivot` / `auto`):
1. If user chose an explicit `style` (not `"auto"`), lock `active_style` to it (with `reason: "手動切換流派"`).
2. If `"auto"`, resolve `active_style` by priority:
   a. **Hard Pivot Augment** in `picked`: `adapt` -> `ap_burst`/`ap_burn`; `escapade` -> `crit`/`lethality`/`bruiser`; `quest_steelyourheart` / `armorcrash` (`3049` 裝甲衝擊) / `tankengine` (`1353`) / `goliath` (`1041`) -> `tank` (if tank viable or champ is melee/tank/fighter); `jeweledgauntlet` on AP -> `ap_burst`; `dualwield`/`phantomweapon`/`bouncingbees` -> `onhit` (if marksman/on-hit viable).
   b. **Committed Owned Items** (`self.owned`, excluding boots & cheap components < 1000G): infer live build commitment from gold weighted by item archetype! If one archetype has ≥ 2,400G invested and leads by ≥ 1,200G, lock to it (`reason: "依已買裝備鎖定"`).
   c. **Picked Augment Consensus**: vote across `self.picks` archetype affinities.
   d. **Team Comp Gap (Pre-item / Champ Select)**: if champion has ≥ 2 viable playstyles, team has 0 frontline and `tank` is viable -> prefer `tank` (`reason: "隊伍缺前排"`); if team has ≥ 4 AD and an AP style is viable -> prefer AP (`reason: "補隊伍法傷"`).
   e. **Default**: top viable playstyle for the champion (`reason: "版本主流"`).

Expose in `analyze()` output:
```json
"playstyles": [ /* 1..3 derived styles */ ],
"activeStyle": {
  "id": "tank",
  "label": "護甲坦克",
  "mode": "auto",
  "reason": "依已選海克斯鎖定：裝甲衝擊"
}
```
When syncing the Item Set to LoL (`lcu::item_set`), include the active playstyle label cleanly in the Item Set title when non-default or multi-style (e.g. `[RiftZero] 墨菲特 · 護甲坦克 16.24`) and use that playstyle's pure `core` + `late` + `boots`!

---

## 4. Upgraded Hextech Augment Scoring & Same-Rarity Reroll Math

1. **Same-Rarity Reroll Pool (CRITICAL MATH FIX)**:
   - When `offer` is non-empty, infer `offer_rarity` from the first matched card in `offer` (`0=silver`, `1=gold`, `2=prismatic`).
   - Build the comparison `pool` **ONLY from augments with `a["rarity"] == offer_rarity`** AND **excluding already-picked augments (`!picked.contains(&id)`)**!
   - Compute `threshold = p65(same_rarity_pool)` and return `rarity: offer_rarity` alongside `threshold` and `reroll`.
2. **Owned-Item & Playstyle Alignment Scoring**:
   - Classify each augment's archetype affinity (`aug_styles(a)`) using `kiwi.bin` `mBuildTags`, `mAugmentTags`, `DataValues` (`CritChance`, `AttackSpeed`, `Health`, `Armor`, `Haste`, `HealPower`, etc.) + key/text semantics.
   - Bonus when aligned with `active_style` (`+7` normally, `+12` when committed via owned items/hard pivot), with concise tag (`契合護甲坦克`).
   - Penalty when clashing with **committed** owned items or locked opposite playstyle (e.g., pure AD/Crit augment when player already bought ≥ 2,400G AP without `ADAPt`/`JeweledGauntlet`, or pure AP augment when already committed to Tank/Crit): `-14` to `-22` + clear tag (`與目前出裝不合`).
3. **Capped Diminishing Tag Synergy & Slot Weighting**:
   - Cap generic `family()` tag-bit stacking across `self.picks` at **`+12` total** (1st match `+7`, 2nd `+4`, 3rd `+1`), preventing Slot 3–4 inflation.
   - Preserve strong bonuses for real `augmentTrios` (`+16` for 2/3, `+26` for 3/3) + `EXODIA` strictly gated on real trio match.
   - Slot weighting (`slot = picks.len() + 1`):
     - Slot 1: `+5` anchor bonus for scaling/build-defining quests & conversion anchors (`quest_steelyourheart`, `tankengine`, `phenomenalevil`, `stacksaurus`, `adapt`, `escapade`).
     - Slot 4: late stacking quests remain `避雷` (`-32`).
4. **Expanded Augment Build-Pivot Rules**:
   - Expand `pivot()` beyond v2.0's 7 hardcoded augments to handle:
     - Tank/Armor scaling (`裝甲衝擊`/`3049`, `坦克引擎`/`1353`, `巨人`/`1041`, `心鋼起來`/`1152`) -> pure tank core (`心之鋼`, `無盡絕望`, `荊棘`, `冰心`, `狂徒`, `振奮`, `賈克修`)
     - AP Burn / Haste (`煉獄導管`, `魔法飛彈`, `循環利用`, `靈光一閃`, `老練狙擊手`, `純粹-法師`, `基本功夫` on AP) -> burn/haste AP core (`黯炎火炬`, `黎安卓`, `惡意`, `影焰`, `死帽`, `虛空`)
     - On-Hit / AS / Bees (`幻影武器`, `蜜蜂來襲`, `雙刀流`, `雙發快射`, `輕舞飛揚`, `命定武器`) -> on-hit/AS core (respecting AS 2.5 cap!)
     - Crit / Spell-Crit (`寶石手套`, `暴擊節奏`, `暴擊率滿了`, `脆弱`, `靈魂虹吸`) -> crit budget-aware core
     - Conversion (`靈活轉換 ADAPt`, `轉換惡作劇 escAPADe`)
     - Item Haste (`頂尖發明家`)
     - Heal/Shield (`風語者`, `救贖`, `治療護盾`) -> enchanter items (when support/enchanter viable)
   - Blend augment anchor items with the active playstyle's real champion items (filtering out off-style items that clash with the locked playstyle!).

---

## 5. Per-Card Counterfactual Optimal Route ("當前選項最優路線")

For **each** candidate card `c` in `offer` (up to 4 cards), simulate picking `c` (`hypothetical_picks = [picked..., c.id]`) with `style = "auto"` (or respecting explicit user style unless `c` is a hard conversion pivot) and attach `card.route`:
```json
"route": {
  "styleId": "tank",
  "styleLabel": "護甲坦克",
  "switched": true,
  "core": [3084, 2502, 3075],
  "summary": "轉護甲坦克 · 優先心之鋼／無盡絕望",
  "nextTargets": [1041, 1353]
}
```
- `core`: top 3 projected next core items (excluding already-owned items where sensible, or showing the full core 3 in buy order).
- `nextTargets`: up to 2 unpicked augment IDs from real `det["trios"]` that pair with `[picked..., c.id]`.
- Keep total `analyze()` latency < 5ms (fast enough for instant UI & overlay updates).

---

## 6. Clean LoL Hextech Frontend Integration (`src/`)

1. **Playstyle Selector** (`src/work.tsx`, `src/pages.tsx`, `src/useRift.ts`):
   - Add a sleek compact LoL Hextech style-switcher strip (`自動 · 護甲坦克` | `護甲坦克` | `AP 爆發` ...) whenever a champion has ≥ 2 playstyles (and display the active playstyle badge + reason pill even for single-style champions).
   - Reset `selectedStyle` to `"auto"` whenever the active champion or match changes.
   - Pass `style` and `team` into `evaluate` AND into `action("shop" | "pivot" | "auto")` so manually switching playstyle immediately recalculates BOTH Hextech cards AND the Shop Item Set pushed to LoL!
2. **Per-Card Optimal Route Strip** (`src/visuals.tsx`, `src/style.css`):
   - In desktop `Cards` (Live view & Hextech Lab): show a clean recessed LoL-bordered route row inside each candidate card:
     - Playstyle label (`路線：護甲坦克`, highlighted in Hextech cyan `#0AC8B9` when `route.switched === true`)
     - 3 crisp `24px` square item icons (`core[0] > core[1] > core[2]`) with tooltips
     - Optional compact `未來搭檔` line showing up to 2 `nextTargets` augment names (when available)
   - In floating `overlay-augment` HUD (`hud === true`): show a super-tight single-row `route.styleLabel` + 3 tiny `20px` square item icons so players see each card's exact build path at a glance without bloating overlay height!
3. **Zero Emojis / Authentic LoL Hextech Discipline**: Keep sharp `1px` brass-gold frames, deep `#010A13`/`#091428` panels, tabular mono numbers, and zero Riot-policy-violating raw augment winrate displays.

---

## 7. Verification & Windows Packaging

Must pass ALL gates:
1. Add comprehensive Rust unit tests in `advisor.rs` & `data.rs` verifying:
   - Multi-playstyle separation (e.g., Malphite AP vs Tank; Maokai or MF dual playstyles never mix Tank+AP in one core!)
   - Owned-item build commitment shifts augment scores (owned Tank items boost Tank augments and penalize pure AP augments!)
   - Hard pivot augment (e.g. Malphite picking `裝甲衝擊 3049`) switches active style to `tank` and outputs Tank items instead of AP items!
   - Same-rarity reroll threshold (`pool` filters strictly by `offer_rarity` and excludes picked cards!)
   - Per-card counterfactual `route` produces distinct styles/items for competing cards (e.g., Tank card vs AP card on Malphite!)
   - Capped generic tag synergy does not inflate Slot 4 past `+12`!
2. Add/update Vitest frontend tests in `src/domain.test.ts` & `src/views.test.tsx` for playstyle switching & route rendering.
3. Run full gates:
   - `pnpm typecheck`
   - `pnpm test -- --run`
   - `pnpm build`
   - `(cd src-tauri && cargo test && cargo clippy --all-targets -- -D warnings)`
4. Rebuild Windows x64 binaries & NSIS installer cleanly with UTF-8 locale (`LANG=en_US.UTF-8 LC_ALL=en_US.UTF-8 XWIN_ACCEPT_LICENSE=yes pnpm tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc && sh scripts/package-windows.sh`), confirming fresh SHA-256 hashes in `dist-windows/SHA256SUMS.txt`!
