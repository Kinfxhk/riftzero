// Rebuild with node scripts/item-groups.mjs. Review mode overrides at each patch.
import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";

const patch = "16.24";
const version = patch + ".1";
async function read(url) {
  const response = await fetch(url, { signal: AbortSignal.timeout(90000) });
  if (!response.ok) throw Error(url + " HTTP " + response.status);
  return response.json();
}
const [bin, { data, version: published }] = await Promise.all([
  read(`https://raw.communitydragon.org/${patch}/game/items.cdtb.bin.json`),
  read(
    `https://ddragon.leagueoflegends.com/cdn/${version}/data/en_US/item.json`,
  ),
]);
assert.equal(published, version);
const groups = {};
for (const [key, value] of Object.entries(bin).sort(([a], [b]) =>
  a < b ? -1 : a > b ? 1 : 0,
)) {
  if (value.mMaxGroupOwnable === 1) groups[key] = [];
}
for (const item of Object.values(bin)) {
  if (item.__type !== "ItemData" || !item.itemID) continue;
  for (const group of item.mItemGroups ?? []) groups[group]?.push(item.itemID);
}
for (const members of Object.values(groups)) members.sort((a, b) => a - b);
// Map 12 includes several variants. Mayhem exclusives from the mode's Items
// table. Hubris 126697 is the shared Howling Abyss version.
const quests = [
  { pick: 2141, reward: 226668, parts: [3074, 6698, 3748] },
  { pick: 1361, reward: 223069, parts: [3068, 6664] },
  { pick: 1156, reward: 228002, parts: [3089, 3157] },
];
const mayhemOnly = [
  1111,
  3039,
  6032,
  123430,
  124011,
  220008,
  223084,
  994403,
  ...quests.map((q) => q.reward),
];
const special = {},
  recipes = {},
  purchases = [],
  legendary = [],
  boots = [];
for (const [key, row] of Object.entries(data)) {
  const id = Number(key);
  if (row.specialRecipe && !row.gold.purchasable)
    special[id] = row.specialRecipe;
  if (!row.maps[12] || id >= 770000) continue;
  const item = bin["Items/" + id];
  // A used Seeker's Armguard is hidden. Its linked spell identifies the
  // unspent component still used by the Zhonya recipe.
  const source = item?.mRequiredBuffCurrencyName?.match(/^Item(\d+)$/);
  if (item?.mItemDataAvailability?.mHidefromAll && source) {
    assert.equal(bin["Items/" + source[1]].spellName, source[0]);
    special[id] = Number(source[1]);
  }
  if (row.tags.includes("Boots")) boots.push(id);
  if (row.from) recipes[id] = row.from.map(Number);
  // Exclude conditional rewards, Arena Heartsteel, free abilities and Mejai's.
  if (
    row.gold.purchasable &&
    row.gold.total > 0 &&
    row.inStore !== false &&
    item?.mItemDataAvailability?.mInStore === true &&
    !item.mItemDataAvailability.mHidefromAll &&
    !item.mRequiredSpellName &&
    ![3041, 6032, 223084].includes(id)
  )
    purchases.push(id);
  if (
    item?.epicness === 5 &&
    (purchases.includes(id) || special[id]) &&
    !boots.includes(id)
  )
    legendary.push(id);
}
const evolving = [
  ...new Set(Object.values(special).filter((id) => legendary.includes(id))),
].sort((a, b) => a - b);
assert.equal(special[2421], 2420);
assert.deepEqual(evolving, [2526, 3003, 3004, 3119]);
for (const q of quests) {
  assert(bin["Items/" + q.reward]);
  assert(q.parts.every((id) => purchases.includes(id)));
}
assert(
  [3302, 8010].every((id) => groups["Items/ItemGroups/VoidPen"].includes(id)),
);
const output = {
  patch,
  version,
  groups,
  special,
  recipes,
  purchases,
  legendary,
  evolving,
  boots,
  mayhemOnly,
  quests,
};
await writeFile(
  new URL("../src-tauri/src/advisor/item-groups.json", import.meta.url),
  JSON.stringify(output) + "\n",
);
console.log(
  version,
  Object.keys(groups).length,
  "exclusive groups",
  purchases.length,
  "purchases",
  legendary.length,
  "legendaries",
);
