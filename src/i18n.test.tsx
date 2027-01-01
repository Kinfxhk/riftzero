import { afterAll, beforeAll, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { dictionaries, LOCALES, setLocale, t, ocrCommand } from "./i18n";
import { DesktopView } from "./main";
import { ShopHUD, Cards, MinimapHUD, offerData, shopData } from "./visuals";
import { type Analysis, type DB, plan, selectDemo, liveDemo } from "./domain";
import type { Ready } from "./useRift";
import seed from "../src-tauri/snapshot.json";
import messages from "../src-tauri/src/messages.json";
import translations from "../src-tauri/riot-locales.json";

beforeAll(() => vi.stubGlobal("location", { hash: "" }));
afterAll(() => {
  vi.unstubAllGlobals();
  setLocale();
});
for (const { tag } of LOCALES) {
  it(tag + " covers every UI key and preserves placeholders", () => {
    const canonical = dictionaries["zh-TW"];
    const dict = dictionaries[tag];
    expect(Object.keys(dict).sort()).toEqual(Object.keys(canonical).sort());
    for (const [k, v] of Object.entries(dict)) {
      expect(v.trim()).not.toBe("");
      expect(v.match(/\{\d+\}/g)?.sort()).toEqual(
        canonical[k as keyof typeof canonical].match(/\{\d+\}/g)?.sort(),
      );
      if (tag === "en-US" || tag === "ko-KR")
        expect(v).not.toMatch(/[\u4e00-\u9fff]/);
    }
  });
  it(
    tag + " renders all desktop and HUD views with official catalog data",
    async () => {
      setLocale(tag);
      const db = structuredClone(seed.db) as unknown as DB;
      db.locale = tag;
      for (const kind of ["champ", "aug", "spell", "rune", "item"] as const) {
        for (const [id, value] of Object.entries(translations[tag][kind]))
          if (db[kind][+id]) Object.assign(db[kind][+id], value);
      }
      const label = t(tag, "critAdc");
      const longest = Object.values(db.champ).sort(
        (a, b) => b.name.length - a.name.length,
      )[0].name;
      const localMessage = (key: keyof typeof messages) =>
        messages[key][LOCALES.findIndex((l) => l.tag === tag) - 1] ?? key;
      const note = localMessage(
        "拔劍＋射程聯動 · 保留滿額近戰加成且恢復射程（{0}）",
      ).replace("{0}", "450");
      const cards = Object.values(db.aug)
        .sort((a, b) => b.name.length - a.name.length)
        .slice(0, 4)
        .map(({ id }) => ({
          id,
          score: 92,
          tier: "S",
          notes: [note],
          route: {
            styleLabel: label,
            styleId: "crit" as const,
            summary: label,
            switched: false,
            core: [3031, 6676, 3085],
            nextTargets: [],
          },
        }));
      const analysis: Analysis = {
        cards,
        best: cards[0].id,
        tie: false,
        reroll: true,
        playstyles: [
          {
            id: "crit",
            label,
            core: [3031, 6676, 3085],
            late: [3036],
            boots: [3006],
            share: 0.72,
            winRate: 0.52,
          },
          {
            id: "onhit",
            label: t(tag, "onHit"),
            core: [3153, 3124, 3091],
            late: [6672],
            boots: [3006],
            share: 0.28,
            winRate: 0.5,
          },
        ],
        build: {
          notes: [note],
          crit: 0.75,
          capped: false,
          path: [3031, 6676, 3085, 3036, 3006, 3153],
        },
        activeStyle: {
          id: "crit",
          label,
          mode: "auto",
          reason: t(tag, "meta"),
        },
      };
      const steps = plan(db, analysis.build.path, [], 5000);
      const shop = {
        ...shopData(db, liveDemo, steps, analysis),
        ap: 68,
        healing: 3,
        name: longest,
        decisionCallout: {
          text: localMessage("優先鍛造 {0} · 跳過已升級者").replace(
            "{0}",
            longest,
          ),
          badge: label,
          urgent: true,
        },
      };
      const state = {
        db,
        game: selectDemo,
        frame: selectDemo,
        appVersion: "3.0.0",
        current: 222,
        mode: "mayhem",
        activeMode: "mayhem",
        inspect: 0,
        offerSize: 4,
        options: [],
        selectedStyle: "auto",
        detail: seed.details[222],
        b: seed.details[222].mayhem,
        picks: [1071],
        analysis,
        steps,
        logs: [],
        offmetaIndex: [],
        config: {
          locale: tag,
          flash: "F",
          folder: "",
          custom_styles: {},
          overlay_scale: 1,
          overlay_opacity: 0.88,
          minimap_scale_override: 0,
        },
      } as unknown as Ready;
      const views: Record<string, string> = {};
      for (const page of ["work", "lab", "tiers", "settings"] as const) {
        for (const game of page === "work"
          ? [
              { ...selectDemo, phase: "idle" as const, id: 0 },
              selectDemo,
              liveDemo,
            ]
          : [selectDemo]) {
          views[page === "work" ? game.phase : page] = renderToStaticMarkup(
            <DesktopView u={{ ...state, game, frame: game, page }} />,
          );
        }
      }
      expect(views.settings).toContain("Language.OCR~~~" + tag);
      expect(ocrCommand()).toContain(tag);
      for (const collapsed of [true, false])
        views[collapsed ? "pill" : "drawer"] = renderToStaticMarkup(
          <ShopHUD data={{ ...shop, collapsed }} />,
        );
      for (const count of [3, 4])
        for (const compact of [true, false]) {
          const data = offerData(db, {
            ...analysis,
            cards: cards.slice(0, count),
          });
          data.hudMeta = {
            compact,
            anchor: "",
            opacity: 0.88,
            uiScale: 1,
            collapsed: false,
          };
          data.interactive = true;
          expect(data.locale).toBe(tag);
          views["cards" + count + (compact ? "compact" : "")] =
            renderToStaticMarkup(<Cards data={data} hud confirm={() => {}} />);
        }
      views.map = renderToStaticMarkup(
        <MinimapHUD
          data={{
            locale: tag,
            flipLeft: false,
            minimapScale: 1,
            inhibs: [
              {
                key: "inhib_blue",
                u: 0.2,
                v: 0.8,
                remaining: 61,
                state: "respawning",
              },
            ],
            relics: [],
          }}
        />,
      );
      for (const [name, html] of Object.entries(views)) {
        expect(html.length).toBeGreaterThan(100);
        // Language menus intentionally list the other languages by native name.
        const visible = html
          .replace(/<select class="locale-select[^]*?<\/select>/g, "")
          .replace(/<[^>]+>/g, "");
        if (tag === "en-US" || tag === "ko-KR")
          expect(visible, name).not.toMatch(/[\u4e00-\u9fff]/);
      }
      if (import.meta.env.VITE_LAYOUT_FIXTURES) {
        const { writeFileSync } = await import("node:fs");
        writeFileSync(
          import.meta.env.VITE_LAYOUT_FIXTURES + "/" + tag + ".json",
          JSON.stringify(views),
        );
      }
    },
  );
}
