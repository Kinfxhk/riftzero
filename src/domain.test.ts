import { describe, it, expect } from "vitest";
import {
  aligned,
  choose,
  order,
  plan,
  num,
  pct,
  tier,
  modifiers,
  rankBench,
  selectDemo,
  liveDemo,
  threat,
  spellOrder,
  matchChampion,
  mergeReceipt,
  type DB,
  type Build,
  projectedBuild,
  styleParams,
} from "./domain";
import seed from "../src-tauri/snapshot.json";
const db = seed.db as unknown as DB;
describe("format", () => {
  it("does not invent missing rates", () => {
    expect(pct(undefined)).toBe("—");
    expect(pct(0.5471)).toBe("54.7%");
    expect(num(1850)).toBe("1,850");
  });
  it("maps the five tiers", () =>
    expect([1, 2, 3, 4, 5].map(tier)).toEqual(["S+", "S", "A", "B", "C"]));
  it("damage taken reverses buff polarity", () =>
    expect(
      modifiers(db.champ[222]).find((x) => x.label.includes("承受"))?.change,
    ).toBe(-5));
  it("keeps fractional AS", () =>
    expect(
      modifiers({ ...db.champ[222], balance: { total_as: 1.025 } })[0].change,
    ).toBe(2.5));
  it("matches both names", () => {
    expect(matchChampion(db.champ[222], "jInX")).toBe(true);
    expect(matchChampion(db.champ[222], "吉茵")).toBe(true);
  });
});
describe("selection", () => {
  it("rewards the missing frontline and scores self", () => {
    const out = rankBench(db, selectDemo);
    expect(out[0].c.id).toBe(223);
    expect(out[0].reasons).toContain("補前排");
    expect(out.length).toBe(6);
    expect(out.some((x) => x.c.id === 222)).toBe(true);
  });
  it("separates 450 and 2400", () =>
    expect(
      rankBench(db, { ...selectDemo, mode: "aram" }).map((x) => x.score),
    ).not.toEqual(rankBench(db, selectDemo).map((x) => x.score)));
  it("orders Flash and replaces invalid spells", () => {
    expect(spellOrder([11, 4], "D")).toEqual([4, 32]);
    expect(spellOrder([4, 6], "F")).toEqual([6, 4]);
  });
  it("does not toggle or evict", () => {
    expect(choose([1], 1)).toEqual([1]);
    expect(choose([1, 2, 3, 4], 5)).toEqual([1, 2, 3, 4]);
  });
});
describe("HUD", () => {
  it("replaces shop errors after a verified retry and keeps the verification time", () => {
    const failed = { id: 222, error: "failed" };
    const retry = { id: 222, method: "PUT", time: "10:05" };
    const verified = mergeReceipt(failed, retry);
    expect(verified.error).toBeUndefined();
    expect(
      mergeReceipt(verified, { id: 222, runes: "ok", time: "10:06" }),
    ).toMatchObject({ ...retry, runes: "ok" });
    expect(mergeReceipt(verified, failed)).toEqual(failed);
    expect(mergeReceipt(verified, { id: 54 })).toEqual({ id: 54 });
  });
  it("centers physical columns", () => {
    expect(aligned(1, 3)).toBe(50);
    expect([0, 1, 2, 3].map((i) => aligned(i, 4))).toEqual([
      12.5, 37.5, 62.5, 87.5,
    ]);
    expect(aligned(1, 3, [0.2, 0.48, 0.76])).toBe(48);
  });
  it("deduplicates ordered builds", () => {
    expect(order([3, 1], [1, 2])).toEqual([3, 1, 2]);
    expect(order([3, 1], [2], [2, 1, 3])).toEqual([2, 1, 3]);
  });
  it("credits owned components without double counting", () => {
    const x = plan(db, [3153], [1037, 1053], 1850)[0];
    expect(x.price).toEqual(
      db.item[3153].price - db.item[1037].price - db.item[1053].price,
    );
    expect(x.available).toBe(true);
  });
  it("owned is never offered for purchase", () =>
    expect(plan(db, [3031], [3031], 4000)[0].available).toBe(false));
  it("identifies visible enemy protections", () => {
    const x = threat(db, liveDemo.enemies!);
    expect(x.items).toContain(3157);
    expect(x.healing).toBeGreaterThan(1);
    expect(threat(db, []).ap).toBeNull();
  });
});

describe("playstyle scope and shop projection", () => {
  it("keeps an explicit choice on team refresh and resets across heroes or matches", () => {
    const { scope } = styleParams(selectDemo, 222, "mayhem");
    const choice = { scope, style: "onhit" as const };
    expect(
      styleParams(
        { ...liveDemo, matchScope: selectDemo.generation },
        222,
        "mayhem",
        choice,
      ).style,
    ).toBe("onhit");
    expect(
      styleParams({ ...selectDemo, team: [54] }, 222, "mayhem", choice),
    ).toMatchObject({ style: "onhit", team: [54] });
    expect(styleParams(selectDemo, 54, "mayhem", choice)).toMatchObject({
      style: "auto",
      team: [],
    });
    expect(
      styleParams({ ...selectDemo, generation: 999 }, 222, "mayhem", choice)
        .style,
    ).toBe("auto");
    expect(styleParams(selectDemo, 222, "aram", choice).style).toBe("auto");
  });
  it("uses projected boots, core and late items without carrying over old build rates", () => {
    const base = seed.details[54].mayhem as unknown as Build;
    const result = projectedBuild(base, {
      activeStyle: {
        id: "tank",
        label: "護甲坦克",
        mode: "manual",
        reason: "手動切換流派",
      },
      build: {
        path: [3084, 2502, 3075, 3110],
        boots: [3047],
        counter: [3065],
        crit: 0,
        capped: false,
        notes: [],
      },
      cards: [],
      tie: false,
      reroll: false,
    });
    expect(result).toMatchObject({
      core: [3084, 2502, 3075],
      late: [3110],
      boots: [3047],
      counter: [3065],
    });
    expect(result.games).toBeUndefined();
    expect(result.coreWr).toBeUndefined();
    expect(base.core[0]).toBe(3118);
  });
});
