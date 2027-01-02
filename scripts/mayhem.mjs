// Versioned Wiki overrides are a sparse layer on Classic. Explicit zero resets matter.
export function parseMayhem(raw, champions) {
  const names = Object.fromEntries(
    Object.entries(champions).map(([id, c]) => [c.name, id]),
  );
  const fields = {
    "Damage dealt": "dmg_dealt",
    "Damage received": "dmg_taken",
    "Ability haste": "ability_haste",
    Tenacity: "tenacity",
    "Total attack speed": "total_as",
    "Total attack speed increase": "total_as",
    "Healing done": "healing",
    "Shielding done": "shielding",
  };
  const changes = {};
  const body = raw
    .split("=== List of mode overrides ===")[1]
    .split("\nItems=")[0];
  for (const match of body.matchAll(
    /^\| \{\{ci\|([^}]+)\}\}\s*?\n([\s\S]*?)(?=^\|[-}])/gm,
  )) {
    const [, name, content] = match,
      id = names[name];
    if (!id || changes[id]) throw Error("Unmapped Mayhem champion " + name);
    let general = false;
    const row = { name, modifiers: {}, abilities: [] };
    for (let line of content.trim().split("\n")) {
      if (line.startsWith("|")) general = line.includes("Special modifiers");
      if (line.startsWith("| Special") || !line.replace(/^\|/, "").trim())
        continue;
      if (general) {
        const m = line.match(/^\* (.+?) changed to ([+-]?\d+)/);
        if (!m || !fields[m[1]]) throw Error("Unknown balance field " + line);
        const key = fields[m[1]];
        row.modifiers[key] =
          key === "ability_haste" ? +m[2] : Number((1 + m[2] / 100).toFixed(4));
      } else {
        line = line
          .replace(/^[|* ]+/, "")
          .replace(/'''/g, "")
          .replace(/\{\{ai\|([^|]+)\|[^}]+\}\}/g, "[$1]");
        while (/\{\{[^{}]*\}\}/.test(line))
          line = line
            .replace(
              /\{\{[^{}|]+\|([^{}|]+)([^{}]*)\}\}/g,
              (_, v, opt) => v + (opt.includes("key=%") ? "%" : ""),
            )
            .replace(/\{\{([^{}]+)\}\}/g, "$1");
        row.abilities.push(line);
      }
    }
    changes[id] = row;
  }
  const bands = [
    ...raw
      .split("=== Headliners ===")[1]
      .split("=== Items ===")[0]
      .matchAll(/^\|style=.*?<br>\{\{sbc\|([^}]+)\}\}/gm),
  ].map((m) => m[1]);
  if (!bands.length || !Object.keys(changes).length)
    throw Error("Mayhem schema changed");
  return { bands, changes };
}
export function gameOverrides(items, cass, kiwi) {
  const values = {};
  for (const id of [3153, 3142, 6631]) {
    const entry = items["Items/" + id].DataValuesModeOverride;
    values[id] = Object.fromEntries(
      ["ARAM", "Kiwi"].map((mode) => [
        mode,
        Object.fromEntries(
          entry[mode].DataValues.map((v) => [v.mName, +v.mValue.toFixed(5)]),
        ),
      ]),
    );
  }
  const passive = Object.values(cass).find(
    (r) => r.mScriptName === "CassiopeiaPassive",
  ).mSpell.mSpellCalculations.PercentHasteMod.mFormulaParts[0];
  const disabled = Object.values(kiwi)
    .filter((a) => a.AugmentNameId && a.Enabled === false)
    .map((a) => [a.AugmentPlatformId, a.AugmentNameId])
    .sort();
  return {
    values,
    disabled,
    serpentineGrace: [passive.mLevel1Value, passive.mInitialBonusPerLevel].map(
      (v) => +v.toFixed(6),
    ),
  };
}
