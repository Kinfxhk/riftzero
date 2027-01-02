// @vitest-environment happy-dom
import { afterEach, beforeEach, it, expect, vi } from "vitest";
import { act, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { TimerStrip, PlaystyleSelector, Hero, Work } from "./work";
import { MinimapHUD } from "./visuals";
import { type Locale, LOCALES, setLocale } from "./i18n";
import { Settings, LanguageSelect, LazyExplorer, StyleSettings } from "./pages";
import { useRift, type Ready } from "./useRift";
import {
  selectDemo,
  type MapTimers,
  type StyleHealth,
  type StyleId,
} from "./domain";
import seed from "../src-tauri/snapshot.json";
import catalog from "../src-tauri/src/advisor/offmeta.json";
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

function health(status: StyleHealth["status"]) {
  return {
    status,
    summary: status === "weak" ? "本版偏弱" : "樣本",
    syncAllowed: status !== "invalid",
    autoEligible: status === "strong" || status === "viable",
    freshness: "live",
    patch: "16.24",
  };
}
const list = [
  ["crit", "暴擊射手", "strong"],
  ["onhit", "攻速特效", "viable"],
  ["ult_haste", "主R大招流", "weak"],
  ["ap_burst", "AP 爆發", "unobserved"],
  ["tank", "護甲坦克", "invalid"],
] as const;
const playstyles = list.map(([id, label, status]) => ({
  id,
  label,
  health: health(status),
}));
function state(
  policy = "balanced",
  custom_styles: Record<string, StyleId> = {},
) {
  return {
    current: 22,
    game: { ...selectDemo, id: 22 },
    activeMode: "mayhem",
    mode: "mayhem",
    evaluated: true,
    db: seed.db,
    config: { offmeta_policy: policy, custom_styles },
    offmetaIndex: catalog,
    analysis: {
      cards: [],
      playstyles,
      activeStyle: { ...playstyles[0], reason: "版本主流" },
    },
    selectStyle: vi.fn(),
    update: vi.fn(),
    inspectBuild: vi.fn(),
    applyToMatch: vi.fn(),
  } as unknown as Ready;
}
let node: HTMLDivElement, root: Root;
beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  node = document.createElement("div");
  document.body.appendChild(node);
  root = createRoot(node);
});
afterEach(() => {
  act(() => root.unmount());
  node.remove();
  vi.unstubAllGlobals();
  vi.resetAllMocks();
});
const render = (view: ReactNode) => act(async () => root.render(view));
const button = (label: string) =>
  Array.from(node.querySelectorAll("button")).find((b) =>
    b.textContent?.includes(label),
  )!;
