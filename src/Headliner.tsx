import { bands, emptyMatch, stickerNames, upgrade, isUpgrade } from "./mayhem";
import { locale, t } from "./i18n";
import type { Ready } from "./useRift";

const summary: Record<string, string> = {
  "Bit Rush": "4 × Token → Revive · +125% MS / 10s",
  "La Ilusión": "250 + 35% HP · 150 + 15% HP / 4s",
  "Maestro Jhin": "3 → 4",
  "Space Groove": "+100 G / 0.5s · ≤ 1000 G",
  "The Bee Band": "−10 / 20% HP · +15 / 30% HP · +25 / 100 G",
  "True Damage": "Stat Anvil",
  Superfans: "+60% XP · LV 21 +1",
  Pentakill: "+20 AH · +10%",
};
export function Headliner({ u }: { u: Ready }) {
  const m = u.rules ?? emptyMatch(),
    band = m.headliner;
  const level = u.level ?? m.level;
  const practice = u.page === "lab" && !u.live;
  const change = (headliner: string) => {
    u.setRules((old) => ({
      ...emptyMatch(),
      level: old.level,
      seen_offer_ids: old.seen_offer_ids,
      headliner,
    }));
    u.setSize(headliner === "Maestro Jhin" ? 4 : 3);
  };
  return (
    <div className="row wrap headliner">
      <label>
        {t(locale, "headliner")}{" "}
        <select value={band} onChange={(event) => change(event.target.value)}>
          <option value="">—</option>
          {bands.map((b) => (
            <option key={b}>{b}</option>
          ))}
        </select>
      </label>
      {practice && (
        <label>
          LV{" "}
          <select
            value={level}
            onChange={(e) => u.setRules({ ...m, level: +e.target.value })}
          >
            {Array.from({ length: 21 }, (_, i) => (
              <option key={i}>{i + 1}</option>
            ))}
          </select>
        </label>
      )}
      {summary[band] && <small>{summary[band]}</small>}
      {band === "Cafe Cuties" && (
        <small>{t(locale, "teaMode")} · 42% · +25% MS / 6s</small>
      )}
      {band === "Command Line" && !m.rerolled_slots.length && (
        <small>{t(locale, "hackedRoll")}</small>
      )}
      {band === "K/DA" && (
        <label>
          {t(locale, "photocards")}{" "}
          <select
            value={m.photocards}
            onChange={(e) =>
              u.setRules({
                ...m,
                photocards: +e.target.value,
                bonus_offer: false,
              })
            }
          >
            {[0, 1, 2, 3, 4].map((i) => (
              <option key={i}>{i}</option>
            ))}
          </select>{" "}
          / 4
        </label>
      )}
      {u.pickLimit === 5 &&
        band === "K/DA" &&
        u.picks.length < 4 &&
        !u.picks.includes(m.bonus_id) && (
          <button
            aria-pressed={m.bonus_offer}
            onClick={() => u.setRules({ ...m, bonus_offer: !m.bonus_offer })}
          >
            {t(locale, "bonusPick")} +1
          </button>
        )}
      {u.pickLimit === 5 && !(band === "K/DA" && u.picks.length < 4) && (
        <small className="accent">{t(locale, "bonusPick")} +1</small>
      )}
      {band === "Pentakill" && (
        <div className="row wrap">
          <small>LV 3 / 18</small>
          {["Q", "W", "E", "R"].map((key, i) => {
            const id = 3170 + i;
            return (
              <button
                key={key}
                aria-pressed={m.pentakill.includes(id)}
                disabled={upgrade(m, id, level) === m}
                onClick={() => u.setRules(upgrade(m, id, level))}
              >
                {key}
              </button>
            );
          })}
        </div>
      )}
      {!!m.collected.length && (
        <small>
          {t(locale, "sticker")} · {m.collected.join(" / ")}
        </small>
      )}
      {u.options.map((id, i) =>
        id && !isUpgrade(id) ? (
          <div key={i} className="row">
            {band === "Debonair Zed" && (
              <label>
                {t(locale, "goldOffer")} {i + 1}{" "}
                <select
                  value={m.offer_gold[i] ?? 0}
                  onChange={(e) => {
                    const offer_gold = m.offer_gold.slice();
                    offer_gold[i] = +e.target.value;
                    u.setRules({ ...m, offer_gold });
                  }}
                >
                  {[0, 200, 350, 500, 750].map((g) => (
                    <option key={g} value={g}>
                      {g || "—"} G
                    </option>
                  ))}
                </select>
              </label>
            )}
            {band === "HEARTSTEEL" && (
              <label>
                {t(locale, "sticker")} {i + 1}{" "}
                <select
                  value={m.stickers[i] ?? ""}
                  onChange={(e) => {
                    const stickers = m.stickers.slice();
                    stickers[i] = e.target.value;
                    u.setRules({ ...m, stickers });
                  }}
                >
                  <option value="">—</option>
                  {stickerNames.map((k) => (
                    <option key={k}>{k}</option>
                  ))}
                </select>
              </label>
            )}
            {u.page === "lab" && (
              <button
                disabled={m.rerolled_slots.includes(i)}
                onClick={() => u.rerollSlot(i)}
              >
                {t(locale, "reroll")} {i + 1}
              </button>
            )}
          </div>
        ) : null,
      )}
      {!!m.seen_offer_ids.length && (
        <small
          title={m.seen_offer_ids.map((i) => u.db.aug[i]?.name).join(" · ")}
        >
          {t(locale, "cardHistory")} {m.seen_offer_ids.length}
        </small>
      )}
    </div>
  );
}
