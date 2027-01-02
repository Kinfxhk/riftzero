import { expect, it } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import seed from "../src-tauri/snapshot.json";
import {
  bands,
  capacity,
  ordinary,
  ordinaryLevels,
  replaceSlot,
  removeSlot,
  finishOffer,
  emptyMatch,
  upgrade,
} from "./mayhem";
import { text, modifiers, type DB } from "./domain";
import { Balance } from "./visuals";
import { LOCALES, setLocale, t } from "./i18n";
const db = seed.db as unknown as DB;
it("separates ordinary selections, bonus unlocks and Pentakill", () => {
  expect(new Set(bands).size).toBe(13);
  expect(ordinaryLevels).toEqual([3, 7, 11, 15]);
  const bonus = finishOffer(
    { ...emptyMatch(), headliner: "K/DA", photocards: 4, bonus_offer: true },
    [1018, 1053, 1004],
    1,
  );
  expect(bonus.bonus_id).toBe(1053);
  expect(bonus.bonus_offer).toBe(false);
  for (const headliner of bands)
    expect(capacity({ ...emptyMatch(), headliner }, 20)).toBe(4);
  expect(capacity({ ...emptyMatch(), headliner: "K/DA", photocards: 4 })).toBe(
    5,
  );
  expect(capacity({ ...emptyMatch(), headliner: "Superfans" }, 21)).toBe(5);
  const first = upgrade(emptyMatch(), 3170, 3);
  expect(upgrade(first, 3173, 17)).toBe(first);
  expect(upgrade(first, 3173, 18).pentakill).toEqual([3170, 3173]);
  expect([3170, 1018, 1022, 1041].filter(ordinary)).toHaveLength(3);
  expect([1343, 2109, 3176, 3170, 3171, 3172, 3173].some(ordinary)).toBe(false);
});
it("carries only seen cards and collected stickers across offers", () => {
  const m = {
    ...emptyMatch(),
    headliner: "HEARTSTEEL",
    stickers: ["Kayn", "Sett"],
    offer_gold: [200, 350],
  };
  const offer = [1152, 1353, 1390];
  const replaced = replaceSlot(m, offer, 0);
  expect(removeSlot(replaced, 0).stickers).toEqual(["Sett"]);
  expect(removeSlot(replaced, 0).rerolled_slots).toEqual([]);
  expect(replaced.stickers[0]).toBe("");
  expect(replaced.offer_gold).toEqual([0, 350]);
  expect(replaceSlot(replaced, offer, 0)).toBe(replaced);
  const next = finishOffer(replaced, [1018, 1353, 1390], 1);
  expect(next.seen_offer_ids).toEqual([1152, 1018, 1353, 1390]);
  expect(next.collected).toEqual(["Sett"]);
  expect(next.rerolled_slots).toEqual([]);
});
it("resolves ranges, scaling and unknown spell parameters without template leakage", () => {
  expect(Object.values(db.aug).filter((a) => ordinary(a.id))).toHaveLength(237);
  for (const a of Object.values(db.aug))
    expect(text(a)).not.toMatch(/@|\{\{|%i:/);
  expect(text(db.aug[3051])).toContain("200–450%");
  expect(text(db.aug[3264])).toContain("25%");
  expect(text(db.aug[2134])).toContain("30%");
  expect(text(db.aug[1058])).toContain("1.25");
  expect(
    text({
      ...db.aug[1022],
      text: "@Test*100@%",
      mech: { dv: { Test: 0.1 }, curves: { Test: [0.1, 0.2, 0.3] } },
    }),
  ).toBe("10–30%");
});
for (const { tag } of LOCALES)
  it(tag + " separates Classic from Mayhem balance", () => {
    setLocale(tag);
    try {
      const ashe = db.champ[22];
      expect(modifiers(ashe, "aram")[0].change).toBe(5);
      expect(modifiers(ashe, "mayhem")).toEqual([]);
      const render = (id: number, mode: "aram" | "mayhem") =>
        renderToStaticMarkup(<Balance c={db.champ[id]} mode={mode} />);
      expect(render(22, "aram")).toContain("+5%");
      expect(render(22, "mayhem")).toContain(t(tag, "noModifiers"));
      expect(render(17, "mayhem")).toContain(t(tag, "abilityChanges"));
      expect(render(17, "aram")).not.toContain(t(tag, "abilityChanges"));
    } finally {
      setLocale();
    }
  });
