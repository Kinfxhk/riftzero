# RiftZero v2.4 — Zero-Obstruction ARAM HUD & 720p / 1080p / 2K / 4K Multi-Resolution Spec

Upgrade RiftZero from `v2.3.0` to **`v2.4.0`** to eliminate gameplay obstruction on Howling Abyss (ARAM 450 & ARAM: Mayhem 2400), elevate both in-game overlays to native LoL Hextech visual quality, and guarantee crisp, mathematically verified layout & DPI scaling across **720p (`1280×720`)**, **1080p (`1920×1080`)**, **2K QHD (`2560×1440`)**, **4K UHD (`3840×2160`)**, and **21:9 Ultrawide (`3440×1440`)** at any Windows DPI (`100%`–`200%`).

> **Non-negotiable invariants**:
> - Preserve ALL existing `v2.0`–`v2.3` features and fixes (Grok 4.7 P0/P1/P2 fixes, v2.1 playstyle/counterfactual routes, v2.2 122/122 Wiki skill combos, v2.3 81/81 Wiki off-meta builds & dual-queue LCU shop+rune sync).
> - Authentic **League of Legends Client (Hextech)** visual identity — ZERO emojis, ZERO rounded-2xl / AI-slop cards, ZERO raw augment win-rate % displays.
> - Public repo hygiene — ZERO local filesystem paths, personal tags, hostnames, or secrets anywhere in code, docs, or tests.

---

## 1. Audited ARAM Safe Zones vs. Current v2.3 Geometry Defects

Measured directly against real Howling Abyss 16:9 ARAM & ARAM: Mayhem gameplay frames and Arena/Mayhem Augment selection screens:

### Native LoL ARAM Occupied Zones (Normalized `0.0..1.0` of Game Client Rect)
| Native Element | Horizontal (`x`) | Vertical (`y`) | Notes |
|---|---|---|---|
| Target Unit Frame (when clicking enemy) | `0.005 .. 0.17` | `0.005 .. 0.095` | Top-left corner |
| Top-Right KDA / Score / FPS / Clock | `0.78 .. 1.00` | `0.00 .. 0.10` | Top-right corner |
| Right Notification Toast Stack | `0.81 .. 0.995` | `0.42 .. 0.60` | ARAM shop/healing hints |
| Chat Box (default) | `0.005 .. 0.30` | `0.58 .. 0.82` | Bottom-left |
| Ability Bar + Augment Slots + Gold | `0.22 .. 0.72` | `0.80 .. 1.00` | Bottom-center |
| Minimap + 4 Ally Portraits | `0.78 .. 1.00` | `0.56 .. 1.00` | Bottom-right |
| **Active ARAM Bridge Combat Lane** | `0.24 .. 0.76` | `0.18 .. 0.80` | Diagonal bottom-left → top-right |
| **Mayhem Augment Cards (3 or 4 cards)** | Centered `~1.04×h` | `0.178 .. 0.79` | Reroll buttons at `0.80 .. 0.86` |

### Safe Dead Zones on Howling Abyss
- **Primary Safe Zone — Upper-Left Abyss Void (`top_left`)**: `x ∈ [0.008, 0.23]`, `y ∈ [0.105, 0.56]` (below target unit frame, above chat box, completely off the diagonal Howling Abyss bridge!).
- **Secondary Safe Zone — Upper-Right Gutter (`top_right`)**: `x ∈ [0.77, 0.992]`, `y ∈ [0.105, 0.41]` (below KDA/clock, above ARAM notices & ally portraits!).
- **Augment Crown Strip**: `y ∈ [0.012, 0.174]` centered horizontally over `min(w, h * 1.16)` — sits **cleanly ABOVE the top edge of the in-game Augment cards (`y ≈ 0.178`)** with ZERO overlap on card borders, icons, titles, descriptions, or reroll buttons!

