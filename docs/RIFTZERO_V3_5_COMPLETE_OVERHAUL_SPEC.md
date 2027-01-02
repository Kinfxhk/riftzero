# RiftZero 3.5.0

This local release combines the correctness audit with the 26.24 Mayhem changes. Its source baseline is `2a89bd7`. The data version is ARAMGG 16.24.6, game patch 16.24 and Data Dragon 16.24.1. There is no intermediate 3.4 release.

## Data and scope

- [League Wiki Mayhem](https://wiki.leagueoflegends.com/en-us/ARAM:_Mayhem) supplies the 13 Headliners, global adjustments, Combo Breaker and champion exceptions. [The versioned catalog](../data/mayhem.json) stores 77 champion rows with 66 general modifier blocks. Apply sparse changes over the Classic modifiers, including explicit resets to neutral. Queue 450 retains Classic values. Ashe deals +5% in 450 and has a neutral modifier in 2400. The UI presents available ability notes as English source text.
- [CommunityDragon KIWI](https://raw.communitydragon.org/16.24/game/maps/modespecificdata/kiwi.bin.json) supplies data values, 14 level records, seven entries with varying value arrays, spell calculations and availability. Preserve the 243 non-template descriptions from 244 raw rows. IDs 1343 and 2109 are archived as disabled. IDs 3170–3173 are upgrades. The ordinary catalog contains 237 cards. IDs 2134, 2080 and 2126 stay available with unknown sample status.
- Dynamic tooltips look up case-insensitive names and CommunityDragon calculation keys, apply explicit multipliers and show the endpoints of varying values. A localized in-game placeholder covers calculations that depend on live counters or unsupported parameters. Each locale resolves 156 of 175 variable occurrences numerically. The five-locale test rejects remaining template tokens.
- [OP.GG Classic](https://lol-api-champion.op.gg/api/global/champions/aram) supplies 2,593 core rows and 5,189 single-item rows. Preserve role counts and proportions, normalize Controller to Support and Slayer to Assassin and split composite roles. A core with two overlapping purchases can contribute from 12 games, with a 400-game prior. Large role samples provide an independent comparison. Two matching marginal items can establish observed support only. Their counts cannot be added and their rates never become completed-build rates.
- [ARAMGG manifest](https://data.dtodo.cn/api/client/v1/config?locale=zh-TW) separates Tencent CN rank and tier from WORLD upload observations. Store the source, region, patch and date on the individual row. Of 21,944 rows with uploaded outcomes, 755 are historical. Of 647 trios, 46 are historical. The freshness multiplier is 1 for current, 0.25 for older patches and 0.65 for missing versions.

## Selection, builds and counters

The item-weight share is normalized across styles using up to three representative items per group. It describes the relative weight of item observations. A player-level full-build selection rate cannot be inferred. Only the highest-share eligible route receives the mainstream label.

Strict chooses the dominant route by default. Balanced usually requires at least 33% share, half the dominant share, 1,000 games and more than three points of uncertainty-adjusted advantage on comparable evidence. Weak incumbents permit 25%, or 15% for Mayhem alternatives with 5,000 games and more than two points of advantage. Explore lowers the share threshold to 12% and the advantage threshold to 0.75. Champion-specific core anchors are separately labeled and require observed support. Direct choices, owned items, composition needs and selected augments can change these defaults.

Dusk & Dawn and Nashor's Tooth use champion-aware classification. Ekko and Azir retain AP routes and magic counters. The AP pool excludes physical finishers and counters except for explicit conversions or attack mechanics. Kit damage and adaptive stats are distinct for Akali, Kayle, Rammus, Thresh, Taric, Ornn, Blitzcrank and Leona. Kai’Sa uses a mixed profile. Healing and shielding account for Sylas, Volibear, Xin Zhao, Renata and Hwei. Samira requires lifesteal evidence. Galio's magic-only shield does not justify Serpent's Fang. Shadowflame is a low-health burst item.

Check slot-one starter ancestry, including a Tear component for a second-slot upgrade. Raw Tear-family, Rod, Heartsteel and Hubris purchases belong in the first two slots. An owned Tear permits later completion. Collector belongs in the first three. Crit routes reserve percentage penetration. Jinx with Overflow keeps a compatible mana purchase. Owned LDR leaves Chainsword as a legal anti-heal alternative.

## Selection state and Headliners

Ordinary selections unlock at levels 3, 7, 11 and 15. The equipped-card limit is five with a bonus. A K/DA bonus taken early can be identified separately. An early bonus does not consume the next ordinary choice. The history records seen IDs and rerolled slots, including slot zero. The P65 benchmark excludes offered, seen, disabled, template, upgrade and attack-type-ineligible cards. Exhausted slots cannot be rerolled. A nonempty all-conflict offer with an available reroll shows the offer-level banner even without a top card.

| Band | Behavior |
| --- | --- |
| Bit Rush | Four-token revival and decaying movement reminder |
| Cafe Cuties | Tea detection, two extra base positions and manual corrections |
| Command Line | First replacement compares against the next rarity, then ordinary rerolls |
| Debonair Zed | Per-offer 200, 350, 500 or 750 gold valued at one utility point per 125 gold |
| HEARTSTEEL | Track attached stickers and collected members. Sticker adjustments of 2–5 points are heuristic |
| K/DA | Four distinct photocards unlock a bonus selection on death |
| La Ilusión | Candle shield and decay reminder |
| Maestro Jhin | Four offered cards |
| Pentakill | Q, W or E first. At level 18 choose an unselected basic ability or R. Both upgrades are outside equipped-card capacity |
| Space Groove | Shared gold timing reminder |
| The Bee Band | Bee damage and honey healing and gold reminder |
| True Damage | Stat Anvil reminder |
| Superfans | Increased XP, level 21 and a bonus selection on death |

Players specify the band and attached rewards. OCR supports three or four columns. A one-character Korean Pentakill R title requires a second upgrade in the same offer. Recognized cards and selections drive history. No hidden server state is inferred. Trio eligibility counts the current offer and future ordinary slots, excludes unavailable partners and reserves the high-synergy trio tag for a completed trio. An uncertainty allowance of 0.82 divided by the square root of games, freshness and a games/(games+300) shrinkage factor reduce the trio bonus.

## Combat and endgame

[Item overrides](https://raw.communitydragon.org/16.24/game/items.cdtb.bin.json) give BotRK 9% melee and 6% ranged in Mayhem, 12% and 10% in Classic. Youmuu uses 45% and 30% from the client override despite the Wiki's 40% and 35%. Stridebreaker gives 45% per hit champion. The model discounts Youmuu to 25% uptime and Stridebreaker by 0.6 hit probability, 0.5 decay and 0.3 uptime. [Serpentine Grace](https://raw.communitydragon.org/16.24/game/data/characters/cassiopeia/cassiopeia.bin.json) amplifies bonus movement by 5% plus 1.8% per level after the first, or 35.6% at 18. Apply movement soft caps at 415 and 490.

Compare every legal style candidate against the same six slots. The model weights offense at 25% for tanks, 50% for bruisers and enchanters and 75% otherwise. Effective health receives the remainder. The offense proxy uses AD, attack speed, crit, haste or AP burst after penetration, with BotRK evaluated at 1,200 remaining target HP. Add 0.28 times the weighted movement change (55% passive and 45% combat). Subtract exposure and one point per 1,000 net gold after 70% boot resale. Loss of 30% tenacity increases eligible CC duration by 42.86%. Steelcaps lose 10% basic attack mitigation. Keep defensive boots against high exposure. Require positive net utility and reject losses exceeding both 38 passive and 30 combat movement. These are comparison assumptions, not predicted match outcomes.

- The Mayhem global buff scales from level 1 to the documented level 18 endpoints. Melee gains 20–600 HP and 15 of both resistances. Ranged gains 20–400 HP and 2–25 of both resistances. Resource regeneration increases 10%. Natural growth can continue through 21. The explicit buff endpoints are held at levels 19–21. Live MR takes precedence over reconstruction.
- Bel’Veth uses a 9999 attack speed cap. Tryndamere adds up to 50% crit at full Fury. Each excess percentage point grants 0.75 adaptive force in Mayhem. Blue Barrier stacks 1.5-second instances of 200–450% mana spent capped at 300–800 each. Mystic Punch reduces remaining ability cooldowns by 1.25 seconds on hit with a 0.5-second floor. Infinity Edge changes 200% to 230%, a 15% gain per crit. Total DPS depends on crit frequency and AD.
- Symphony of War fields ASCap=10 and RangeBonus=50 still require live-client confirmation. Neither supplies an assumed cap break or fixed scoring bonus.

## Teams and control timelines

Show the raw arithmetic mean separately from the combined baseline. Sum 0.72 times each shrunk champion logit into L0. Both the baseline sigmoid(L0) and the team projection are clamped to 25–75%. Composition delta in percentage points equals 100 times their difference. Divide the actual probability change among factors in proportion to their logit weights along this path. The matchup uses the difference between team logits and separate interaction terms, clamped to 20–80%. Bench sorting and breakdowns use the same projected team rate. No separate balance modifier is added. These estimates lack independent match-outcome calibration.

The taxonomy covers knockup, suspension, knockback, stun, root, suppression, knockdown and transient airborne. Thresh Q has a stun and a roughly 0.4-second airborne window. Amumu R applies knockdown and stun. Leona's center R and Kennen's passive stun. Malzahar R suppresses. The Malzahar → Yasuo Q3 → Samira passive → Yasuo R interaction remains conditional. Zone steps distinguish cast and impact, including Rumble R at −0.75 seconds relative to Leona R impact at zero. For Mayhem, integrate the union of immobilized intervals in a rolling seven-second window. Stop at five seconds of exposure and warn about cleanse, three seconds of immunity and stacking tenacity refreshed over 3.25 seconds. Its unknown percentage is left unmodeled. Classic preserves the full chain.

Howling Abyss, Butcher's Bridge and Koeshin's Crossing use selectable profiles. Alternate map coordinates and amber tea sampling are provisional until Windows gameplay captures are available. Manual corrections use the game clock. Keep the 250-second inhibitor estimate from the source baseline. The effect of post-18-minute wave acceleration remains unverified.

## Regression and calibration record

The eleven release fixtures cover Ekko/Azir counters, Zed/Katarina/Jhin/Corki, Classic Akali/Kassadin/Fizz, Veigar timing, both Jinx cases, Pentakill plus three picks, Annie's unreachable trio, Volibear's all-conflict offer, champion caps, equal-rate zero-factor teams and both full-catalog sweeps.

| Default-build metric | Baseline Classic / Mayhem | 3.5.0 Classic / Mayhem |
| --- | --- | --- |
| Below highest share | — / 64 | 4 / 18 |
| Below 25% share | — / 34 | 1 / 7 |
| Unobserved defaults | 136 / — | 0 / 0 |
| Visible unobserved lethality and enchanter | 30 + 17 / — | 0 + 0 / — |
| Disconnected starters | — / 22 | 0 / 0 |
| Crit missing percentage penetration | — / 10 of 22 | 0 of 29 / 0 of 32 |
| Late Tear family, Rod, Heartsteel, Hubris, Collector | 9, 1, 4, 2, 3 / 6, 2, 2, 2, 5 | All zero |
| Strict differs from balanced | 0 / 0 | 4 / 18 |
| Explore differs from balanced | — | 9 / 28 |
| Swaps in preview | 145 / 158 | 68 / 73 |
| Swaps with all six owned and sufficient gold | 145 / 154 | 68 / 73 |
| Preview versus inventory mismatches | 0 / 4 | 0 / 0 |

Both the provider catalog and bundled snapshot independently passed 346 defaults with complete endgame-object parity. The two sources use the same underlying patch observations. The prior columns are from the supplied independent audit. Dashes mean no corresponding baseline was reported.

The cross-source validation inspects all 519 champion-rarity groups. It masks the target champion's WORLD counts, wins, win rates and trios, keeping Tencent evidence. A deterministic five-fold prior excludes every champion in the target champion-ID modulo five fold. It uses other champions' centered results, freshness and sample shrinkage. At least five qualifying cards must remain. Score one hit if the top-rated card matches the maximum observed same-rarity win rate. Shortfall is the unweighted mean gap in percentage points to that maximum. Both engines were run against matching outcomes. Data is observational, with selection bias. This tests transfer across champions and sources, not future-patch performance.

| Minimum games per card | Legacy masked hits | New masked hits | Mean WR shortfall before → after |
| --- | --- | --- | --- |
| 1,000 | 51/517 (9.86460%) | 167/517 (32.30174%) | 3.713636 → 2.057814 pp |
| 3,000 | 61/490 (12.44898%) | 168/490 (34.28571%) | 3.420388 → 1.842980 pp |

With target outcomes visible, hits change from 162/517 to 502/517 and 162/490 to 484/490. Shortfall changes from 1.682747 to 0.004990 pp and 1.591367 to 0.000592 pp. Those diagnostics reuse the labels and cannot measure generalization.

The seeded 5v5 check uses 20270103, 1,500 rosters per queue and three bench alternatives per roster. All 12,000 projected totals reconcile. Rank-versus-breakdown contradictions are zero. All 48 Classic and 38 Mayhem factor-free cases have zero composition delta. The previous audit measured 35.93% and 39.60% top-candidate disagreement with the retired score and 15.67% and 17.73% factor-versus-delta sign reversals.

## Reproduction

Run from the project root with the Rust and frontend toolchains installed.

```sh
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
export RIFT_AUDIT="$(mktemp -d)"
for test in refresh_catalog live_roster calibration
do
  cargo test --manifest-path src-tauri/Cargo.toml "$test" -- --ignored --nocapture || exit 1
done
npm run test
npx tsc --noEmit
npm run build
node scripts/verify-layout.mjs
node scripts/verify-offmeta.mjs
node scripts/verify-combos.mjs
node scripts/check-official-drift.mjs
```

The drift watcher compares both the bundled catalog and [official baseline](../data/official-drift-baseline.json) with upstream data. Verify changes before updating the baseline. See the [build guide](../README.md) for cargo-xwin and NSIS. After packaging, run `node scripts/verify-windows.mjs` with 7zz on PATH or set SEVENZIP. It checks PE32+ x64 headers, ZIP integrity, the expected Tauri bundle marker and the digest manifest.

No raw augment win rate is rendered in the comparison UI. See the [Riot developer policy](https://developer.riotgames.com/docs/lol). Analytical labels, user-controlled choices and synthetic layout tests do not constitute Riot approval. The packages are unsigned and have not been installed or tested in a live Windows match.