const click = (label: string) => act(() => button(label).click());
it("expands balanced styles, disables only invalid and returns to auto", async () => {
  const u = state();
  await render(<PlaystyleSelector u={u} />);
  expect(button("主R")).toBeUndefined();
  expect(button("護甲坦克").disabled).toBe(true);
  click("更多玩法 (+2)");
  expect(button("AP 爆發").textContent).toContain("娛樂");
  click("主R");
  click("自動");
  expect(u.selectStyle).toHaveBeenNthCalledWith(1, "ult_haste");
  expect(u.selectStyle).toHaveBeenNthCalledWith(2, "auto");
  click("收起玩法");
  expect(button("主R")).toBeUndefined();
});
it("expands explore and hides risky styles in strict unless already active", async () => {
  await render(<PlaystyleSelector u={state("explore")} />);
  expect(button("主R").textContent).toContain("偏弱");
  expect(button("更多玩法")).toBeUndefined();
  const u = state("strict");
  await render(<PlaystyleSelector u={u} />);
  expect(button("主R")).toBeUndefined();
  expect(button("更多玩法")).toBeUndefined();
  u.analysis.activeStyle = {
    ...u.analysis.activeStyle!,
    ...u.analysis.playstyles![2],
    reason: "依已買裝備延續",
  };
  await render(<PlaystyleSelector u={u} />);
  expect(node.textContent).toContain("仍可自由遊玩並同步商店");
  expect(button("主R大招流")).toBeDefined();
});
it("pins and unpins just this champion and queue", async () => {
  const u = state("balanced", { "aram:22": "onhit" });
  await render(<PlaystyleSelector u={u} />);
  click("設為預設");
  expect(u.update).toHaveBeenCalledWith({
    custom_styles: { "aram:22": "onhit", "mayhem:22": "crit" },
  });
  u.config.custom_styles["mayhem:22"] = "crit";
  await render(<PlaystyleSelector u={u} />);
  click("已設為預設");
  expect(u.update).toHaveBeenLastCalledWith({
    custom_styles: { "aram:22": "onhit" },
  });
});
it("changes policy, identifies pins by name, removes one or clears all", async () => {
  const u = state("balanced", { "mayhem:22": "ult_haste", "aram:54": "tank" });
  await render(<StyleSettings u={u} />);
  click("自由探索");
  expect(u.update).toHaveBeenCalledWith({ offmeta_policy: "explore" });
  expect(node.textContent).toContain("主R大招流");
  expect(node.textContent).toContain("護甲坦克");
  click("移除");
  expect(u.update).toHaveBeenLastCalledWith({
    custom_styles: { "aram:54": "tank" },
  });
  click("全部清除");
  expect(u.update).toHaveBeenLastCalledWith({ custom_styles: {} });
  await render(<StyleSettings u={state()} />);
  expect(node.textContent).toContain("尚未設定個人預設流派");
});
it("shows apply only for the match champion in the same mode", async () => {
  const u = state();
  await render(<Hero u={u} c={u.db.champ[54]} manual />);
  expect(button("套用至本場")).toBeUndefined();
  expect(button("立即同步")).toBeUndefined();
  await render(<Hero u={u} c={u.db.champ[22]} manual />);
  click("套用至本場");
  expect(u.applyToMatch).toHaveBeenCalledOnce();
  await render(
    <Hero u={{ ...u, activeMode: "aram" }} c={u.db.champ[22]} manual />,
  );
  expect(button("套用至本場")).toBeUndefined();
});
it("loads visible uncached champions once, bounds concurrency, filters and cancels", async () => {
  const u = state();
  const rows: Element[] = [];
  let show: () => void;
  vi.stubGlobal(
    "IntersectionObserver",
    class {
      constructor(cb: IntersectionObserverCallback) {
        show = () =>
          cb(
            rows.map(
              (target) =>
                ({ target, isIntersecting: true }) as IntersectionObserverEntry,
            ),
            this as unknown as IntersectionObserver,
          );
      }
      observe(el: Element) {
        rows.push(el);
      }
      disconnect() {
        rows.length = 0;
      }
    },
  );
  const pending = new Map<number, (x: unknown) => void>();
  vi.mocked(invoke).mockImplementation(async (_cmd, args) => {
    const { action, ids } = args as { action: string; ids: number[] };
    if (action === "cached") return { 22: { ult_haste: health("weak") } };
    if (action === "load")
      return new Promise((resolve) => pending.set(ids[0], resolve));
  });
  await render(
    <LazyExplorer
      u={u}
      filter="tech"
      champs={[22, 21, 236, 29].map((id) => u.db.champ[id])}
    />,
  );
  expect(pending.size).toBe(0);
  expect(node.textContent).toContain("待評估");
  act(() => show());
  expect(pending.size).toBe(2);
  expect(pending.has(22)).toBe(false);
  await act(async () =>
    pending.get(21)!({
      21: { ap_burn: health("strong"), ult_haste: health("weak") },
    }),
  );
  expect(pending.size).toBe(3);
  await act(async () => {
    pending.get(236)!({ 236: { ap_burst: health("unobserved") } });
    pending.get(29)!({ 29: { ap_burst: health("weak") } });
  });
  expect(
    vi
      .mocked(invoke)
      .mock.calls.filter(
        ([, args]) => (args as { action: string }).action === "load",
      ),
  ).toHaveLength(3);
  click("本版推薦");
  expect(node.textContent).toContain("AP E灼燒");
  expect(node.textContent).not.toContain("主R大招流");
  click("偏弱慎選");
  expect(node.textContent).toContain("主R大招流");
  expect(node.textContent).not.toContain("AP E灼燒");
  click("娛樂實驗");
  expect(node.textContent).toContain("AP W消耗流");
  expect(node.textContent).not.toContain("主R大招流");
  click("全部");
  expect(node.textContent).toContain("主R大招流");
  expect(u.applyToMatch).not.toHaveBeenCalled();
  await render(null);
  expect(invoke).toHaveBeenLastCalledWith(
    "health_cache",
    expect.objectContaining({ action: "cancel" }),
  );
});