### Concrete v2.3.0 Bugs Fixed in v2.4.0
1. **`overlay-augment` overlapped in-game card icons**: `dy = 0.13 * h` + `height = 0.18 * h` reached `y = 31%`, directly covering the top border and icon of every Augment card.
2. **`overlay-augment` clipped & broke at 4K + 150%/200% DPI**: physical height was hard-clamped to `270px` (`135 CSS px` at 200% DPI!), hiding card metadata and clipping routes; at 4K `100%` DPI, `12px–14px` text was microscopic inside a `2548px` banner.
3. **`overlay-shop` obstructed live combat & exploded at 720p**: always expanded (`344×390`, `54%` of screen height at 720p!) at `y = 22%`, blocking the left lane and crashing into the chat box — even while alive in teamfights (when ARAM players CANNOT buy items anyway!).
4. **`overlay-shop` failed at 4K 100% DPI**: sized by `344 * scale_factor` instead of viewport-relative geometry, making it microscopic on 4K@100% DPI and overly tall on 1080p@125% DPI.
5. **Main desktop window overflowed 720p (`1280×720`) & cramped laptops (`1080p@150%`)**: fixed `1240×800` startup size exceeded `680px` usable work area, clipping the footer below the Windows taskbar; on 2K/4K it opened too small.

---

## 2. Pure Multi-Resolution Layout Engine (`src-tauri/src/desktop.rs`)

Extract a pure, deterministic layout solver module/functions in `desktop.rs` (unit-tested independently of Win32):

```rust
pub struct Viewport { pub x: i32, pub y: i32, pub w: u32, pub h: u32 }
pub struct HudLayout {
    pub x: i32,
    pub y: i32,
    pub w: u32,        // physical pixels
    pub h: u32,        // physical pixels
    pub css_w: f64,    // logical CSS pixels (w / scale)
    pub css_h: f64,    // logical CSS pixels (h / scale)
    pub ui_scale: f64, // CSS root scale factor so visuals stay proportional 720p -> 4K!
    pub compact: bool, // true on compact 720p / narrow CSS viewports
}
```

### A. `overlay-augment` Geometry (Crown Plate Strip Above Cards)
- Base reference height = `1080.0`.
- `user_scale` from config (`0.85 ..= 1.15`, default `1.0`).
- Physical width: `w_aug = (h as f64 * 1.16).min(w as f64 * 0.96).max(320.0)` (centered at `x + (w - w_aug) / 2` — stays centered on 16:9 AND 21:9/32:9 ultrawide!).
- Physical height & top offset:
  - Target vertical band strictly inside `[0.012 * h, 0.174 * h]`:
  - `top_frac = if h <= 800 { 0.012 } else { 0.016 }`
  - `height_frac = (if h <= 800 { 0.160 } else { 0.154 } * user_scale).clamp(0.132, 0.162)`
  - Ensure `top_frac + height_frac <= 0.174` ALWAYS!
  - Remove the broken `270.0` hard physical pixel cap! Let 2K (`~222px`) and 4K (`~332px`) breathe naturally!
- `css_w = w_aug / scale_factor`, `css_h = h_aug / scale_factor`.
- `ui_scale = (css_h / 166.0).clamp(0.72, 2.05)` — **KEY BREAKTHROUGH**:
  - At **720p @ 1.0x**: `css_h ≈ 115px`, `ui_scale ≈ 0.72`, `compact = true` (sleek 3-line crown plate, zero clipping!).
  - At **1080p @ 1.0x**: `css_h ≈ 166px`, `ui_scale = 1.00`, `compact = false`.
  - At **2K @ 1.0x**: `css_h ≈ 222px`, `ui_scale = 1.34` (text & icons scale up cleanly to match 2K!).
  - At **2K @ 1.5x**: `css_h ≈ 148px`, `ui_scale = 0.89` (WebView2 1.5x × 0.89 = exact same physical proportions!).
  - At **4K @ 1.0x**: `css_h ≈ 333px`, `ui_scale = 2.00` (razor-sharp 2x UI on 4K@100% DPI!).
  - At **4K @ 2.0x**: `css_h ≈ 166px`, `ui_scale = 1.00` (WebView2 2.0x × 1.00 = IDENTICAL razor-sharp 4K UI!).

