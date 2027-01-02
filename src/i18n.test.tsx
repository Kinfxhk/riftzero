import { afterAll, beforeAll, expect, it, vi } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { dictionaries, LOCALES, setLocale, t, ocrCommand } from "./i18n";
import { emptyMatch } from "./mayhem";
import { DesktopView } from "./main";
import {
  ShopHUD,
  Cards,
  MinimapHUD,
  offerData,
  shopData,
  LoadingHUD,
  loadingData,
} from "./visuals";
import {
  type Analysis,
  type DB,
  type TeamPlan,
  type Build,
  buildSteps,
  text,
  selectDemo,
  liveDemo,
  loadingDemo,
} from "./domain";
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
      let dynamic = 0,
        numeric = 0;
      for (const a of Object.values(db.aug)) {
        expect(text(a)).not.toMatch(/@|\{\{/);
        for (const [token] of (a.text ?? "").matchAll(/@[^@]+@/g)) {
          dynamic++;
          if (/\d/.test(text({ ...a, text: token }))) numeric++;
        }
      }
      expect(numeric / dynamic).toBeGreaterThan(0.65);
      console.info(tag, "tooltip values", numeric, "of", dynamic);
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
          path: [3031, 6676, 3085, 3036, 3153],
          bootTiming: {
            itemId: 3006,
            afterLegendary: 1,
            reason: localMessage("首件核心裝後升級鞋子"),
          },
          purchaseSteps: [3031, 3006, 6676, 3085, 3036, 3153],
          finalSlots: [3031, 3006, 6676, 3085, 3036, 3153],
          endgame: {
            action: "swap",
            bootId: 3006,
            replacementId: 3072,
            requiredGold: 2630,
            passiveMsDelta: -47.25,
            combatMsDelta: null,
            impactSummary: localMessage("提高團戰生存力"),
            reasons: [],
            consumableId: 2140,
            anvilId: 6032,
          },
        },
        activeStyle: {
          id: "crit",
          label,
          mode: "auto",
          reason: t(tag, "meta"),
        },
      };
      const base = seed.details[222].mayhem as unknown as Build;
      const steps = buildSteps(db, base, analysis, [], 5000);
      expect(steps.map((x) => x.id)).toEqual(analysis.build.finalSlots);
      const comp = {
        damageSplit: { adPct: 61, apPct: 39 },
        capabilities: { frontline: 2, hardEngage: 2, tankShred: 1 },
        grade: "A",
        factors: [],
      };
      const teamPlan = {
        matchup: {
          allyWinPct: 57.4,
          enemyWinPct: 42.6,
          allyComp: comp,
          enemyComp: { ...comp, grade: "B" },
          gameplan: localMessage("先清兵搶草叢視野，等隊友到齊再交關鍵控制。"),
          matchupFactors: [
            {
              label: localMessage("對手欠切坦火力 · 前排極難處理"),
              deltaPp: 3.1,
              kind: "bonus",
            },
            {
              label: localMessage("強開／突進壓制無前排脆皮"),
              deltaPp: -2.6,
              kind: "penalty",
            },
            {
              label: localMessage("硬開前排 6 等後克制純消耗陣"),
              deltaPp: 1.8,
              kind: "bonus",
            },
          ],
        },
        decisions: [
          {
            kind: "kalista_oath",
            lockBadge: localMessage("漆黑長矛 · 誓約者綁定推薦"),
            title: localMessage("漆黑長矛 · 誓約者綁定推薦"),
            options: [
              {
                recommended: true,
                label: longest,
                grade: "S",
                key: "54",
                champId: 54,
              },
            ],
          },
        ],
        activeCombos: [],
        antiWarnings: [],
        benchRanking: [],
      } as unknown as TeamPlan;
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
        appVersion: "3.5.0",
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
      const conflicts = {
        ...analysis,
        best: undefined,
        tie: false,
        reroll: true,
        cards: cards.map((c) => ({ ...c, conflict: t(tag, "avoid") })),
      };
      for (const [name, headliner] of [
        ["bonus", "Superfans"],
        ["pentakill", "Pentakill"],
        ["photos", "K/DA"],
        ["stickers", "HEARTSTEEL"],
        ["attachedGold", "Debonair Zed"],
      ]) {
        const pentakill = headliner === "Pentakill" ? [3170, 3173] : [];
        const bonus = ["Superfans", "K/DA"].includes(headliner);
        const picks = [1030, 3055, 1068, ...(bonus ? [1018] : [])];
        const rules = {
          ...emptyMatch(),
          headliner,
          pentakill,
          level: 21,
          photocards: 4,
        };
        const data = offerData(db, {
          ...conflicts,
          capacity: bonus ? 5 : 4,
          pickedCount: picks.length,
          pentakill,
        });
        views[name] = renderToStaticMarkup(
          <DesktopView
            u={{
              ...state,
              picks,
              level: 21,
              page: "lab",
              rules,
              pickLimit: bonus ? 5 : 4,
              data,
              options: cards.map((c) => c.id),
            }}
          />,
        );
        expect(views[name]).toContain(t(tag, "rerollAdvice"));
        expect(views[name]).toContain(t(tag, "headliner"));
      }
      const bonusShop = { ...shop, capacity: 5, pickedCount: 5 };
      views.drawerBonus = renderToStaticMarkup(
        <ShopHUD data={{ ...bonusShop, collapsed: false }} />,
      );
      expect(views.drawerBonus).toContain("5/5");
      views.drawerUpgrade = renderToStaticMarkup(
        <ShopHUD
          data={{
            ...shop,
            pentakill: [3171, 3173],
            pickedCount: 4,
            capacity: 4,
            collapsed: false,
          }}
        />,
      );
      expect(views.drawerUpgrade).toContain("W+R");
      views.detail = renderToStaticMarkup(
        <DesktopView u={{ ...state, page: "tiers", inspect: 222 }} />,
      );
      views.loadingDesktop = renderToStaticMarkup(
        <DesktopView
          u={{
            ...state,
            page: "work",
            game: loadingDemo,
            demo: loadingDemo,
            teamPlan,
          }}
        />,
      );
      views.loading = renderToStaticMarkup(
        <LoadingHUD data={loadingData("mayhem", teamPlan, tag)!} />,
      );
      expect(views.loading).toContain("57.4%");
      expect(views.loading).toContain("42.6%");
      expect(views.loading).toContain("+3.1%");
      expect(views.loading).toContain("loading-urgent");
      expect(views.loadingDesktop).toContain(t(tag, "loadingDemo"));
      for (const view of ["select", "lab", "live", "detail"]) {
        expect(views[view].match(/class="step /g), view).toHaveLength(6);
        expect(views[view]).toContain(t(tag, "endTitle"));
        expect(views[view]).toContain("boot-badge");
      }
      expect(views.settings).toContain("Language.OCR~~~" + tag);
      expect(ocrCommand()).toContain(tag);
      for (const collapsed of [true, false])
        views[collapsed ? "pill" : "drawer"] = renderToStaticMarkup(
          <ShopHUD data={{ ...shop, collapsed }} />,
        );
      const full = buildSteps(
        db,
        base,
        analysis,
        analysis.build.finalSlots,
        5000,
      );
      const completed = shopData(db, liveDemo, full, analysis);
      views.drawerFull = renderToStaticMarkup(<ShopHUD data={completed} />);
      expect(views.drawerFull).toContain("shop-endgame");
      expect(views.drawer).not.toContain("shop-endgame");
      expect(
        renderToStaticMarkup(
          <ShopHUD data={{ ...completed, collapsed: true }} />,
        ),
      ).not.toContain("shop-endgame");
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
          const conflictData = {
            ...offerData(db, {
              ...conflicts,
              cards: conflicts.cards.slice(0, count),
              capacity: 5,
              pickedCount: 4,
            }),
            hudMeta: data.hudMeta,
            interactive: true,
          };
          const html = renderToStaticMarkup(
            <Cards data={conflictData} hud confirm={() => {}} />,
          );
          expect(html).toContain(t(tag, "rerollAdvice"));
          expect(html).toContain("4/5");
          views["cardsConflict" + count + (compact ? "compact" : "")] = html;
          views["cardsUpgrade" + count + (compact ? "compact" : "")] =
            renderToStaticMarkup(
              <Cards
                data={{ ...data, pentakill: [3170, 3173] }}
                hud
                confirm={() => {}}
              />,
            );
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