it("preserves the actual match choice while browsing, then applies only on request", async () => {
  const data = state("balanced", { "mayhem:22": "crit" });
  const writes: unknown[] = [];
  const evaluations: unknown[] = [];
  vi.mocked(invoke).mockImplementation(async (cmd, args) => {
    if (cmd === "bootstrap")
      return {
        config: { ...data.config, auto_sync: true },
        frame: { ...data.game, connected: true },
        offmetaIndex: catalog,
      };
    if (cmd === "catalog") return seed.db;
    if (cmd === "detail") return seed.details[22];
    if (cmd === "evaluate") {
      const { p } = args as { p: { style: StyleId } };
      evaluations.push(p);
      return {
        ...data.analysis,
        activeStyle: playstyles.find((s) => s.id === p.style) ?? playstyles[0],
        build: { path: [3031, 3085], notes: [] },
      };
    }
    if (cmd === "action") {
      writes.push(args);
      return { id: 22 };
    }
    return {};
  });
  let u!: Ready;
  function Controller() {
    u = useRift() as Ready;
    return null;
  }
  await render(<Controller />);
  expect(evaluations).toContainEqual(
    expect.objectContaining({
      custom_style: "crit",
      offmeta_policy: "balanced",
    }),
  );
  expect(
    vi.mocked(invoke).mock.calls.some(([cmd]) => cmd === "health_cache"),
  ).toBe(false);
  await act(async () => u.selectStyle("onhit"));
  const settle = () =>
    act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 300));
    });
  await settle();
  expect(writes).toHaveLength(1);
  const inspect = () =>
    act(async () => {
      u.setPage("tiers");
      u.inspectBuild(data.offmetaIndex.find((b) => b.champId === 22)!);
    });
  await inspect();
  expect(u.selectedStyle).toBe("ult_haste");
  await settle();
  await act(async () => u.setInspect(0));
  expect(u.selectedStyle).toBe("onhit");
  await settle();
  expect(writes).toHaveLength(1);
  await inspect();
  await act(async () => u.applyToMatch());
  await settle();
  expect(u.page).toBe("work");
  expect(writes).toHaveLength(2);
  expect(writes[1]).toMatchObject({
    cmd: "shop",
    p: { id: 22, style: "ult_haste" },
  });
});