### B. `overlay-shop` Geometry (ARAM-Aware Two-State Micro-Pill & Expanded Drawer)
- Add `collapsed: bool` to `ShopData` payload:
  - Controlled by new `Config.overlay_mode`:
    - `"smart"` (**default, recommended**): `collapsed = true` while **alive after opening 45s** (`!dead && time >= 45 && !pinned_open`); automatically expands (`collapsed = false`) whenever **`dead === true` OR `time < 45` (game start fountain buy)** OR user presses `Alt+B` to expand/toggle!
    - `"dead_only"`: completely hidden while alive after 45s; appears expanded only at game start (`time < 45`) or when dead (`dead === true`) (or manually toggled via `Alt+B`).
    - `"pill"`: always stays in ultra-slim Micro-Pill mode.
    - `"expanded"`: always stays expanded (legacy preference, still sized cleanly in the safe zone).
- Scale proportionally to viewport height `ref_s = (h as f64 / 1080.0) * user_scale`:
  - **Collapsed Micro-Pill**:
    - Base physical size: `w = (232.0 * ref_s).clamp(184.0, w * 0.21)`, `h = (48.0 * ref_s).clamp(40.0, h * 0.068)`.
    - Occupies **< 1.0% of total screen area**!
  - **Expanded Shop Drawer** (sleek horizontal-compact tactical panel, NOT the old bloated 344×390 brick!):
    - Base physical size: `w = (316.0 * ref_s).clamp(248.0, w * 0.225)`, `h = (224.0 * ref_s).clamp(178.0, h * 0.30)`.
    - Notice at **720p (`1280×720`)**: `w ≈ 248px (19.4%)`, `h ≈ 178px (24.7%)`, placed at `y = 10.5% (76px) .. 254px (35.3%)` — **23% clear margin above the chat box (`58%`) and completely off the bridge!**
    - Notice at **1080p (`1920×1080`)**: `w = 316px (16.5%)`, `h = 224px (20.7%)`, `y = 10.5% .. 31.2%` — **ZERO combat obstruction!**
    - Notice at **2K (`2560×1440`)**: `w = 421px (16.5%)`, `h = 299px (20.7%)` — exact same clean visual ratio!
    - Notice at **4K (`3840×2160`)**: `w = 632px (16.5%)`, `h = 448px (20.7%)` — crisp at both 100% AND 200% DPI!
- Safe Anchor Options (`Config.overlay_anchor`):
  - `"top_left"` (**default**): `x = vx + (vw * 0.008)`, `y = vy + (vh * 0.105)` — strictly below enemy target frame (`0..9.5%`) and above chat box (`58%+`)!
  - `"top_right"`: `x = vx + vw - pw - (vw * 0.008)`, `y = vy + (vh * 0.105)` — strictly below KDA/FPS/clock (`0..10%`) and above ARAM notices (`42%+`)!
  - `"mid_left"`: `x = vx + (vw * 0.008)`, `y = vy + (vh * 0.24)` (clamped so `bottom <= vy + vh * 0.56`) — classic Blitz/Porofessor left-gutter position!
- Pass `hudMeta: { uiScale, compact, opacity, anchor, collapsed }` in the emitted overlay payload so the overlay CSS scales seamlessly via `--hud-scale` and `--hud-opacity`!

### C. Main Desktop Window Multi-Resolution Fit (`src-tauri/src/main.rs` + `tauri.conf.json`)
- Update `tauri.conf.json` `main` window `minWidth: 880`, `minHeight: 580`.
- Add pure helper `fit_main_window(work_w: f64, work_h: f64) -> (f64, f64)` in `desktop.rs` and apply on startup before showing `"main"`:
  - `work_w <= 1320 || work_h <= 740` (720p / 1366×768 / 1080p@150%): `(work_w - 24).min(1220).max(880)` × `(work_h - 20).min(656).max(580)`.
  - `work_w <= 2000` (1080p@100%): `1280 × 820` (clamped to work area - 24).
  - `work_w <= 2700` (2K QHD@100%): `1520 × 960` (clamped to work area - 24).
  - `work_w > 2700` (4K UHD@100–125%): `1760 × 1080` (clamped to work area - 32).
