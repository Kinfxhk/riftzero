// @vitest-environment happy-dom
import { afterEach, beforeEach, it, expect, vi } from "vitest";
import { act, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { PlaystyleSelector, Hero } from "./work";
import { LazyExplorer, StyleSettings } from "./pages";
import { useRift, type Ready } from "./useRift";
import { selectDemo, type StyleHealth, type StyleId } from "./domain";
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