it("shares update dismissal, manual checks and live threat controls with the HUD", async () => {
  const data = state();
  const { UpdateBanner, UpdateSettings } = await import("./updates");
  const { EnemyPanel } = await import("./work");
  const { ShopHUD } = await import("./visuals");
  const release = {
    available: true,
    latest: "2.10.0",
    url: "https://github.com/Kinfxhk/riftzero/releases/tag/v2.10.0",
    headline: "新版說明",
    checkedAt: 200,
  };
  vi.mocked(invoke).mockImplementation(async (cmd, args) => {
    if (cmd === "bootstrap")
      return {
        appVersion: "2.7.0",
        config: { ...data.config, check_updates: true },
        frame: {
          ...data.game,
          phase: "live",
          dead: true,
          enemies: [{ id: 51, owned: [3084] }],
        },
        offmetaIndex: catalog,
      };
    if (cmd === "catalog") return seed.db;
    if (cmd === "detail") return seed.details[22];
    if (cmd === "update_status") return release;
    if (cmd === "check_updates_now")
      return {
        ...release,
        latest: "2.11.0",
        url: release.url.replace("2.10.0", "2.11.0"),
      };
    if (cmd === "evaluate")
      return {
        ...data.analysis,
        pickedCount: 2,
        build: { path: [3032, 3031], notes: ["升級無盡 · 第2件無盡"], crit: 0 },
      };
    return {};
  });
  let u!: Ready;
  function View() {
    u = useRift() as Ready;
    if (!u.config) return null;
    return (
      <>
        <UpdateBanner u={u} />
        <UpdateSettings u={u} />
        <EnemyPanel u={u} />
        {u.shopPayload && <ShopHUD data={u.shopPayload} />}
      </>
    );
  }
  await render(<View />);
  expect(node.textContent).toContain("新版本可用 · v2.10.0");
  expect(node.textContent).toContain("目前 v2.7.0");
  expect(node.textContent).toContain("已記 2/4 · 升級無盡");
  expect(node.querySelector(".shop-update")).toBeTruthy();
  await click("前往下載更新");
  expect(invoke).toHaveBeenCalledWith("open_release_url", { url: release.url });
  await click("稍後提醒");
  expect(node.querySelector(".update-banner")).toBeNull();
  expect(node.querySelector(".shop-update")).toBeNull();
  await click("立即檢查更新");
  expect(node.textContent).toContain("新版本可用 · v2.11.0");
  await click("略過此版");
  expect(u.config.dismissed_version).toBe("2.11.0");
  expect(node.querySelector(".update-banner")).toBeNull();
  await click("恢復已略過版本");
  expect(node.querySelector(".update-banner")).toBeTruthy();
  await act(async () =>
    node
      .querySelector<HTMLButtonElement>('[aria-label="自動檢查更新"]')!
      .click(),
  );
  expect(u.config.check_updates).toBe(false);
  for (const label of ["敵方巨人", "敵方厚盾", "敵方吸血", "敵方雙防"])
    await click(label);
  expect(invoke).toHaveBeenCalledWith("evaluate", {
    p: expect.objectContaining({
      enemyThreats: { giant: true, heal: true, shield: true, resist: true },
      enemies: [{ id: 51, owned: [3084] }],
    }),
  });
  await click("敵方巨人");
  expect(u.enemyThreats.giant).toBe(false);
});
it("retries an unchanged failed sync and stops after success", async () => {
  const data = state();
  let attempts = 0;
  vi.mocked(invoke).mockImplementation(async (cmd) => {
    if (cmd === "bootstrap")
      return {
        config: { ...data.config, auto_sync: true },
        frame: { ...data.game, connected: true },
        offmetaIndex: catalog,
      };
    if (cmd === "catalog") return seed.db;
    if (cmd === "detail") return seed.details[22];
    if (cmd === "evaluate")
      return { ...data.analysis, build: { path: [3032, 3085], notes: [] } };
    if (cmd === "action")
      return ++attempts === 1
        ? { id: 22, error: "retry" }
        : { id: 22, method: "PUT" };
    return {};
  });
  let u!: Ready;
  function View() {
    u = useRift() as Ready;
    return null;
  }
  await render(<View />);
  await act(async () => u.selectStyle("crit"));
  for (const ms of [300, 1100, 320])
    await act(async () => {
      await new Promise((r) => setTimeout(r, ms));
    });
  expect(attempts).toBe(2);
});

