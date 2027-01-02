# RiftZero v3.0.0 Specification — Global 5-Language Edition (Official Riot Translations & Multi-Locale UI Alignment)

## Goal

Upgrade RiftZero from Traditional-Chinese-only (`v2.10.0`) into a **full 5-language global desktop & HUD application (`v3.0.0`)** using **100% official Riot game translations** (Data Dragon + CommunityDragon) with **zero mixed-language leaks** between Rust and React, **5-language Windows WinRT OCR support**, and **pixel-verified variable-length UI alignment** across all 5 locales and all game resolutions (`720p`–`4K` & `21:9`).

---

## 1. Supported Locales & Official Riot Endpoints

| Locale | UI Name | Header Short | DDragon | CDragon (`cherry-augments.json`) | WinRT OCR Tag | ARAMGG Stats Endpoint |
| --- | --- | --- | --- | --- | --- | --- |
| `zh-TW` (default) | 繁體中文 | 繁中 | `zh_TW` | `zh_tw` | `zh-TW` | `zh-TW` (stats only) |
| `zh-CN` | 简体中文 | 简中 | `zh_CN` | `zh_cn` | `zh-CN` | `zh-TW` (stats only) |
| `en-US` | English | EN | `en_US` | `default` | `en-US` | `zh-TW` (stats only) |
| `ko-KR` | 한국어 | KO | `ko_KR` | `ko_kr` | `ko-KR` | `zh-TW` (stats only) |
| `ja-JP` | 日本語 | JA | `ja_JP` | `ja_jp` | `ja-JP` | `zh-TW` (stats only — **IMPORTANT:** ARAMGG returns HTTP 400 for `ja-JP`!) |

### Critical Official-Data Rules (`src-tauri/src/data.rs`)
1. **Official Riot Translations Take Priority**:
   - Load Riot Data Dragon `championFull`, `item`, `runesReforged`, `summoner` using the active `dd_locale` (`zh_TW`, `zh_CN`, `en_US`, `ko_KR`, `ja_JP`), cached cleanly under `dd-{ver}-{dd_locale}-{key}`.
   - Prefer **`dd["name"]` / `dd["title"]`** FIRST over ARAMGG strings for champions, items, runes, and summoner spells (falling back to ARAMGG only when a Mayhem-only item is absent from DDragon!).
   - Load CommunityDragon `cherry-augments.json` for ALL 5 locales (`zh_tw`, `zh_cn`, `default`, `ko_kr`, `ja_jp`, cached 24h). Set each augment's primary `name` and `text` from the active locale's official `nameTRA` / `desc` (keeping ARAMGG fallback if CDragon misses a record), AND attach all 5 official names (`tw`, `cn`, `en`, `ko`, `ja`) as OCR aliases so `platform/matcher.rs` recognizes cards in ANY client language!
2. **Locale-Independent Engine Predicates (CRITICAL BUG PREVENTION!)**:
   - Add `"usesMana": bool` to every champion record in `data.rs` computed from `matches!(partype, "Mana" | "魔力" | "法力" | "마나" | "マナ")`.
   - Replace EVERY `champ["mana"] == "魔力"` check across `src-tauri/src/advisor/` (`planner.rs`, `advisor.rs`, `affinity.rs`, `styles.rs`, `audit.rs`) with a shared helper `uses_mana(champ)` (`champ["usesMana"] == true || matches!(s(&champ["mana"]), "Mana" | "魔力" | "法力" | "마나" | "マナ")`) so builds and scores remain **100% identical regardless of locale**!
   - Ensure `affinity.rs` relies primarily on canonical `mech.tags`, `mech.build`, `mech.dv`, and `augments::classify(id)` (plus multi-locale keywords only as a last-resort fallback), guaranteeing **identical mathematical recommendations across all 5 locales**!
