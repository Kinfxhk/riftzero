import { bands } from "../data/mayhem.json";
export { bands };
export const ordinaryLevels = [3, 7, 11, 15] as const;
export const isUpgrade = (id: number) => id >= 3170 && id <= 3173;
export const ordinary = (id: number) =>
  id > 0 && !isUpgrade(id) && ![2109, 1343, 3176].includes(id);
export const stickerNames = [
  "Aphelios",
  "Ezreal",
  "Kayn",
  "K’Sante",
  "Sett",
  "Yone",
];
export const emptyMatch = () => ({
  headliner: "",
  photocards: 0,
  level: 18,
  bonus_offer: false,
  bonus_id: 0,
  pentakill: [] as number[],
  seen_offer_ids: [] as number[],
  rerolled_slots: [] as number[],
  offer_gold: [] as number[],
  stickers: [] as string[],
  collected: [] as string[],
});
export type MatchRules = ReturnType<typeof emptyMatch>;
export function capacity(m: MatchRules, level = m.level) {
  return (
    ordinaryLevels.length +
    Number(
      (m.headliner === "Superfans" && level >= 21) ||
        (m.headliner === "K/DA" && m.photocards === 4),
    )
  );
}
export function upgrade(m: MatchRules, id: number, level = m.level) {
  const at = m.pentakill.indexOf(id);
  if (at !== -1) return { ...m, pentakill: m.pentakill.slice(0, at) };
  if (
    !isUpgrade(id) ||
    (!m.pentakill.length && id === 3173) ||
    m.pentakill.length >= (level >= 18 ? 2 : 1)
  )
    return m;
  return { ...m, headliner: "Pentakill", pentakill: [...m.pentakill, id] };
}
export function replaceSlot(m: MatchRules, ids: number[], i: number) {
  if (!ids[i] || m.rerolled_slots.includes(i)) return m;
  return {
    ...m,
    rerolled_slots: [...m.rerolled_slots, i],
    seen_offer_ids: [...new Set([...m.seen_offer_ids, ids[i]])],
    offer_gold: m.offer_gold.map((g, j) => (i === j ? 0 : g)),
    stickers: m.stickers.map((s, j) => (i === j ? "" : s)),
  };
}
export function finishOffer(m: MatchRules, ids: number[], i: number) {
  const sticker = m.headliner === "HEARTSTEEL" && m.stickers[i];
  return {
    ...m,
    bonus_offer: false,
    bonus_id: m.bonus_offer ? (ids[i] ?? 0) : m.bonus_id,
    seen_offer_ids: [
      ...new Set([...m.seen_offer_ids, ...ids.filter(ordinary)]),
    ],
    rerolled_slots: [],
    offer_gold: [],
    stickers: [],
    collected: sticker ? [...m.collected, sticker] : m.collected,
  };
}

// Editing a manual transcription moves the attached rewards and reroll flags
// with the card. It does not spend a reroll.
export function removeSlot(m: MatchRules, i: number) {
  const move = <T>(xs: T[]) => {
    const copy = xs.slice();
    copy.splice(i, 1);
    return copy;
  };
  return {
    ...m,
    offer_gold: move(m.offer_gold),
    stickers: move(m.stickers),
    rerolled_slots: m.rerolled_slots
      .filter((v) => v !== i)
      .map((v) => (v > i ? v - 1 : v)),
  };
}