it("clicking a demo bench swap recomputes the roster locally without an LCU action", async () => {
  const data = state();
  vi.mocked(invoke).mockImplementation(async (cmd, args) => {
    if (cmd === "bootstrap")
      return {
        config: data.config,
        frame: { ...selectDemo, phase: "idle", id: 0 },
        offmetaIndex: catalog,
      };
    if (cmd === "catalog") return seed.db;
    if (cmd === "detail")
      return seed.details[(args as { id: keyof typeof seed.details }).id];
    if (cmd === "evaluate")
      return { cards: [], build: { path: [], notes: [], crit: 0 } };
    if (cmd === "team_plan") {
      const { myId, bench } = (args as { p: { myId: number; bench: number[] } })
        .p;
      return {
        bestId: 54,
        shouldSwap: myId !== 54,
        activeCombos: [],
        antiWarnings: [],
        benchRanking: [myId, ...bench].map((id) => ({
          id,
          projectedTeamWr: id === 54 ? 0.534 : 0.452,
          teamWrDeltaPp: id === myId ? 0 : 8.2,
          individualWr: 0.505,
          projectedGrade: "A",
          reasons: [],
          warnings: [],
          combos: [],
          totalScore: 50,
          deltaVsCurrent: 0,
          breakdown: { base: 0, comp: 0, combo: 0, anti: 0 },
        })),
      };
    }
    return {};
  });
  let u!: Ready;
  function View() {
    u = useRift() as Ready;
    return u.demo ? <Work u={u} /> : null;
  }
  await render(<View />);
  await act(async () => u.enter("select"));
  expect(node.querySelector(".current .bench-score")?.textContent).toContain(
    "45.2%",
  );
  await act(async () => button("交換").click());
  expect(u.demo?.id).toBe(54);
  expect(u.demo?.bench).toContain(222);
  expect(node.querySelector(".current .bench-score")?.textContent).toContain(
    "53.4%",
  );
  expect(vi.mocked(invoke).mock.calls.some(([cmd]) => cmd === "action")).toBe(
    false,
  );
});

const timers: MapTimers = {
  minimapScale: 1,
  flipLeft: false,
  inhibs: [
    { key: "inhib_blue", u: 0.245, v: 0.755, state: "alive", remaining: 0 },
    {
      key: "inhib_red",
      u: 0.76,
      v: 0.255,
      state: "respawning",
      remaining: 14.1,
    },
  ],
  relics: [
    {
      key: "relic_blue_inner",
      slot: "blue_inner",
      u: 0.382,
      v: 0.695,
      state: "initial",
      remaining: 45,
    },
    {
      key: "relic_blue_outer",
      slot: "blue_outer",
      u: 0.485,
      v: 0.61,
      state: "ready",
      remaining: 0,
    },
    {
      key: "relic_red_outer",
      slot: "red_outer",
      u: 0.56,
      v: 0.545,
      state: "respawning",
      remaining: 92.5,
    },
    {
      key: "relic_red_inner",
      slot: "red_inner",
      u: 0.695,
      v: 0.382,
      state: "respawning",
      remaining: 9,
    },
  ],
};