3. **Config & Live Language Switching (`store.rs`, `main.rs`, `engine.rs`)**:
   - Add `pub locale: String` (default `"zh-TW"`) to `Config` in `src-tauri/src/store.rs`. Preserve backward compatibility with existing `config.json` files lacking `"locale"` via `#[serde(default)]`.
   - Expose locale switching smoothly: when `update_config` changes `locale`, immediately reload the localized catalog (`data::load(&cache, locale)`), clear cached details/health summaries, update tray tooltip & menu labels, re-emit `refresh` to frontend, and return updated OCR diagnostics for the active locale!
   - Update `ocr_win.rs` `create_engines(preferred_locale)` to support `["zh-TW", "zh-CN", "en-US", "ko-KR", "ja-JP"]` with the user's selected locale prioritized first, and localized `diagnostic(locale)` reporting exact PowerShell install command for the active locale (e.g., `Language.OCR~~~ja-JP~0.0.1.0`).
   - Update `lcu.rs` item set title (`[RiftZero] <Official Champ Name> · <Localized Style> <Patch>`) to use the active locale!

---

## 2. Full Backend Localization (`src-tauri/src/i18n.rs`)

Create `src-tauri/src/i18n.rs` with `#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub enum Locale { #[default] ZhTw, ZhCn, EnUs, KoKr, JaJp }` and `Locale::parse(&str) -> Locale`.
Pass `locale: Locale` cleanly into:
- `advisor::analyze(db, detail, inputs)` (reads `inputs["locale"]` or active config locale)
- `combos::analyze_team(...)` (reads `locale`)
- `advisor::health_summary(...)` (reads `locale`)
- `advisor::offmeta::index(locale)` (localizes all 81 curated off-meta titles & concise scaling notes cleanly into all 5 languages via a clean, compact translation table `offmeta_i18n.rs` or `offmeta_i18n.json`, keeping `offmeta.json` and `pnpm verify:offmeta` 81/81 PASS!)
- `desktop.rs`, `engine.rs`, `lcu.rs`, `ocr_win.rs`, `timers.rs`, `updates.rs` (all user-facing notices, sync states, error messages, tray labels).

### Terminology Quality Standard (Authentic LoL Terms in All 5 Languages!)
- **Playstyles (`styles.rs`)**:
  - `zh-TW`: `暴擊射手 / 攻速特效 / 穿甲消耗 / AP 爆發 / AP 灼燒 / 護甲坦克 / 鬥士續戰 / 治療護盾 / 大招冷卻`
  - `zh-CN`: `暴击射手 / 攻速特效 / 穿甲消耗 / AP 爆发 / AP 灼烧 / 护甲坦克 / 战士续航 / 治疗护盾 / 大招冷却`
  - `en-US`: `Crit ADC / On-Hit / Lethality / AP Burst / AP Burn / Tank / Bruiser / Enchanter / Ult Haste`
  - `ko-KR`: `치명타 원딜 / 공속 온힛 / 방관 포킹 / AP 폭딜 / AP 도트 / 탱커 / 브루저 / 유틸 서폿 / 궁극기 가속`
  - `ja-JP`: `クリティカル / オンヒット / 脅威ポーク / APバースト / AP継続 / タンク / ファイター / エンチャンター / ウルト加速`
- **Health Badges (`health.rs`)**:
  - `zh-TW`: `版本強勢 / 本版可用 / 本版偏弱 / 未觀測 / 裝備已失效`
  - `zh-CN`: `版本强势 / 本版可用 / 本版偏弱 / 未观测 / 装备已失效`
  - `en-US`: `Meta / Viable / Weak / Low Data / Invalid`
  - `ko-KR`: `메타 강세 / 사용 가능 / 약세 / 표본 부족 / 아이템 무효`
  - `ja-JP`: `環境最強 / 実用圏 / 弱め / データ不足 / 装備無効`
