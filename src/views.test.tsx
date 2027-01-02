import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { Children, isValidElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import catalog from "../src-tauri/src/advisor/offmeta.json";
import seed from "../src-tauri/snapshot.json";
import { Explorer, Lab, Settings, Tiers } from "./pages";
import { Work, PlaystyleSelector } from "./work";
import {
  Cards,
  offerData,
  ShopHUD,
  shopData,
  PermanentDecisions,
  shopDecision,
} from "./visuals";
import type { Ready } from "./useRift";
import {
  type OffmetaRow,
  type TeamPlan,
  type MatchDecision,
  type Analysis,
  type DB,
  liveDemo,
  plan,
  selectDemo,
} from "./domain";

const db = seed.db as unknown as DB;
const analysis: Analysis = {
  enemyAnalysis: {
    apPct: 68,
    tankCount: 1,
    hpStackers: 0,
    armorStackers: 0,
    mrStackers: 1,
    healCount: 2,
    shieldCount: 1,
    recommendations: [],
  },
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
  it("shows the style note and black-tech badge in both queues, with Mayhem-only augment icons", () => {
    const style = {
      ...analysis.playstyles![0],
      id: "ult_haste" as const,
      label: "主R大招流",
      curated: true,
      offmeta: true,
      scalingNote: catalog[0].scalingNote,
      keyAugments: [1048, 1205, 1047, 1081, 1225],
    };
    for (const activeMode of ["aram", "mayhem"] as const) {
      const html = renderToStaticMarkup(
        <PlaystyleSelector
          u={{
            ...state,
            activeMode,
            analysis: {
              ...analysis,
              playstyles: [analysis.playstyles![0], style],
              activeStyle: { ...analysis.activeStyle!, ...style },
            },
          }}
        />,
      );
      expect(html).toContain("自動 · 主R大招流");
      expect(html).toContain("黑科技");
      expect(html).toContain(style.scalingNote);
      expect(html.match(/width:22px/g) ?? []).toHaveLength(
        activeMode === "mayhem" ? 4 : 0,
      );
    }
  });
  it("filters the lightweight catalog and opens the exact style even for multi-build champions", () => {
    const inspectBuild = vi.fn();
    const u = { ...state, offmetaIndex: catalog as OffmetaRow[], inspectBuild };
    const champs = [db.champ[412]];
    const all = renderToStaticMarkup(
      <Explorer u={u} filter="tech" champs={champs} />,
    );
    expect(all).toContain("AP 燈籠鉤爆");
    expect(all).toContain("AD 暴擊一鞭");
    const filtered = Explorer({ u, filter: "ap_to_ad", champs });
    const html = renderToStaticMarkup(filtered);
    expect(html).not.toContain("AP 燈籠鉤爆");
    expect(html).toContain("AD 暴擊一鞭");
    expect(html.match(/width:24px/g)).toHaveLength(3);
    Children.forEach(filtered.props.children, (child) => {
      if (
        isValidElement<{ onClick: () => void }>(child) &&
        child.type === "button"
      )
        child.props.onClick();
    });
    expect(inspectBuild).toHaveBeenCalledWith(
      expect.objectContaining({ champId: 412, style: "crit" }),
    );
  });
  it("exposes all seven categories in the ranking strip", () => {
    const html = renderToStaticMarkup(<Tiers u={state} />);
    for (const label of [
      "全部英雄",
      "黑科技總覽",
      "AD轉AP",
      "大招冷卻",
      "坦轉AP",
      "心之鋼坦",
      "AP轉AD",
      "輔助輸出/盾",
      "穿甲消耗",
    ])
      expect(html).toContain(label);
  });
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
  it("keeps click-through crowns free of disabled actions and enables recording on demand", () => {
    const data = offerData(db, { ...analysis, reroll: true });
    const html = renderToStaticMarkup(
      <Cards hud data={data} confirm={() => {}} />,
    );
    expect(html.match(/crown-plate/g)).toHaveLength(4);
    for (const label of ["綜合評分最高", "可重骰", "Alt+4", "攻速特效"])
      expect(html).toContain(label);
    expect(html).not.toContain("<button");
    expect(html).not.toContain("勝率");
    const active = renderToStaticMarkup(
      <Cards hud data={{ ...data, interactive: true }} confirm={() => {}} />,
    );
    expect(active.match(/記錄此卡/g)).toHaveLength(4);
    expect(active).not.toContain("disabled");
  });
  it("shows sword and scope mechanics, including warnings without exposing raw rates", () => {
    const notes = [
      "拔劍＋射程聯動 · 保留滿額近戰加成且恢復射程（450）",
      "質變射程 · Q 強化普攻隨射程延伸",
      "技能距離不隨普攻延伸 · 實戰偏向娛樂",
      "遠程風箏／黃牌失靈 · 拔劍風險極高",
    ];
    const data = offerData(db, {
      ...analysis,
      best: 1115,
      cards: [1115, 1170, 1071, 1134].map((id, i) => ({
        ...analysis.cards[i]!,
        id,
        notes: [notes[i]],
        tier: i ? "A" : "高聯動三件組",
        winRate: 0.9234,
      })),
    });
    for (const hud of [false, true]) {
      const html = renderToStaticMarkup(
        <Cards hud={hud} data={data} confirm={() => {}} />,
      );
      for (const hint of notes) expect(html).toContain(hint);
      expect(html).toContain("高聯動三件組");
      expect(html).not.toMatch(/92\.34|92\.3%|0\.9234|勝率/);
      if (!hud) expect(html.match(/class="bad"/g)).toHaveLength(2);
    }
  });
  it("shows haste and conversion warnings without exposing augment win rates", () => {
    const notes = [
      "加速邊際遞減 · 缺乘算增傷，易變空有CD冇力",
      "沒收75%攻速 · 僅適合技能暴擊／雙槍",
      "全場高風險 · 僅安全長手考慮",
      "禁用大絕衝突",
    ];
    const data = offerData(db, {
      ...analysis,
      best: 1068,
      cards: [1068, 3018, 1325, 1004].map((id, i) => ({
        ...analysis.cards[i]!,
        id,
        notes: i === 3 ? [] : [notes[i]],
        conflict: i === 3 ? notes[i] : undefined,
        winRate: 0.9234,
      })),
    });
    for (const hud of [false, true]) {
      const html = renderToStaticMarkup(
        <Cards hud={hud} data={data} confirm={() => {}} />,
      );
      for (const hint of notes) expect(html).toContain(hint);
      expect(html).not.toMatch(/92\.34|92\.3%|0\.9234|勝率/);
      if (!hud) expect(html.match(/class="bad"/g)).toHaveLength(4);
    }
  });
  it.each([
    ["加速邊際效益", "優先直傷、穿透或暴擊乘算增傷"],
    ["一片歌手 · 加速轉乘算增傷", "每 10 點技能加速改為提高 7.5% 傷害"],
  ])("renders the %s breakpoint in both desktop builds", (title, rule) => {
    const a = {
      ...analysis,
      build: {
        ...analysis.build,
        decisions: [{ kind: "breakpoint" as const, title, rule }],
      },
    };
    for (const game of [selectDemo, liveDemo]) {
      const html = renderToStaticMarkup(
        <Work u={{ ...state, game, analysis: a }} />,
      );
      expect(html).toContain(title);
      expect(html).toContain(rule);
    }
  });
  it("keeps one 高聯動三件組 marker, reroll and the route on compact crowns", () => {
    const data = offerData(db, { ...analysis, reroll: true });
    data.cards[3]!.stat = { ...data.cards[3]!.stat, tier: "高聯動三件組" };
    const html = renderToStaticMarkup(
      <Cards
        hud
        confirm={() => {}}
        data={{
          ...data,
          hudMeta: {
            uiScale: 0.72,
            compact: true,
            anchor: "top_left",
            opacity: 0.88,
            collapsed: false,
          },
        }}
      />,
    );
    expect(html.match(/高聯動三件組/g)).toHaveLength(1);
    expect(html).toContain("可重骰");
    expect(html.match(/card-route switched/g)).toHaveLength(4);
    expect(html).not.toContain("crown-detail");
  });
  it("shows completion instead of an affordable seventh item in both shop views", () => {
    const owned = [3032, 3085, 3031, 6676, 3072, 3006];
    const game = { ...liveDemo, owned, gold: 3100 };
    const route = plan(db, [...owned.slice(0, 5), 2517], owned, game.gold);
    expect(route.every((step) => step.owned)).toBe(true);
    for (const collapsed of [false, true]) {
      const html = renderToStaticMarkup(
        <ShopHUD data={shopData(db, game, route, analysis, collapsed)} />,
      );
      expect(html).toContain("已完成");
      expect(html).not.toContain("可買");
      expect(html).not.toContain(db.item[2517].name);
    }
  });
  it("shows the next unowned item, warnings, gold and active hotkey in a single pill", () => {
    const data = shopData(db, liveDemo, steps, analysis, true);
    const step = steps[0];
    const render = (available: boolean) =>
      renderToStaticMarkup(
        <ShopHUD
          data={{
            ...data,
            healing: 2,
            ap: 68,
            steps: [{ ...step, owned: false, left: 450, available }],
          }}
        />,
      );
    const pill = render(false);
    for (const label of [
      "micro-pill",
      "差 450 G",
      "1,850 G",
      "AP 68%",
      "重傷",
      "Alt+B",
    ])
      expect(pill).toContain(label);
    expect(pill).not.toContain("shop-items");
    expect(render(true)).toContain("可買 · " + step.item.name);
  });
  it("renders the drawer with six build slots, three counters and the correct phase", () => {
    const path = plan(
      db,
      [3031, 6676, 3085, 3153, 3036, 3091],
      liveDemo.owned,
      liveDemo.gold,
    );
    for (const [game, badge] of [
      [liveDemo, "對戰中"],
      [{ ...liveDemo, dead: true }, "死亡購裝"],
      [{ ...liveDemo, time: 40 }, "開局購裝"],
    ] as const) {
      const data = shopData(db, game, path, analysis);
      const html = renderToStaticMarkup(
        <ShopHUD data={{ ...data, guard: path.map((s) => s.item) }} />,
      );
      for (const label of [
        "tactical-drawer",
        "暴擊射手",
        badge,
        "暴擊 50%",
        "攻速 2.43",
        "AD ",
      ])
        expect(html).toContain(label);
      expect(html.match(/width:30px/g)).toHaveLength(6);
      expect(html.match(/width:20px/g)).toHaveLength(3);
      expect(html).not.toContain("micro-pill");
    }
  });
  it("labels every settings group and marks the selected anchor on the map", () => {
    const html = renderToStaticMarkup(
      <Settings
        u={{
          ...state,
          frame: selectDemo,
          logs: [],
          config: {
            ...state.config,
            overlay_mode: "smart",
            minimap_flip: "auto",
            minimap_scale_override: 0,
            overlay_anchor: "top_right",
            overlay_scale: 1,
            overlay_opacity: 0.88,
            hud_key: "Alt+B",
          },
        }}
      />,
    );
    for (const label of [
      "局內浮窗顯示與安全區",
      "商店顯示",
      "商店位置",
      "浮窗大小",
      "背景不透明度",
      "固定精簡",
      "固定展開",
      "85%",
      "115%",
      "75%",
      "88%",
      "小地圖",
      "聊天",
      "技能與金幣",
      "左下",
      "右下縫隙",
      'data-anchor="top_right"',
    ])
      expect(html).toContain(label);
    expect(html.match(/aria-pressed="true"/g)).toHaveLength(7);
    for (const [anchor, note] of [
      ["bottom_hud", "預留小地圖空間"],
      ["bottom_left", "小地圖靠左時，商店會移到右下縫隙"],
    ] as const) {
      const rendered = renderToStaticMarkup(
        <Settings
          u={{
            ...state,
            frame: selectDemo,
            logs: [],
            config: {
              ...state.config,
              overlay_mode: "smart",
              overlay_anchor: anchor,
              overlay_scale: 1,
              overlay_opacity: 0.88,
              hud_key: "Alt+B",
            },
          }}
        />,
      );
      expect(rendered).toContain(`data-anchor="${anchor}"`);
      expect(rendered).toContain(note);
    }
  });
  it("offers the opposite life state in demo mode", () => {
    for (const dead of [true, false]) {
      const game = { ...liveDemo, dead };
      const html = renderToStaticMarkup(
        <Work u={{ ...state, game, demo: game }} />,
      );
      expect(html).toContain(dead ? "模擬存活精簡" : "模擬死亡展開");
    }
  });
  it("renders the shop and in-game surface with live gold", () => {
    const shopPayload = shopData(db, liveDemo, steps, analysis);
    const shop = renderToStaticMarkup(<ShopHUD data={shopPayload} />);
    const game = renderToStaticMarkup(
      <Work u={{ ...state, game: liveDemo, shopPayload, live: true }} />,
    );
    for (const html of [shop, game]) expect(html).toContain("1,850");
  });
});