it("renders active minimap badges only, with independent imminent colors and exact coordinates", async () => {
  await render(<MinimapHUD data={timers} />);
  expect(node.querySelectorAll("g")).toHaveLength(4);
  expect(node.querySelector('[data-key="inhib_blue"]')).toBeNull();
  expect(node.querySelector('[data-key="relic_blue_outer"]')).toBeNull();
  expect(node.querySelector('[data-phase="critical"]')?.textContent).toBe(
    "0:15",
  );
  expect(node.querySelector('[data-phase="imminent"]')?.textContent).toBe(
    "0:09",
  );
  expect(
    node
      .querySelector('[data-key="relic_red_outer"]')
      ?.getAttribute("transform"),
  ).toBe("translate(560 545)");
  expect(node.textContent).toContain("1:33");
  const data = {
    ...timers,
    inhibs: timers.inhibs.map((t, i) => ({
      ...t,
      state: "respawning" as const,
      remaining: i ? 15 : 30,
    })),
  };
  await render(<MinimapHUD data={data} />);
  expect(node.querySelector('[data-phase="warning"]')?.textContent).toBe(
    "0:15",
  );
  expect(
    node.querySelector('[data-key="inhib_blue"]')?.getAttribute("data-phase"),
  ).toBe("normal");
  const rects = Array.from(node.querySelectorAll("g")).map((g) => {
    const [x, y] = g
      .getAttribute("transform")!
      .match(/[\d.]+/g)!
      .map(Number);
    const r = g.querySelector("rect")!;
    return {
      x,
      y,
      w: Number(r.getAttribute("width")),
      h: Number(r.getAttribute("height")),
    };
  });
  for (const [i, a] of rects.entries())
    for (const b of rects.slice(i + 1)) {
      expect(
        Math.abs(a.x - b.x) > (a.w + b.w) / 2 ||
          Math.abs(a.y - b.y) > (a.h + b.h) / 2,
      ).toBe(true);
    }
});
it("keeps all six objectives on desktop and sends manual pickups and clears by slot", async () => {
  vi.mocked(invoke).mockResolvedValue(undefined);
  await render(<TimerStrip timers={timers} log={vi.fn()} />);
  expect(node.textContent).toContain("存活");
  expect(node.textContent).toContain("就緒");
  expect(node.textContent).toContain("1:33");
  expect(node.querySelectorAll("button")).toHaveLength(4);
  expect(button("藍內").disabled).toBe(true);
  click("藍外");
  click("紅內");
  expect(invoke).toHaveBeenNthCalledWith(1, "trigger_relic", {
    slot: "blue_outer",
  });
  expect(invoke).toHaveBeenNthCalledWith(2, "trigger_relic", {
    slot: "red_inner",
  });
});
it("saves minimap position, timer toggle and keyboard scale adjustments", async () => {
  const u = state();
  u.frame = selectDemo;
  u.logs = [];
  Object.assign(u.config, {
    minimap_flip: "auto",
    minimap_timers: true,
    minimap_scale_override: 1.25,
    overlay_scale: 1,
  });
  await render(<Settings u={u} />);
  const toggle = node.querySelector<HTMLButtonElement>(
    '[aria-label="小地圖計時浮窗（兵營＋補血包）"]',
  )!;
  expect(toggle.getAttribute("aria-checked")).toBe("true");
  act(() => toggle.click());
  expect(u.update).toHaveBeenCalledWith({ minimap_timers: false });
  click("左下");
  expect(u.update).toHaveBeenCalledWith({ minimap_flip: "left" });
  const range = node.querySelector<HTMLInputElement>('input[type="range"]')!;
  expect([range.min, range.max, range.value]).toEqual(["0.6", "3", "1.25"]);
  act(() => {
    range.value = "1.75";
    range.dispatchEvent(
      new KeyboardEvent("keyup", { bubbles: true, key: "ArrowRight" }),
    );
  });
  expect(u.update).toHaveBeenCalledWith({ minimap_scale_override: 1.75 });
  click("自動讀取遊戲設定");
  expect(u.update).toHaveBeenCalledWith({ minimap_scale_override: 0 });
});

it("routes live timers to a click-through overlay, then hides it independently of the desktop", async () => {
  const data = state();
  vi.mocked(invoke).mockImplementation(async (cmd) => {
    if (cmd === "bootstrap")
      return {
        config: { ...data.config, minimap_timers: true, shop_hud: false },
        frame: { ...data.game, phase: "live", timers },
        offmetaIndex: catalog,
      };
    if (cmd === "catalog") return seed.db;
    if (cmd === "detail") return seed.details[22];
    if (cmd === "evaluate")
      return { ...data.analysis, build: { path: [3032], notes: [] } };
    return {};
  });
  let u!: Ready;
  function View() {
    u = useRift() as Ready;
    return u.game.timers ? (
      <TimerStrip timers={u.game.timers} log={u.log} />
    ) : null;
  }
  await render(<View />);
  const sent = () =>
    vi
      .mocked(invoke)
      .mock.calls.filter(
        ([cmd, args]) =>
          cmd === "hud" &&
          (args as { label: string }).label === "overlay-minimap",
      )
      .at(-1)?.[1];
  expect(sent()).toMatchObject({ interactive: false, payload: timers });
  await act(async () => u.update({ minimap_timers: false }));
  expect(sent()).toMatchObject({ interactive: false, payload: null });
  expect(node.textContent).toContain("就緒");
});

