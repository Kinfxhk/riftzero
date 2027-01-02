import { describe, it, expect } from "vitest";
import {
  teamRequest,
  shopState,
  shopFingerprint,
  comboMetric,
  signed,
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
  visibleGuards,
  spellOrder,
  matchChampion,
  type DB,
  type Build,
  projectedBuild,
  styleParams,
} from "./domain";
import catalog from "../src-tauri/src/advisor/offmeta.json";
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
  it("retains roster order pending native projection", () => {
    const out = rankBench(db, {
      ...selectDemo,
      team: [22, 81, 51, 21],
      bench: [223, 54, 16, 99, 157],
    });
    expect(out[0].c.id).toBe(222);
    expect(out[0].reasons).toEqual([]);
    expect(out.length).toBe(6);
    expect(out.some((x) => x.c.id === 222)).toBe(true);
  });
  it("does not invent queue scores before native analysis", () =>
    expect(
      rankBench(db, { ...selectDemo, mode: "aram" }).map((x) => x.score),
    ).toEqual(rankBench(db, selectDemo).map((x) => x.score)));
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
  it("credits Tear once toward Diadem and accounts for full component slots", () => {
    expect(plan(db, [2530], [3070], 1850)[0]).toMatchObject({
      id: 2526,
      price: 1850,
      available: true,
    });
    const owned = [3032, 3085, 6676, 3072, 3006, 1018];
    const steps = plan(db, [2517, 3031, 3153], owned, 3100);
    expect(steps.map((x) => x.id)).toEqual([3031]);
    expect(steps[0]).toMatchObject({ price: 2900, available: true });
  });
  it("changes sync identity for each section, including skill-only and counter-only changes", () => {
    const b = seed.details["222"].mayhem as unknown as Build;
    for (const field of [
      "starter",
      "boots",
      "core",
      "late",
      "counter",
      "skills",
    ] as const) {
      expect(shopFingerprint({ ...b, [field]: [...b[field], 999] })).not.toBe(
        shopFingerprint(b),
      );
    }
    expect(shopFingerprint({ ...b })).toBe(shopFingerprint(b));
  });
  it("credits a spent Armguard as the same component in the shop", () => {
    expect(plan(db, [3157], [2421], 1650)[0]).toMatchObject({
      id: 3157,
      price: 1650,
      available: true,
    });
  });
  it("normalizes both sides of all Tear evolutions", () => {
    for (const [base, evolved] of [
      [3003, 3040],
      [3004, 3042],
      [3119, 3121],
      [2526, 2530],
    ]) {
      for (const id of [base, evolved]) {
        const steps = plan(db, [evolved, base], [id], 5000);
        expect(steps).toHaveLength(1);
        expect(steps[0]).toMatchObject({
          id: base,
          owned: true,
          price: 0,
          left: 0,
          available: false,
        });
      }
    }
  });
  it("spends a shared component only once and skips owned targets", () => {
    const shared = {
      ...db,
      item: {
        ...db.item,
        1: { ...db.item[3031], from: [1037] },
        2: { ...db.item[3031], from: [1037] },
      },
    };
    const full = db.item[3031].price,
      reduced = full - db.item[1037].price;
    expect(plan(shared, [1, 2], [1037]).map((x) => x.price)).toEqual([
      reduced,
      full,
    ]);
    expect(plan(shared, [1, 2], [1037, 1037]).map((x) => x.price)).toEqual([
      reduced,
      reduced,
    ]);
    expect(plan(shared, [1, 2], [1, 1037]).map((x) => x.price)).toEqual([
      0,
      reduced,
    ]);
  });
  it("owned is never offered for purchase", () =>
    expect(plan(db, [3031], [3031], 4000)[0].available).toBe(false));
  it("identifies visible enemy protections", () => {
    expect(visibleGuards(liveDemo.enemies!)).toContain(3102);
    expect(visibleGuards([])).toEqual([]);
  });
});