describe("team timeline and bench advisor", () => {
  const pair = {
    family: "last-breath",
    headline: "墨菲特 R → 犽宿 R",
    timing: "T+1.35s · 落地前 0.15s",
    totalCcS: 2.35,
    gainS: 0.85,
    coveragePct: null,
    weight: 12,
    reliability: 0.95,
    steps: [
      { at: "T+0.00s", champId: 54, skill: "R", note: "擊飛命中" },
      { at: "T+1.35s", champId: 157, skill: "R", note: "目標仍在空中才接大" },
    ],
  };
  const timeline = {
    ...pair,
    family: "shockwave-bridge",
    headline: "奧莉安娜 E → 墨菲特 R → 奧莉安娜 R → 犽宿 R",
    steps: [
      { at: "T-0.20s", champId: 61, skill: "E", note: "先掛球" },
      pair.steps[0],
      { at: "T+0.00s", champId: 61, skill: "R", note: "越界前施放" },
      pair.steps[1],
    ],
  };
  const model: NonNullable<TeamPlan["teamComp"]> = {
    grade: "C",
    estimatedWr: 0.452,
    naiveAvgWr: 0.532,
    compDeltaPp: -8,
    damageSplit: { adPct: 90, apPct: 10 },
    capabilities: {
      frontline: 0,
      hardEngage: 0,
      sustainedDps: 5,
      marksman: 5,
      assassin: 0,
      waveclear: 4,
      sustainPeel: 0,
      poke: 2,
      tankShred: 0,
      antiAdTank: 0,
      antiApTank: 0,
      pureTankSupport: 0,
    },
    factors: [
      { kind: "penalty", label: "無前排 · 缺乏扛傷與進場空間", deltaPp: -6 },
    ],
  };
  const teamPlan: TeamPlan = {
    teamComp: model,
    matchup: null,
    timeline,
    activeCombos: [timeline, pair],
    antiWarnings: [
      {
        family: "stasis-burst",
        ids: [432, 54],
        note: "巴德 R 避開墨菲特已交大的目標",
        penalty: 4,
      },
    ],
    bestId: 157,
    shouldSwap: true,
    benchRanking: [
      {
        id: 157,
        projectedTeamWr: 0.534,
        teamWrDeltaPp: 8.2,
        individualWr: 0.505,
        projectedGrade: "A",
        totalScore: 88.25,
        deltaVsCurrent: 12.45,
        breakdown: { base: 13.25, comp: 7, combo: 22, anti: 4 },
        reasons: ["補物傷"],
        combos: [pair],
        warnings: [],
      },
    ],
  };
  beforeAll(() => vi.stubGlobal("location", { hash: "" }));
  afterAll(() => vi.unstubAllGlobals());
  const oath: MatchDecision = {
    kind: "kalista_oath",
    lockBadge: "3:00 後永久鎖定",
    title: "漆黑長矛 · 誓約者綁定推薦",
    subtitle: "漆黑長矛（3599）",
    urgent: true,
    hudCallout: "3:00 前立即結誓 · 妮可",
    options: [518, 32, 53, 350].map((id, i) => ({
      key: String(id),
      champId: id,
      label: db.champ[id].name,
      grade: i === 3 ? "避雷" : i ? "S" : "S+",
      score: 100 - i * 20,
      recommended: i === 0,
      avoid: i === 3,
      ready: null,
      reason: i === 3 ? "附身難觸發 W" : "依普攻射程落地",
      comboHeadline: [
        "妮可 R 預蓄 → 克黎思妲 R 命中",
        "克黎思妲 R 命中 → 阿姆姆 R",
        "布里茨 E → R → Q",
        null,
      ][i],
      comboTiming: ["T-1.25s 預蓄", "T+0.60s 連控 2.35s", "T+0.85s 擊飛", null][
        i
      ],
    })),
    warning: "請避開悠咪",
  };
  it("renders the ranked decision panel in select, loading and live without any placeholder on other heroes", () => {
    for (const decisions of [undefined, []])
      expect(
        renderToStaticMarkup(
          <PermanentDecisions db={db} plan={{ ...teamPlan, decisions }} />,
        ),
      ).toBe("");
    for (const game of [selectDemo, { ...liveDemo, loading: true }, liveDemo]) {
      const html = renderToStaticMarkup(
        <Work
          u={{
            ...state,
            game: { ...game, id: 429, team: [518, 32, 53, 350] },
            teamPlan: { ...teamPlan, decisions: [oath] },
          }}
        />,
      );
      expect(html.match(/class="permanent-decisions"/g)).toHaveLength(1);
      for (const value of [
        oath.title,
        oath.lockBadge,
        oath.subtitle,
        "立即確認",
        "#1 推薦",
        "S+",
        "#4",
        "避雷",
        "附身難觸發 W",
        "請避開悠咪",
        "T-1.25s 預蓄",
        "T+0.60s 連控 2.35s",
        "布里茨 E → R → Q",
      ])
        expect(html).toContain(value);
      expect(html.indexOf("T-1.25s")).toBeLessThan(html.indexOf("T+0.60s"));
      expect(html).toContain('alt="妮可"');
    }
  });
  it("distinguishes unknown, waiting and eligible Ornn inventory and hides the urgent tag outside the window", () => {
    const d: MatchDecision = {
      ...oath,
      kind: "ornn_upgrade",
      title: "活體鍛造",
      urgent: false,
      hudCallout: null,
      options: [true, false, null].map((ready, i) => ({
        ...oath.options[i],
        ready,
        comboTiming: null,
        comboHeadline: null,
      })),
    };
    const html = renderToStaticMarkup(
      <PermanentDecisions db={db} plan={{ ...teamPlan, decisions: [d] }} />,
    );
    expect(html.match(/可立即鍛造/g)).toHaveLength(1);
    expect(html.match(/待出傳說裝/g)).toHaveLength(1);
    expect(html).not.toContain("立即確認");
  });
  it.each([
    ["kayn_form", "紅凱 · 冥血族裔", null],
    ["khazix_evolve", "Lv6 W → Lv11 E → Lv16 R", null],
    ["sylas_spear", "偷取命運呼喚", 518],
    ["yuumi_best_friend", "第一波兵附身", 222],
  ] as const)(
    "renders %s with a portrait only for an ally choice",
    (kind, title, champId) => {
      const option = {
        ...oath.options[0],
        champId,
        label: title,
        comboTiming: null,
        comboHeadline: null,
      };
      const html = renderToStaticMarkup(
        <PermanentDecisions
          db={db}
          plan={{
            ...teamPlan,
            decisions: [{ ...oath, kind, title, options: [option] }],
          }}
        />,
      );
      expect(html).toContain(title);
      expect(html.includes("<img")).toBe(champId !== null);
    },
  );
  it("shows only timely decisions in the drawer and leaves the combat pill identical", () => {
    for (const urgent of [false, true])
      for (const hudCallout of [null, oath.hudCallout]) {
        const callout = shopDecision({
          ...teamPlan,
          decisions: [{ ...oath, urgent, hudCallout }],
        });
        const data = shopData(
          db,
          liveDemo,
          steps,
          analysis,
          false,
          "Alt+B",
          callout,
        );
        const render = (collapsed: boolean) =>
          renderToStaticMarkup(
            <ShopHUD
              data={{ ...data, dead: true, collapsed, updateVersion: "3.0.0" }}
            />,
          );
        const html = render(false);
        expect(html.includes("shop-decision")).toBe(!!hudCallout);
        expect(html.includes("shop-decision urgent")).toBe(
          !!hudCallout && urgent,
        );
        expect(html.includes("有新版")).toBe(!hudCallout);
        if (hudCallout) {
          expect(html.indexOf("shop-context")).toBeLessThan(
            html.indexOf(hudCallout),
          );
          expect(html.indexOf(hudCallout)).toBeLessThan(
            html.indexOf("shop-tactics"),
          );
        }
        expect(render(true)).toBe(
          renderToStaticMarkup(
            <ShopHUD
              data={{ ...data, decisionCallout: undefined, collapsed: true }}
            />,
          ),
        );
      }
  });
  it("shows four ordered steps, square portraits, CC gain, pairs and warnings in both phases", () => {
    for (const game of [selectDemo, liveDemo]) {
      const html = renderToStaticMarkup(
        <Work u={{ ...state, game, teamPlan }} />,
      );
      for (const label of [
        "最優連招時間軸",
        "連控 2.35s (+0.85s)",
        "隊伍技能聯動",
        "穩定",
        "Wiki 已覆核",
        "反配合防雷",
        "巴德 R 避開墨菲特",
        "越界前施放",
      ])
        expect(html).toContain(label);
      const strip = html.split('class="combo-strip"')[1].split("</ol>")[0];
      expect(strip.match(/T[+-]\d+\.\d\ds/g)).toEqual([
        "T-0.20s",
        "T+0.00s",
        "T+0.00s",
        "T+1.35s",
      ]);
      expect(strip.match(/icon square/g)).toHaveLength(4);
      expect(strip.match(/width:28px;height:28px/g)).toHaveLength(4);
      expect(html.includes("成隊最優")).toBe(game.phase === "select");
    }
  });
  it("renders projected and individual rates, factors and the weighted damage split", () => {
    const html = renderToStaticMarkup(<Work u={{ ...state, teamPlan }} />);
    for (const text of [
      "整隊預估勝率",
      "45.2%",
      "個人均勝 53.2%",
      "-8.0%",
      "模型推算",
      "無前排",
      "-6.0%",
      "物傷 90%",
      "魔傷 10%",
      "換後整隊勝率 / 變化",
      "53.4%",
      "+8.2%",
      "個人勝率",
      "50.5%",
    ])
      expect(html).toContain(text);
  });
  it("shows both 5-player rosters with counters and a plan while loading and live", () => {
    const matchup = {
      allyWinPct: 57.4,
      enemyWinPct: 42.6,
      allyComp: model,
      enemyComp: model,
      gameplan: "先補護甲",
      matchupFactors: [
        { kind: "bonus" as const, label: "護甲前排完克純物傷陣", deltaPp: 4 },
      ],
    };
    for (const loading of [true, false]) {
      const html = renderToStaticMarkup(
        <Work
          u={{
            ...state,
            game: { ...liveDemo, loading },
            teamPlan: { ...teamPlan, matchup },
          }}
        />,
      );
      const card = html.split('class="matchup"')[1].split("</section>")[0];
      expect(card.match(/icon square/g)).toHaveLength(10);
      for (const text of [
        "雙方陣容勝率對比",
        "57.4%",
        "42.6%",
        "開局打法提示",
        "先補護甲",
        "護甲前排",
        "+4.0%",
        "模型推算",
      ])
        expect(card).toContain(text);
      expect(html.includes("對戰載入中")).toBe(loading);
      expect(html.indexOf("雙方陣容勝率對比")).toBeLessThan(
        html.indexOf("敵方針對"),
      );
    }
  });
  it("keeps purchase decisions in the two desktop build views and out of the compact HUD", () => {
    const a = {
      ...analysis,
      build: {
        ...analysis.build,
        decisions: [
          {
            kind: "breakpoint" as const,
            title: "收集者 vs 穿透",
            rule: "護甲超過 64 選多明尼克",
          },
        ],
      },
    };
    for (const game of [selectDemo, liveDemo]) {
      const html = renderToStaticMarkup(
        <Work u={{ ...state, game, analysis: a }} />,
      );
      expect(html).toContain("護甲超過 64");
    }
    expect(
      renderToStaticMarkup(
        <ShopHUD data={shopData(db, liveDemo, steps, a, true)} />,
      ),
    ).not.toContain("護甲超過 64");
  });
  it("keeps score, swap delta, combo bonus and the threshold recommendation separate", () => {
    const html = renderToStaticMarkup(<Work u={{ ...state, teamPlan }} />);
    for (const label of [
      "成隊最優",
      "建議交換 · 犽宿",
      "聯動 +22.00",
      "88.25",
      "+12.45",
      "墨菲特 R → 犽宿 R · T+1.35s",
      "陣容 +7.00",
      "風險 -4.00",
    ])
      expect(html).toContain(label);
    const keep = renderToStaticMarkup(
      <Work u={{ ...state, teamPlan: { ...teamPlan, shouldSwap: false } }} />,
    );
    expect(keep).toContain("建議保留目前英雄");
  });
  it("keeps warnings visible without a viable chain, and avoids empty timeline labels", () => {
    const html = renderToStaticMarkup(
      <Work
        u={{
          ...state,
          game: liveDemo,
          teamPlan: { ...teamPlan, timeline: null, activeCombos: [] },
        }}
      />,
    );
    expect(html).toContain("反配合防雷");
    expect(html).not.toContain("最優連招時間軸");
    const difficult = { ...pair, reliability: 0.45, coveragePct: 100 };
    const zone = renderToStaticMarkup(
      <Work
        u={{
          ...state,
          game: liveDemo,
          teamPlan: {
            ...teamPlan,
            timeline: difficult,
            activeCombos: [difficult],
            antiWarnings: [],
          },
        }}
      />,
    );
    expect(zone).toContain("高難度 0.25s");
    expect(zone).toContain("覆蓋 100%");
    expect(zone).not.toContain("反配合防雷");
  });

  it("shows the slim update only in a dead expanded drawer without offers", () => {
    const data = shopData(db, liveDemo, steps, analysis);
    for (const dead of [true, false])
      for (const collapsed of [true, false])
        for (const hasOffer of [true, false]) {
          const html = renderToStaticMarkup(
            <ShopHUD
              data={{
                ...data,
                dead,
                collapsed,
                hasOffer,
                updateVersion: "3.1.0",
              }}
            />,
          );
          expect(html.includes("有新版 v3.1.0 · 賽後查看")).toBe(
            dead && !collapsed && !hasOffer,
          );
          expect(html).not.toContain("button");
        }
  });
});