it("reloads the selected catalog and diagnostics from either language selector", async () => {
  let saved: Locale = "zh-TW";
  let app!: Ready;
  vi.mocked(invoke).mockImplementation(async (cmd, args) => {
    if (cmd === "save")
      saved = (args as { config: { locale: Locale } }).config.locale;
    if (cmd === "bootstrap")
      return {
        config: { locale: saved },
        ocr: "OCR-" + saved,
        frame: { ...selectDemo, id: 0, phase: "idle" },
        offmetaIndex: [],
      };
    if (cmd === "catalog") return { ...seed.db, locale: saved };
    return {};
  });
  function View() {
    app = useRift() as Ready;
    if (!app.config || !app.db) return null;
    return (
      <>
        <LanguageSelect compact u={app} />
        <LanguageSelect u={app} />
      </>
    );
  }
  try {
    await render(<View />);
    for (const [i, { tag }] of [...LOCALES.slice(1), LOCALES[0]].entries()) {
      const selector = node.querySelectorAll("select")[i % 2];
      await act(async () => {
        selector.value = tag;
        selector.dispatchEvent(new Event("change", { bubbles: true }));
      });
      expect(saved).toBe(tag);
      expect(app.db.locale).toBe(tag);
      expect(app.ocr).toBe("OCR-" + tag);
      expect(document.documentElement.lang).toBe(tag);
      expect(document.documentElement.dataset.locale).toBe(tag);
      expect(
        Array.from(node.querySelectorAll("select"), (x) => x.value),
      ).toEqual([tag, tag]);
    }
  } finally {
    setLocale();
  }
});

it("previews the loading HUD offline, respects the switch and hides it at spawn", async () => {
  const data = state();
  vi.mocked(invoke).mockImplementation(async (cmd) => {
    if (cmd === "bootstrap")
      return {
        config: {
          ...data.config,
          loading_hud: true,
          shop_hud: true,
          minimap_timers: true,
        },
        frame: data.game,
        offmetaIndex: [],
      };
    if (cmd === "catalog") return seed.db;
    if (cmd === "detail") return seed.details[222];
    if (cmd === "evaluate")
      return { ...data.analysis, build: { path: [3032], notes: [], crit: 0 } };
    if (cmd === "team_plan") return { matchup: { allyWinPct: 56.4 } };
    return {};
  });
  let u!: Ready;
  function View() {
    u = useRift() as Ready;
    return null;
  }
  await render(<View />);
  const sent = (label: string) =>
    vi
      .mocked(invoke)
      .mock.calls.filter(
        ([cmd, args]) =>
          cmd === "hud" && (args as { label: string }).label === label,
      )
      .at(-1)?.[1];
  await act(async () => u.enter("loading"));
  expect(u.preview).toBe(true);
  expect(sent("overlay-loading")).toMatchObject({
    interactive: false,
    payload: { matchup: { allyWinPct: 56.4 } },
  });
  for (const label of ["overlay-shop", "overlay-augment", "overlay-minimap"])
    expect(sent(label)).toMatchObject({ payload: null });
  await act(async () => u.update({ loading_hud: false }));
  expect(sent("overlay-loading")).toMatchObject({ payload: null });
  await act(async () => u.update({ loading_hud: true }));
  await act(async () => u.enter("live"));
  expect(sent("overlay-loading")).toMatchObject({ payload: null });
});