describe("playstyle scope and shop projection", () => {
  it("scopes a standard ARAM lock and projects the complete Lucian page", () => {
    const { scope } = styleParams(selectDemo, 236, "aram");
    const choice = { scope, style: "ap_burst" as const };
    expect(styleParams(selectDemo, 236, "aram", choice).style).toBe("ap_burst");
    expect(styleParams(selectDemo, 236, "mayhem", choice).style).toBe("auto");
    const b = catalog.find((b) => b.champId === 236)!;
    const result = projectedBuild(seed.details[236].aram as Build, {
      activeStyle: {
        id: choice.style,
        label: b.title,
        mode: "manual",
        reason: "手動切換流派",
        curated: true,
      },
      cards: [],
      tie: false,
      reroll: false,
      build: {
        ...b,
        path: [...b.core, ...b.late],
        counter: [3157],
        notes: [],
        crit: 0,
        capped: false,
      },
    });
    expect(result).toMatchObject({
      starter: b.starter,
      boots: b.boots,
      core: b.core,
      late: b.late,
      counter: [3157],
      skills: ["W", "E", "Q"],
      runes: b.runes,
    });
    expect(result.coreWr).toBeUndefined();
  });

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

describe("team planning", () => {
  it("buckets time and retains live metadata for each decision window", () => {
    const game = {
      ...liveDemo,
      id: 516,
      allies: [
        { id: 54, level: 12, owned: [3006], kills: 5, assists: 10, deaths: 3 },
      ],
    };
    for (const id of [429, 517, 516, 141, 121, 350]) {
      const key = (time: number) => teamRequest({ ...game, id, time }, "aram");
      for (const edge of [45, 120, 180, 600]) {
        expect(key(edge - 0.1)).not.toBe(key(edge));
        expect(key(edge)).toBe(key(edge + 1));
      }
      expect(JSON.parse(key(181))).toMatchObject({
        time: 180,
        phase: "live",
        allies: game.allies,
        level: 11,
        owned: game.owned,
      });
    }
    const key = teamRequest(game, "mayhem");
    for (const change of [
      { level: 14 },
      { owned: [3599] },
      { loading: true },
      { allies: [{ ...game.allies[0], owned: [3084] }] },
      { allies: [{ ...game.allies[0], kills: 6 }] },
    ]) {
      expect(teamRequest({ ...game, ...change }, "mayhem")).not.toBe(key);
    }
    expect(
      JSON.parse(teamRequest({ ...game, loading: true }, "mayhem")).phase,
    ).toBe("loading");
  });
  it("keys requests by the roster and queue without re-planning on live gold updates", () => {
    const key = teamRequest(selectDemo, "mayhem");
    expect(JSON.parse(key)).toEqual({
      mode: "mayhem",
      phase: "select",
      myId: 222,
      team: [21, 22, 51, 236],
      enemies: [],
      bench: [54, 57, 223, 69, 99],
    });
    for (const game of [
      { ...selectDemo, id: 157 },
      { ...selectDemo, team: [54] },
      { ...selectDemo, bench: [69] },
    ])
      expect(teamRequest(game, "mayhem")).not.toBe(key);
    expect(teamRequest(selectDemo, "aram")).not.toBe(key);
    expect(teamRequest({ ...selectDemo, phase: "idle" }, "aram")).toBe("");
    expect(
      teamRequest({ ...liveDemo, gold: 1287, bench: [99] }, "mayhem"),
    ).toBe(teamRequest(liveDemo, "mayhem"));
    const liveKey = teamRequest(liveDemo, "mayhem");
    expect(JSON.parse(liveKey).enemies).toEqual([5, 14, 21, 22, 51]);
    expect(
      teamRequest(
        {
          ...liveDemo,
          enemies: [...liveDemo.enemies!]
            .reverse()
            .map((e) => ({ ...e, owned: [] })),
          team: [...liveDemo.team!].reverse(),
        },
        "mayhem",
      ),
    ).toBe(liveKey);
    expect(teamRequest({ ...liveDemo, enemies: [] }, "mayhem")).not.toBe(
      liveKey,
    );
    expect(liveDemo.team).toEqual(expect.arrayContaining([54, 61, 157]));
    for (const id of selectDemo.bench!)
      expect(seed.details).toHaveProperty(String(id));
  });
  it("uses the native bench order, exact deltas and warnings instead of re-scoring", () => {
    const rows = [69, 222].map((id, i) => ({
      id,
      projectedTeamWr: i ? 0.49 : 0.53,
      teamWrDeltaPp: i ? 0 : 4,
      individualWr: 0.51,
      projectedGrade: "A" as const,
      totalScore: 73.25 - i * 4,
      deltaVsCurrent: i ? 0 : 4,
      breakdown: { base: 3.25 - i * 4, comp: 7, combo: 15, anti: 2 },
      reasons: ["補法傷"],
      combos: [],
      warnings: [
        {
          family: "wake",
          ids: [142, 222] as [number, number],
          note: "先停普攻",
          penalty: 2,
        },
      ],
    }));
    const result = rankBench(db, selectDemo, {
      teamComp: null,
      matchup: null,
      bestId: 69,
      shouldSwap: true,
      benchRanking: rows,
      timeline: null,
      activeCombos: [],
      antiWarnings: [],
    });
    expect(result.map((x) => x.c.id)).toEqual([69, 222]);
    expect(result[0].score).toBe(73.25);
    expect(result[0].ranking).toEqual(rows[0]);
    expect(signed(-0.72)).toBe("-0.72");
    expect(signed(4)).toBe("+4.00");
  });
  it("shows control gains and distinguishes zone coverage from CC", () => {
    const combo = {
      family: "zone",
      headline: "R",
      timing: "",
      steps: [],
      weight: 10,
      reliability: 0.9,
      coveragePct: null,
      totalCcS: 2.35,
      gainS: 0.85,
    };
    expect(comboMetric(combo)).toBe("連控 2.35s (+0.85s)");
    expect(comboMetric({ ...combo, coveragePct: 50 })).toBe("覆蓋 50%");
    expect(comboMetric({ ...combo, totalCcS: 0, gainS: 0 })).toBe("");
  });
});

describe("ARAM shop visibility", () => {
  it("switches smart mode at 45 seconds and on death, respawn and pin", () => {
    expect(shopState("smart", { time: 44.99 })).toBe("expanded");
    expect(shopState("smart", { time: 45, dead: false })).toBe("pill");
    expect(shopState("smart", { time: 80, dead: true })).toBe("expanded");
    expect(shopState("smart", { time: 95, dead: false })).toBe("pill");
    expect(shopState("smart", liveDemo, true)).toBe("expanded");
  });
  it("keeps manual expansion available when the living HUD is hidden", () => {
    expect(shopState("dead_only", liveDemo)).toBe("hidden");
    expect(shopState("dead_only", liveDemo, true)).toBe("expanded");
    expect(shopState("dead_only", { time: 45, dead: true })).toBe("expanded");
    expect(shopState("dead_only", { time: 0 })).toBe("expanded");
  });
  it("honors fixed preferences across life states", () => {
    for (const mode of ["pill", "expanded"] as const)
      for (const dead of [true, false])
        for (const time of [0, 45, 600])
          expect(shopState(mode, { dead, time }, true)).toBe(mode);
  });
});

it("credits basic boots once and projects the next quest part without losing the sixth slot", () => {
  const bootTiming = { itemId: 3006, afterLegendary: 1, reason: "test" };
  const projection = {
    path: [],
    notes: [],
    crit: 0,
    capped: false,
    bootTiming,
    finalSlots: [3006, 226668, 6333, 3072, 3814, 6665],
  };
  const purchases = [3074, 3006, 6698, 3748, 6333, 3072, 3814, 6665];
  const steps = plan(db, purchases, [1001, 3074], 800, projection);
  expect(steps.map((x) => x.id)).toEqual([3006, 6698, 6333, 3072, 3814, 6665]);
  expect(steps[0]).toMatchObject({
    price: 800,
    available: true,
    bootReason: "test",
  });
  expect(steps[1].quest).toContain(db.item[226668].name);
  expect(steps[5].blocked).toBeFalsy();
  expect(plan(db, purchases, [], 0, projection).map((x) => x.id)).toEqual([
    3074, 3006, 6333, 3072, 3814, 6665,
  ]);
});
