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
for (const tag of ["zh-TW", "zh-CN", "en-US", "ko-KR", "ja-JP"]) {
  let views = JSON.parse(fs.readFileSync(dir + tag + ".json"));
  for (const [view, html] of Object.entries(views)) {
    const desktop = [
      "idle",
      "select",
      "live",
      "lab",
      "tiers",
      "settings",
    ].includes(view);
    for (const [vw, vh] of desktop
      ? [
          [1024, 720],
          [1280, 800],
        ]
      : [
          [1280, 720],
          [1920, 1080],
          [2560, 1440],
          [3840, 2160],
          [3440, 1440],
        ]) {
      for (const anchor of ["pill", "drawer"].includes(view)
        ? ["top_left", "bottom_hud"]
        : ["top_left"]) {
        let w = vw,
          h = vh,
          scale = 1,
          bottom = anchor === "bottom_hud",
          pill = view === "pill";
        if (view.startsWith("cards")) {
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
          async ({ content, tag, desktop }) => {
            document.documentElement.lang =
              document.documentElement.dataset.locale = tag;
            document.getElementById("root").innerHTML = content;
            await document.fonts.ready;
            let result = [];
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
                ? "header,header .content,nav,nav button,.desktop,main,.candidate,.table,.bench-row,.combo-strip,.decision-option,.playstyle-options,.settings,.idle,.setting,.policy-choices,.hud-settings"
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
            return result;
          },
          { content, tag, desktop },
        );
        count++;
        for (let [el, x, y, txt] of issues) {
          let k = view + " " + anchor + " " + el;
          if (!errors[k]) errors[k] = [0, tag, w, h, x, y, txt];
          errors[k][0]++;
        }
      }
    }
  }
}
console.log(count, JSON.stringify(errors, null, 1));
await browser.close();
if (Object.keys(errors).length) process.exitCode = 1;