- Center the fitted window inside the monitor's usable work area.

---

## 3. Elevated Native LoL Hextech Overlay Aesthetics (`src/visuals.tsx`, `src/style.css`)

### A. Augment Crown Plates (`overlay-augment`)
Redesign `.native-offer .candidate` from a tall generic card box into a **sleek Hextech Crown Header Plate** anchored cleanly above each in-game Augment card:
- **Bottom brass pointer notch (`::after` diamond/chevron)** centered on the bottom border pointing down to the corresponding in-game card!
- **Top rarity & recommendation rail**: `2px` luminous metallic top bar (Silver `#9aa4af` / Gold `#d4a843` / Prismatic iridescent gradient; Winner gets Hextech Gold crown glow + `最優推薦` or `EXODIA` pill; Trap gets crimson border + `避雷`).
- **Eliminate dead disabled button bloat**: When click-through (`!interactive`), do NOT render a wasted full-width disabled button at the bottom! Put a crisp `Alt+1` keycap right in the top-right corner, and show a compact `可重骰` chip inline when `first && reroll`. Only show clickable `記錄此卡` action bar when `interactive === true`.
- **Fluid `--hud-scale` typography**: Scale all font sizes, padding, gaps, and item icons inside `.overlay` using `calc(<base> * var(--hud-scale, 1))` so 720p, 1080p, 2K@100%, 2K@150%, 4K@100%, and 4K@200% render with identical crisp visual proportions and **ZERO overflow or scrollbars**!

### B. Shop Micro-Pill & Expanded Tactical Drawer (`overlay-shop`)
- **Micro-Pill (`collapsed === true`)**:
  - Ultra-slim single-row frosted dark-navy bar (`rgba(1, 10, 19, var(--hud-opacity))`) with `1px` brass border, left Hextech gold accent bar, `[Next Item Icon 26px]`, next item status (`可買 · 無盡之刃` in emerald/gold when affordable, or `差 450 G` in crisp tabular mono), live gold, compact `AP 68%` + `重傷` warning dot when enemy healing >= 2, and subtle `Alt+B` hint.
- **Expanded Tactical Drawer (`collapsed === false`)**:
  - Clean 3-band compact layout (zero wasted height, zero scrollbar!):
    1. **Header bar**: `RZ` brass monogram + Champion + Active Style short label (`主R大招流` etc.) + State badge (`開局購裝` / `死亡購裝` / `對戰中`) + Gold (`1,400 G`).
    2. **6-item Compact Path Row**: 6 crisp square icons (`30px × var(--hud-scale)`) with checkmarks, buy-ready gold outline, and next-item callout line.
    3. **Single-Row Tactical Footer**: Inline thin `AP/AD` dual bar (`AP 62%`) + Healing alert + up to 3 tiny `20px` counter-item icons + compact `暴擊 / 攻速` stat readout.
- **Zero-clutter backdrop**: subtle translucent dark Hextech glass (`backdrop-filter: blur(8px)` with crisp brass frame and bevel corners), respecting user's configured opacity (`0.75`–`1.00`).

### C. Responsive Main Window CSS (`src/style.css`)
- **720p / Compact height (`@media (max-height: 700px), (max-width: 1260px)`)**: tighter header (`52px`), compact footer (`26px`), condensed padding & table row heights (`46px`) so nothing feels cramped or cut off on 720p / 1366×768 / 1080p@150% laptops.
- **2K & 4K Wide Viewport (`@media (min-width: 1500px)`, `@media (min-width: 1840px)`)**: smoothly expand `.content` max-width to `1680px`, subtly lift desktop typography & spacing so 2K/4K displays look intentional, editorial, and balanced.

---

## 4. Settings & Demo Preview Controls (`src-tauri/src/store.rs`, `src/pages.tsx`, `src/useRift.ts`)