- **All Advisor Card Notes, Conflicts, Counter Callouts, Decision Cards, Comp Factors, Matchup Gameplans, Combo Timelines, Anti-Synergy Warnings, Permanent Decision Cards (`Kalista / Sylas / Ornn / Kayn / Yuumi / Kha'Zix`) & HUD Callouts**:
  - 100% localized in `zh-TW`, `zh-CN`, `en-US`, `ko-KR`, `ja-JP` — **ZERO leaked Chinese characters** when running in `en-US`, `ko-KR`, or `ja-JP`!
  - HUD callouts (`hud_callout` in `decisions.rs`, `adapt-reason` in `ShopHUD`, `crown-tag` in `Cards`) MUST use **extra-concise phrasing** designed for narrow HUD containers across all 5 languages!

---

## 3. Complete Frontend Localization (`src/i18n.ts`) & Anti-Overflow Variable-Length UI Engineering

1. **Strict Type-Checked Frontend i18n (`src/i18n.ts`)**:
   - Export `type Locale = "zh-TW" | "zh-CN" | "en-US" | "ko-KR" | "ja-JP"`, `LOCALES` metadata, `t(locale, key, params?)`, and locale-aware number/label formatters.
   - Define `zhTw` as the canonical schema and type all other 4 dictionaries as `Record<keyof typeof zhTw, string>` so `tsc --noEmit` fails immediately if ANY translation key is missing!
   - Replace **100% of hardcoded Chinese strings** in `src/main.tsx`, `src/work.tsx`, `src/pages.tsx`, `src/visuals.tsx`, `src/updates.tsx`, `src/domain.ts`, `src/useRift.ts` with `t(locale, ...)`.
   - Pass `locale` inside `ShopData`, `OfferData`, and `MinimapData` overlay payloads so `#overlay-shop`, `#overlay-augment`, and `#overlay-minimap` render in the exact active locale instantly (and set `document.documentElement.lang` & `data-locale` on both main & overlay windows)!

2. **Header Language Switcher & Settings Language Section**:
   - In `src/main.tsx` header right-hand bar: add a crisp, compact Hextech `<select>` (or minimal brass pill menu) showing `繁中 / 简中 / EN / KO / JA` — zero layout bloat, single-row guaranteed even at `1024px`–`1280px` width!
   - In `src/pages.tsx` Settings: add a dedicated **「語言 / Language」** selector with native labels (`繁體中文`, `简体中文`, `English`, `한국어`, `日本語`) + dynamic OCR language-pack diagnostic command matching the chosen locale.

3. **Variable-Length Layout Alignment & Anti-Overflow CSS (`src/style.css`)**:
   - **Per-Locale Font Stacks (`[data-locale="..."]`)**:
     - `zh-TW`: `"Barlow Condensed", "PingFang TC", "Microsoft JhengHei", sans-serif`
     - `zh-CN`: `"Barlow Condensed", "PingFang SC", "Microsoft YaHei", sans-serif`
     - `en-US`: `"Barlow Condensed", "Segoe UI", system-ui, sans-serif`
     - `ko-KR`: `"Barlow Condensed", "Apple SD Gothic Neo", "Malgun Gothic", sans-serif` + `word-break: keep-all;` on body/panels so Hangul never breaks mid-syllable-word!
     - `ja-JP`: `"Barlow Condensed", "Hiragino Sans", "Yu Gothic UI", "Meiryo", sans-serif`
   - **Zero-Overflow Alignment Hardening**:
     - **Header & Nav**: `header .content` uses `gap: 10px`, `nav button` uses `white-space: nowrap`, compact padding for `en-US`/`ko-KR`/`ja-JP` so all 4 nav tabs + brand + account + language + demo + theme ALWAYS sit cleanly on ONE single aligned row at `1280px` width (and never clip at `1024px`)!
     - **Tables (`.table .thead`, `.bench`, `.idle-rank`, `.tier-list`)**: Explicit responsive `minmax()` columns + `min-width: 0` + `overflow: hidden; text-overflow: ellipsis` on names/headers so English/Japanese/Korean headers NEVER collide or misalign columns!
     - **Cards, Playstyle Pills, Decision Cards, Combo Strips, Bench Rows**: `min-width: 0` on all flex/grid children, clean wrapping with consistent alignment (`align-items: center`), zero ragged height distortion!
     - **In-Game Overlays (`ShopHUD`, `Crown Plate` 3/4-card, `MinimapHUD`)**:
       - `.micro-pill`, `.shop-head`, `.shop-callout`, `.adapt-reason`, `.shop-decision`, `.shop-tactics`: strict `min-width: 0`, `white-space: nowrap`, `overflow: hidden`, `text-overflow: ellipsis`, concise short HUD labels so **720p, 1080p, 2K, 4K, 21:9** have **ZERO horizontal/vertical scrollbars and ZERO clipped labels in ALL 5 LOCALES**!
       - `.crown-plate`: handle long English/Japanese/Korean augment names cleanly (`.long-name` adaptive font sizing + 2-line clamp + ellipsis) while preserving exact card-aligned `left` / `width` coordinates!

