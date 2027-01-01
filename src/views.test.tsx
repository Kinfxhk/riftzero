import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { Children, isValidElement, type ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import seed from "../src-tauri/snapshot.json";
import { Lab, Tiers, Settings } from "./pages";
import { Work, PlaystyleSelector } from "./work";
import { Cards, offerData, ShopHUD, shopData } from "./visuals";
import type { Ready } from "./useRift";
import { type Analysis, type DB, liveDemo, plan, selectDemo } from "./domain";

const db = seed.db as unknown as DB;
const analysis: Analysis = {
  playstyles: [
    {
      id: "crit",
      label: "暴擊射手",
      core: [3031, 6676, 3085],
      late: [3036],
      boots: [3006],
      share: 0.8,
      winRate: 0.4821,
    },
    {
      id: "onhit",
      label: "攻速特效",
      core: [3153, 3124, 3091],
      late: [6672],
      boots: [3008],
      share: 0.2,
      winRate: 0.5111,
    },
  ],
  activeStyle: {
    id: "crit",
    label: "暴擊射手",
    mode: "auto",
    reason: "版本主流",
  },
  cards: [1047, 1081, 1225, 1002].map((id, i) => ({
    id,
    tier: "A",
    score: 64 + i,
    notes: [],
    route: {
      styleId: "onhit",
      styleLabel: "攻速特效",
      switched: true,
      core: [3153, 3124, 3091],
      summary: "轉攻速特效",
      nextTargets: [3081, 1328],
    },
  })),
  tie: false,
  reroll: false,
  best: 1002,
  build: { notes: [], path: [3153, 3031, 3036], crit: 0.5, capped: false },
};
const steps = plan(db, analysis.build.path, liveDemo.owned, liveDemo.gold);
const detail = seed.details[222];
const state = {
  db,
  game: selectDemo,
  demo: selectDemo,
  current: 222,
  mode: "mayhem",
  activeMode: "mayhem",
  inspect: 0,
  offerSize: 4,
  options: [],
  selectedStyle: "auto",
  detail,
  b: detail.mayhem,
  picks: [1071],
  analysis,
  steps,
  config: { flash: "F" },
} as unknown as Ready;

describe("Offline demo views with the embedded catalogue", () => {
  beforeAll(() => vi.stubGlobal("location", { hash: "" }));
  afterAll(() => vi.unstubAllGlobals());
  it("shows the auto choice and reason in select, live, lab and hero detail", () => {
    for (const view of [
      <Work u={state} />,
      <Work u={{ ...state, game: liveDemo }} />,
      <Lab u={state} />,
      <Tiers u={{ ...state, inspect: 222 }} />,
    ]) {
      const html = renderToStaticMarkup(view);
      expect(html).toContain("自動 · 暴擊射手");
      expect(html).toContain("版本主流");
      expect(html).toContain("攻速特效");
    }
  });
  it("sends an explicit choice and the return to auto through the selector", () => {
    const selectStyle = vi.fn();
    const buttons = new Map<string, () => void>();
    function collect(children: ReactNode) {
      Children.forEach(children, (node) => {
        if (!isValidElement<{ children: ReactNode; onClick: () => void }>(node))
          return;
        if (node.type === "button")
          buttons.set(String(node.props.children), node.props.onClick);
        else collect(node.props.children);
      });
    }
    collect(PlaystyleSelector({ u: { ...state, selectStyle } }));
    buttons.get("攻速特效")!();
    buttons.get("自動 · 暴擊射手")!();
    expect(selectStyle.mock.calls).toEqual([["onhit"], ["auto"]]);
  });
  it("marks the manual style and replaces single-style buttons with a badge", () => {
    const manual = {
      ...analysis,
      activeStyle: {
        id: "onhit",
        label: "攻速特效",
        mode: "manual",
        reason: "手動切換流派",
      },
    } as Analysis;
    const html = renderToStaticMarkup(
      <PlaystyleSelector
        u={{ ...state, selectedStyle: "onhit", analysis: manual }}
      />,
    );
    expect(html).toContain('aria-pressed="true">攻速特效');
    expect(html).toContain("手動切換流派");
    const single = renderToStaticMarkup(
      <PlaystyleSelector
        u={{
          ...state,
          analysis: {
            ...analysis,
            playstyles: analysis.playstyles!.slice(0, 1),
          },
        }}
      />,
    );
    expect(single).toContain("暴擊射手");
    expect(single).toContain("版本主流");
    expect(single).not.toContain("<button");
  });
  it("renders a switched route, item tooltips and partners on desktop and a single row in the HUD", () => {
    const data = offerData(db, analysis);
    for (const hud of [true, false]) {
      const html = renderToStaticMarkup(
        <Cards data={data} hud={hud} confirm={() => {}} />,
      );
      expect(html.match(/card-route switched/g)).toHaveLength(4);
      expect(html).toContain(hud ? "攻速特效" : "路線：攻速特效");
      expect(
        html.match(
          new RegExp(
            "width:" + (hud ? 20 : 24) + "px;height:" + (hud ? 20 : 24) + "px",
            "g",
          ),
        ),
      ).toHaveLength(12);
      for (const id of [3153, 3124, 3091])
        expect(html).toContain('title="' + db.item[id].name + '"');
      expect(html.includes("未來搭檔")).toBe(!hud);
      expect(html.includes(db.aug[3081].name)).toBe(!hud);
      expect(html).not.toContain("勝率");
    }
  });
  it("renders every searchable KIWI record in the lab", () => {
    const html = renderToStaticMarkup(<Lab u={state} />);
    expect(html).toContain("實戰三卡組合");
    expect(html).toContain(db.aug[1205].name);
    expect(Object.values(db.aug).every((a) => a.id && a.name && a.key)).toBe(
      true,
    );
  });
  it("renders both leaderboards and Mayhem detail", () => {
    for (const mode of ["aram", "mayhem"] as const) {
      const html = renderToStaticMarkup(<Tiers u={{ ...state, mode }} />);
      expect(html).toContain(db.champ[222].name);
    }
    expect(
      renderToStaticMarkup(<Tiers u={{ ...state, inspect: 222 }} />),
    ).toContain("英雄海克斯排行");
  });
  it("renders the five bench champions", () => {
    const html = renderToStaticMarkup(<Work u={state} />);
    for (const id of selectDemo.bench!)
      expect(html).toContain(db.champ[id].name);
  });
  it("keeps native overlay columns in screen order with the best card at right", () => {
    const html = renderToStaticMarkup(
      <Cards hud data={offerData(db, analysis)} confirm={() => {}} />,
    );
    const positions = analysis.cards.map((c) =>
      html.indexOf(db.aug[c!.id].name),
    );
    expect(positions[0]).toBeGreaterThan(0);
    expect(positions).toEqual([...positions].sort((a, b) => a - b));
    expect(html).toContain("87.5%");
  });
  it("renders the shop and in-game surface with live gold", () => {
    const shopPayload = shopData(db, liveDemo, steps, analysis);
    const shop = renderToStaticMarkup(<ShopHUD data={shopPayload} />);
    const game = renderToStaticMarkup(
      <Work u={{ ...state, game: liveDemo, shopPayload, live: true }} />,
    );
    for (const html of [shop, game]) expect(html).toContain("1,850");
  });
  it("omits the gold deficit when the item price is unknown", () => {
    const missing = plan(db, [999999], [], liveDemo.gold);
    const data = shopData(db, liveDemo, missing, analysis);
    const html = renderToStaticMarkup(<ShopHUD data={data} />);
    expect(html).not.toContain("還差");
    expect(html).not.toContain("金幣足夠可買");
  });
  it("shows the registered overlay dismissal shortcut", () => {
    const u = { ...state, frame: liveDemo, logs: [] };
    expect(renderToStaticMarkup(<Settings u={u} />)).toContain("Alt+Esc");
  });
});