1. Extend `Config` in `src-tauri/src/store.rs` with backwards-compatible defaults (`#[serde(default = "...")]`):
   - `overlay_mode: String` (`"smart"` | `"dead_only"` | `"pill"` | `"expanded"`, default `"smart"`)
   - `overlay_anchor: String` (`"top_left"` | `"top_right"` | `"mid_left"`, default `"top_left"`)
   - `overlay_scale: f64` (`0.85` | `1.0` | `1.15`, default `1.0`)
   - `overlay_opacity: f64` (`0.75` | `0.88` | `1.0`, default `0.88`)
2. Expose all 4 settings cleanly in `Settings` (`src/pages.tsx`) under an **「局內浮窗顯示與安全區」** section with LoL Hextech segmented toggles (zero emojis!), plus a clean inline **safe-zone preview diagram** showing where the overlay sits relative to the ARAM bridge, chat box, ability bar, and minimap!
3. In `useRift.ts`:
   - Wire `game.dead` and `game.time` cleanly into `overlay_mode` (`"smart"` / `"dead_only"` / `"pill"` / `"expanded"`).
   - Pressing `Alt+B` in `"smart"` mode toggles between expanded drawer and collapsed pill (or hides when already pinned); in Demo Live Mode (`liveDemo`), add a quick toggle button (`模擬存活精簡` / `模擬死亡展開`) so the user can preview both overlay states immediately without launching a game!

---

## 5. Mandatory Verification Gates

1. **Pure Rust Multi-Resolution & Safe-Zone Matrix Tests (`src-tauri/src/desktop.rs`)**:
   - Exhaustively test **all 12 resolution × DPI combinations** (`720p@1x/1.25x`, `1080p@1x/1.25x/1.5x`, `2K@1x/1.25x/1.5x`, `4K@1x/1.5x/2x`, `3440×1440@1x`):
     - `overlay-augment`: `bottom <= 0.175 * h`, `top >= 0.008 * h`, horizontally centered, readable `ui_scale`, no `270px` 4K cap!
     - `overlay-shop` (collapsed & expanded across `top_left`, `top_right`, `mid_left`): ZERO overlap with target unit frame, chat box (`x < 0.30w, y > 0.58h`), ability bar (`y > 0.80h`), minimap/allies (`x > 0.78w, y > 0.55h`), KDA/clock (`x > 0.78w, y < 0.10h`), and center bridge combat zone (`0.24w..0.76w, 0.18h..0.80h`)!
     - `fit_main_window`: strictly fits inside 720p (`1280×680`) work area and scales up cleanly on 2K/4K!
     - `Config` backwards-compatibility test: deserializing a legacy v2.3 `config.json` without the 4 new overlay fields cleanly fills defaults (`smart`, `top_left`, `1.0`, `0.88`).
2. **Frontend Tests (`src/domain.test.ts`, `src/views.test.tsx`)**:
   - Test smart collapse logic (`alive + time >= 45` -> collapsed micro-pill; `dead` or `time < 45` -> expanded drawer; `dead_only` -> hidden while alive).
   - Test `ShopHUD` collapsed micro-pill vs expanded drawer rendering, `Cards` (`hud=true`) crown plate rendering without disabled confirm button bloat, and `Settings` overlay controls.
3. **Full Regression & Quality Gates**:
   - `node scripts/verify-offmeta.mjs` (81/81 PASS)
   - `node scripts/verify-combos.mjs` (122/122 PASS)
   - `pnpm typecheck && pnpm test -- --run && pnpm build`
   - `cd src-tauri && cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings`
4. **Version Bump & Clean Windows x64 Packaging**:
   - Bump version to **`2.4.0`** in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, and UI header badge (`RIFTZERO V2.4`); update `README.md`, `README_WINDOWS.txt`, and `FILES.txt` (zero local paths/secrets!).
   - Cross-compile & package cleanly with UTF-8 locale (`LANG=en_US.UTF-8 LC_ALL=en_US.UTF-8 XWIN_ACCEPT_LICENSE=yes pnpm tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc && sh scripts/package-windows.sh`), verifying PE32+ x64, ZIP integrity, NSIS extraction, and SHA-256 checksums in `dist-windows/SHA256SUMS.txt`.