---

## 4. Mandatory Verification Gates

1. Bump version to **`3.0.0`** across `package.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`, `README.md`, `README_WINDOWS.txt`.
2. **Comprehensive Multi-Locale Automated Tests**:
   - **Rust (`src-tauri`)**:
     - Test `Locale::parse` & all 5 locales across `advisor::analyze` + `combos::analyze_team` + `health_summary` + `offmeta::index`:
       - Verify **100% identical mathematical outputs** (same scores, same recommended `best`, same `core`/`late` item IDs, same `estimatedWr`, same `bestId`, same `decisions` top pick!) across all 5 locales (`zh-TW`, `zh-CN`, `en-US`, `ko-KR`, `ja-JP`)!
       - Verify **ZERO CJK characters (`\u4e00-\u9fff`)** leak into `en-US` and `ko-KR` generated strings (style labels, health labels/summaries, card notes, conflicts, build notes, decisions, comp factors, matchup gameplan, combo headlines/timings, warnings, permanent decisions)!
     - Verify `uses_mana` works identically for `"魔力"`, `"法力"`, `"Mana"`, `"마나"`, `"マナ"`.
     - Verify `matcher.rs` matches official `zh-TW`, `zh-CN`, `en-US`, `ko-KR`, and `ja-JP` augment names!
     - Keep ALL existing tests + `all_244_augments_classified` + `42,212` roster audit + `19,764` off-meta audit + `2,016` minimap geometry tests **100% PASS**!
   - **Frontend (`src`)**:
     - Test **all 5 locales** in Vitest: completeness of every key, zero missing/empty strings, zero leaked CJK in `en-US`/`ko-KR`, clean rendering of Desktop (`Idle`, `Select`, `Live`, `Lab`, `Tiers`, `Settings`), `ShopHUD` (collapsed + expanded), `Cards` (3 & 4 cards), and `MinimapHUD` across all 5 locales!
   - **Real Browser Multi-Locale Layout Overflow Audit** (if Chromium/Playwright is available locally or via Node check): verify `scrollWidth <= clientWidth` across all 5 locales on header/nav/cards/HUD!
3. Pass ALL release gates:
   - `pnpm verify:drift`, `pnpm verify:offmeta`, `pnpm verify:combos`, `pnpm typecheck`, `pnpm test`, `pnpm build`
   - `(cd src-tauri && cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings)`
4. Cross-compile Windows x64 NSIS installer & Portable ZIP (`dist-windows/RiftZero_3.0.0_x64-setup.exe`, `dist-windows/RiftZero-v3.0.0-Windows-x64.zip`, `dist-windows/riftzero.exe`, `dist-windows/SHA256SUMS.txt`) using `cargo-xwin`, verify PE32+ x64, ZIP integrity, NSIS extraction, SHA-256 sums, 0 emojis in `src/`, 0 oversized corner radii, 0 local paths/secrets, update `FILES.txt`.
5. Do NOT commit, push, or publish to GitHub yet, and do NOT touch `research/`.
