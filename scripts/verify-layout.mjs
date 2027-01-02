import { chromium } from "playwright-core";
import fs from "node:fs";
import { execFileSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join, sep } from "node:path";
const dir = fs.mkdtempSync(join(tmpdir(), "riftzero-layout-")) + sep;
process.on("exit", () => fs.rmSync(dir, { recursive: true, force: true }));
execFileSync("pnpm", ["exec", "vitest", "run", "src/i18n.test.tsx"], {
  env: { ...process.env, VITE_LAYOUT_FIXTURES: dir },
  stdio: "inherit",
});
const browser = await chromium.launch({
  executablePath: process.env.CHROMIUM_PATH,
});
const page = await browser.newPage();
const css = fs
  .readFileSync(
    "dist/assets/" +
      fs.readdirSync("dist/assets").find((x) => x.endsWith(".css")),
    "utf8",
  )
  .replace(/url\(([^)]+)\)/g, (s, k) => {
    let path = "dist" + k.replace(/['"]/g, "");
    return fs.existsSync(path)
      ? "url(data:font/woff2;base64," + fs.readFileSync(path, "base64") + ")"
      : s;
  });
await page.setContent(
  "<!doctype html><style>" +
    css +
    '</style><body style="margin:0"><div id="root"></div></body>',
);
let count = 0;
let errors = {};
const dpiCases = [
  [1280, 720, 1],
  [1280, 720, 1.25],
  [1920, 1080, 1],
  [1920, 1080, 1.25],
  [1920, 1080, 1.5],
  [2560, 1440, 1],
  [2560, 1440, 1.25],
  [2560, 1440, 1.5],
  [3840, 2160, 1],
  [3840, 2160, 1.5],
  [3840, 2160, 2],
  [3440, 1440, 1],
];
const byView = {};
for (const tag of ["zh-TW", "zh-CN", "en-US", "ko-KR", "ja-JP"]) {
  let views = JSON.parse(fs.readFileSync(dir + tag + ".json"));
  for (const [view, html] of Object.entries(views)) {
    const desktop = [
      "bonus",
      "pentakill",
      "photos",
      "stickers",
      "attachedGold",
      "idle",
      "select",
      "live",
      "lab",
      "tiers",
      "detail",
      "loadingDesktop",
      "settings",
    ].includes(view);
    for (const [vw, vh, dpi = 1, factor = 1] of view === "loading"
      ? dpiCases.flatMap((x) => [0.85, 1, 1.15].map((f) => [...x, f]))
      : [
          ...(desktop
            ? [
                [1024, 720],
                [1280, 800],
              ]
            : []),
          [1280, 720],
          [1920, 1080],
          [2560, 1440],
          [3840, 2160],
          [3440, 1440],
        ]) {
      for (const anchor of [
        "pill",
        "drawer",
        "drawerFull",
        "drawerUpgrade",
        "drawerBonus",
      ].includes(view)
        ? ["top_left", "bottom_hud"]
        : ["top_left"]) {
        let w = vw,
          h = vh,
          scale = 1,
          bottom = anchor === "bottom_hud",
          pill = view === "pill";
        if (view === "loading") {
          w = Math.round(
            Math.round(Math.min((vh * 0.68 * 16) / 9, vw * 0.72)) / dpi,
          );
          h = Math.round(
            Math.round(vh * Math.min(0.115, Math.max(0.095, 0.105 * factor))) /
              dpi,
          );
          scale = Math.min(w / 1180, h / 112);
        } else if (view.startsWith("cards")) {
          w = Math.round(1.16 * vh);
          h = Math.round(vh * (vh === 720 ? 0.16 : 0.154));
          scale = Math.min(2.05, Math.max(0.72, h / 166));
          if (view.endsWith("compact") !== (h < 128 || w < 960)) continue;
        } else if (view === "map") w = h = Math.round(0.242 * vh);
        else if (!desktop) {
          w = Math.round(
            Math.max(
              pill ? (bottom ? 156 : 184) : bottom ? 162 : 248,
              ((pill ? 232 : bottom ? 248 : 316) * vh) / 1080,
            ),
          );
          h = Math.round(
            Math.max(
              pill ? (bottom ? 34 : 40) : bottom ? 120 : 178,
              ((pill ? (bottom ? 46 : 48) : bottom ? 182 : 224) * vh) / 1080,
            ),
          );
          if (bottom) w = Math.min(w, Math.floor(vw / 2 - vh * 0.656));
          scale = Math.min(
            w / (pill ? 232 : bottom ? 252 : 316),
            h / (pill ? (bottom ? 46 : 48) : bottom ? 190 : 224),
          );
        }
        const content =
          desktop || view === "map"
            ? html
            : '<div class="overlay" data-anchor="' +
              anchor +
              '" data-compact="' +
              view.endsWith("compact") +
              '" style="--hud-scale:' +
              scale +
              '">' +
              html +
              "</div>";
        await page.setViewportSize({ width: w, height: h });
        let issues = await page.evaluate(
          async ({ content, tag, desktop, view }) => {
            document.documentElement.lang =
              document.documentElement.dataset.locale = tag;
            document.getElementById("root").innerHTML = content;
            await document.fonts.ready;
            let result = [];
            if (["select", "lab", "live", "detail"].includes(view)) {
              if (
                document.querySelectorAll(".path .step").length !== 6 ||
                !document.querySelector(".path .boot-badge") ||
                !document.querySelector(".path + .endgame-strip")
              )
                result.push(["Build projection", 0, 0, view]);
            }
            if (
              view.startsWith("drawer") &&
              (document.querySelectorAll(".shop-items>span").length !== 6 ||
                !!document.querySelector(".shop-endgame") !==
                  (view === "drawerFull"))
            )
              result.push(["Shop projection", 0, 0, view]);
            if (view === "loading" && !document.querySelector(".loading-split"))
              result.push(["Loading split", 0, 0, view]);
            if (desktop) {
              const buttons = [
                ...document.querySelectorAll("header nav button"),
              ];
              const tops = buttons.map((el) => el.getBoundingClientRect().top);
              if (
                buttons.length !== 4 ||
                Math.max(...tops) - Math.min(...tops) > 1
              )
                result.push(["nav alignment", 0, 0, tag]);
            }
            for (const e of document.querySelectorAll(
              desktop
                ? "header,header .content,nav,nav button,.desktop,main,.demo,.path,.step,.endgame-strip,.endgame-strip *,.matchup,.match-teams,.candidate,.table,.bench-row,.combo-strip,.decision-option,.playstyle-options,.settings,.idle,.setting,.policy-choices,.hud-settings,.headliner,.headliner label,.headliner button,.pills,.ability-notes,.offer-reroll,.picked"
                : ".overlay,.overlay *,#root,.minimap-hud",
            )) {
              if (
                !e.clientWidth ||
                e.tagName === "svg" ||
                e.closest("svg") ||
                e.matches("link,img")
              )
                continue;
              const dx = e.scrollWidth - e.clientWidth,
                dy = e.scrollHeight - e.clientHeight;
              if (dx > 0 || (!desktop && dy > 1))
                result.push([
                  e.className || e.tagName,
                  dx,
                  dy,
                  e.textContent.slice(0, 28),
                ]);
            }
            const banner = document
              .querySelector(".offer-reroll")
              ?.getBoundingClientRect();
            if (banner)
              for (const button of document.querySelectorAll(
                ".candidate .confirm",
              )) {
                const r = button.getBoundingClientRect();
                if (
                  r.right > banner.left &&
                  r.left < banner.right &&
                  r.bottom > banner.top &&
                  r.top < banner.bottom
                )
                  result.push(["Banner covers confirm", 0, 0, view]);
              }
            return result;
          },
          { content, tag, desktop, view },
        );
        count++;
        byView[view] = (byView[view] ?? 0) + 1;
        for (let [el, x, y, txt] of issues) {
          let k = view + " " + anchor + " " + el;
          if (!errors[k]) errors[k] = [0, tag, w, h, x, y, txt];
          errors[k][0]++;
        }
      }
    }
  }
}
console.log(count, byView, JSON.stringify(errors, null, 1));
await browser.close();
if (Object.keys(errors).length) process.exitCode = 1;
