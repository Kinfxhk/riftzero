import {
  t as translate,
  locale,
  type Locale,
  setLocale,
  warningText,
} from "./i18n";
import { useState, useEffect, type CSSProperties } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  Check,
  Crown,
  Shield,
  ArrowRight,
  Shuffle,
  X,
  CircleAlert,
  Swords,
  LockKeyhole,
} from "lucide-react";
import {
  type IconData,
  type Champ,
  type DB,
  type Aug,
  type Step,
  type Frame,
  type MapTimers,
  countdown,
  type Analysis,
  type Card,
  type Route,
  type TeamPlan,
  type Mode,
  type Matchup,
  type TeamComp,
  type Endgame,
  modeName,
  queue,
  type BenchRanking,
  type Combo,
  comboMetric,
  signed,
  aligned,
  modifiers,
  tier,
  num,
  text,
  visibleGuards,
  axes,
} from "./domain";
import resources from "./demo-assets.json";

export function Icon({
  data,
  size = 36,
  square = false,
}: {
  data?: IconData;
  size?: number;
  square?: boolean;
}) {
  const [bad, fail] = useState<string[]>([]);
  const url = data?.icon;
  const bundled = (resources as Record<string, string>)[url ?? ""];
  const src = [bundled && "/demo/" + bundled, url, data?.fallback].find(
    (x): x is string => !!x && !bad.includes(x),
  );
  return (
    <span
      className={
        "icon " +
        (square ? "square " : "") +
        (data?.rarity != null ? "r" + data.rarity : "")
      }
      style={{ width: size, height: size }}
      title={data?.name}
    >
      {src ? (
        <img
          src={src}
          alt={data?.name}
          loading={location.hash.startsWith("#overlay-") ? "eager" : "lazy"}
          onError={() => fail((prev) => [...prev, src])}
        />
      ) : (
        (data?.name?.slice(0, 2) ?? "?")
      )}
    </span>
  );
}
function ComboRow({ combo }: { combo: Combo }) {
  const difficulty =
    combo.reliability <= 0.45
      ? translate(locale, "hardS")
      : combo.reliability >= 0.85
        ? translate(locale, "reliable")
        : translate(locale, "coordinate");
  return (
    <div className="combo-line">
      <div className="row spread">
        <strong>{combo.headline}</strong>
        <span className={combo.reliability >= 0.85 ? "ok" : "warn"}>
          {difficulty}
        </span>
      </div>
      <small>
        {combo.timing} {comboMetric(combo)}
      </small>
    </div>
  );
}

export function PermanentDecisions({ db, plan }: { db: DB; plan?: TeamPlan }) {
  if (!plan?.decisions?.length) return null;
  return (
    <>
      {plan.decisions.map((d) => (
        <section
          key={d.kind}
          className="permanent-decisions"
          aria-label={d.title}
        >
          <div className="row wrap">
            <h2>
              <LockKeyhole />
              {d.title}
            </h2>
            <span className="decision-lock">{d.lockBadge}</span>
            {d.urgent && (
              <strong className="decision-urgent">
                {translate(locale, "actNow")}
              </strong>
            )}
          </div>
          <p>{d.subtitle}</p>
          <ol>
            {d.options.map((o, i) => (
              <li
                key={o.key}
                className={
                  o.avoid ? "avoid" : o.recommended ? "recommended" : ""
                }
              >
                <div className="decision-identity">
                  <b>
                    #{i + 1}
                    {o.recommended
                      ? " " + translate(locale, "recommended")
                      : ""}
                  </b>
                  {o.champId != null && (
                    <Icon
                      data={db.champ[o.champId]}
                      size={o.recommended ? 34 : 24}
                      square
                    />
                  )}
                  <strong>{o.label}</strong>
                  <b>{o.grade}</b>
                  {o.ready != null && (
                    <span className={o.ready ? "ok" : "muted"}>
                      {o.ready
                        ? translate(locale, "forgeNow")
                        : translate(locale, "needsLegendary")}
                    </span>
                  )}
                </div>
                <div className="decision-detail">
                  <span>{o.reason}</span>
                  {o.comboHeadline && <strong>{o.comboHeadline}</strong>}
                  {o.comboTiming && <small>{o.comboTiming}</small>}
                </div>
              </li>
            ))}
          </ol>
          {d.warning && (
            <p className="decision-warning" role="note">
              <CircleAlert size={15} />
              {d.warning}
            </p>
          )}
        </section>
      ))}
    </>
  );
}

export function TeamCombos({ db, plan }: { db: DB; plan?: TeamPlan }) {
  if (!plan) return null;
  const { timeline, activeCombos, antiWarnings } = plan;
  const pairs = activeCombos.filter(
    (c) => new Set(c.steps.map((s) => s.champId)).size === 2,
  );
  if (!timeline && !antiWarnings.length)
    return (
      <section className="row spread combo-empty">
        <h2>
          <Swords />
          {translate(locale, "teamCombos")}
        </h2>
        <small>{translate(locale, "noVerifiedCombosForThisTeam")}</small>
      </section>
    );
  return (
    <section
      className="team-combos"
      aria-label={translate(locale, "teamCombosLabel")}
    >
      {timeline && (
        <div className="combo-columns">
          <div className="combo-main">
            <div className="row spread">
              <h2>
                <Swords />
                {translate(locale, "bestComboTimeline")}
              </h2>
              <b className="combo-metric">{comboMetric(timeline)}</b>
            </div>
            <ol className="combo-strip" aria-label={timeline.headline}>
              {timeline.steps.map((step, i) => (
                <li key={i}>
                  <b>{step.at}</b>
                  <div className="row">
                    <Icon data={db.champ[step.champId]} size={28} square />
                    <strong>{db.champ[step.champId]?.name}</strong>
                    <kbd>{step.skill}</kbd>
                  </div>
                  <small>{step.note}</small>
                </li>
              ))}
            </ol>
            <small className="combo-cue">{timeline.timing}</small>
          </div>
          <div className="combo-pairs">
            <div className="row spread">
              <h2>{translate(locale, "teamCombos")}</h2>
              <span className="wiki-tag">
                <Check />
                {translate(locale, "wikiVerified")}
              </span>
            </div>
            {pairs.slice(0, 2).map((c, i) => (
              <ComboRow combo={c} key={i} />
            ))}
            {pairs.length > 2 && (
              <details>
                <summary>
                  {translate(locale, "other") + " "}
                  {pairs.length - 2}
                  {" " + translate(locale, "combos")}
                </summary>
                {pairs.slice(2).map((c, i) => (
                  <ComboRow combo={c} key={i} />
                ))}
              </details>
            )}
          </div>
        </div>
      )}
      {!!antiWarnings.length && (
        <div className="combo-alert" role="note">
          <strong className="row">
            <CircleAlert />
            {translate(locale, "comboRisks")}
          </strong>
          <div>
            {antiWarnings.map((w, i) => (
              <span key={i}>{w.note}</span>
            ))}
          </div>
        </div>
      )}
    </section>
  );
}

export function BenchValue({
  row,
  best,
}: {
  row: BenchRanking;
  best: boolean;
}) {
  const { breakdown: d, combos, reasons } = row;
  const warnings = row.warnings.filter((w) => w.ids.includes(row.id));
  const top = combos[0];
  // Highlight the actual follow-up cue, including a negative pre-cast.
  const cue =
    top?.steps
      .slice()
      .reverse()
      .find((step) => step.at !== "T+0.00s") ?? top?.steps.at(-1);
  return (
    <div className="bench-value">
      <div className="row wrap">
        {best && <strong>{translate(locale, "bestTeamFit")}</strong>}
        {d.combo > 0 && (
          <span className="ok">
            {translate(locale, "synergy") + " "}
            {signed(d.combo)}
          </span>
        )}
        {reasons.slice(0, 2).map((r) => (
          <span className="accent" key={r}>
            {r}
          </span>
        ))}
        {!!warnings.length && (
          <span className="warn">
            {translate(locale, "risk") + " "}
            {warnings.length}
          </span>
        )}
      </div>
      <details>
        <summary>
          {top ? (
            <>
              {top.headline} · {cue?.at} {comboMetric(top)}
            </>
          ) : (
            translate(locale, "viewScore")
          )}
        </summary>
        <div className="bench-details">
          <span>
            {translate(locale, "benchScoreBreakdown", [
              row.totalScore.toFixed(2),
              signed(row.deltaVsCurrent),
              signed(d.base),
              signed(d.comp),
              signed(d.combo),
              signed(-d.anti),
            ])}
          </span>
          {combos.map((c, i) => (
            <ComboRow key={i} combo={c} />
          ))}
          {row.warnings.map((w, i) => (
            <small className="warn" key={i}>
              {w.note}
            </small>
          ))}
        </div>
      </details>
    </div>
  );
}

export function Tier({ value }: { value?: number | string }) {
  const name = typeof value === "string" ? value : tier(value);
  return (
    <span
      className={
        "tier " +
        (name === translate(locale, "avoid")
          ? "bad"
          : name === translate(locale, "trioBadge")
            ? "ex"
            : name === "S+"
              ? "plus"
              : name === "S"
                ? "strong"
                : "")
      }
    >
      {name}
    </span>
  );
}
export function Balance({
  c,
  mode = "aram",
  small = false,
}: {
  c: Champ;
  mode?: Mode;
  small?: boolean;
}) {
  const mods = modifiers(c, mode);
  return (
    <div className="pills">
      {mode === "mayhem" && !!c.mayhemNotes?.length && (
        <details className="ability-notes">
          <summary>{translate(locale, "abilityChanges")}</summary>
          {c.mayhemNotes.map((note, i) => (
            <small key={i}>{note}</small>
          ))}
        </details>
      )}
      {mods.length ? (
        mods.slice(0, small ? 2 : 10).map((m) => (
          <span key={m.label} className={m.change > 0 ? "good" : "bad"}>
            {m.label}
          </span>
        ))
      ) : (
        <small>
          {(mode === "mayhem" ? c.mayhemBalance : c.balance)
            ? translate(locale, "noModifiers")
            : translate(locale, "modifiersUnavailable")}
        </small>
      )}
    </div>
  );
}
export function Radar({ values }: { values: number[] }) {
  const pt = (i: number, r: number) => [
    95 + Math.sin((Math.PI * i) / 3) * r,
    80 - Math.cos((Math.PI * i) / 3) * r,
  ];
  const poly = (scale: number[]) =>
    scale.map((r, i) => pt(i, r).join(",")).join(" ");
  return (
    <svg
      className="radar"
      viewBox="0 0 190 160"
      role="img"
      aria-label={values.map((v, i) => axes()[i] + v).join("、")}
    >
      {[18, 36, 54].map((r) => (
        <polygon
          key={r}
          points={poly(axes().map(() => r))}
          fill="none"
          stroke="var(--line)"
        />
      ))}
      {values.map((v, i) => {
        const [x, y] = pt(i, 54);
        const [tx, ty] = pt(i, 70);
        return (
          <g key={i}>
            <path d={"M95 80L" + x + " " + y} stroke="var(--line)" />
            <text
              x={tx}
              y={ty + 4}
              textAnchor="middle"
              fill={v ? "var(--sec)" : "var(--neg)"}
              fontSize={11}
            >
              {axes()[i]} {v}
            </text>
          </g>
        );
      })}
      <polygon
        points={poly(values.map((x) => Math.min(54, x * 15 + 4)))}
        fill="var(--soft)"
        stroke="var(--acc)"
        strokeWidth="1.5"
      />
    </svg>
  );
}
type HudMeta = {
  uiScale: number;
  compact: boolean;
  opacity: number;
  anchor: string;
  collapsed: boolean;
};
export type OfferData = {
  capacity?: number;
  picked?: number;
  pentakill?: number[];
  hacked?: boolean;
  locale?: Locale;
  hudMeta?: HudMeta;
  cards: ({
    stat: Card;
    aug: Aug;
    combo?: string;
    items: IconData[];
    targets: string[];
  } | null)[];
  best?: number;
  tie: boolean;
  reroll: boolean;
  centers?: number[];
  interactive?: boolean;
  keyHint?: string;
};
export function offerData(db: DB, a: Analysis, centers?: number[]): OfferData {
  return {
    locale: db.locale ?? locale,
    cards: a.cards.map((st) =>
      st && db.aug[st.id]
        ? {
            stat: st,
            items:
              st.route?.core.slice(0, 3).map((id) => {
                const it = db.item[id];
                return {
                  name: it?.name ?? String(id),
                  icon: it?.icon,
                  fallback: it?.fallback,
                };
              }) ?? [],
            targets:
              st.route?.nextTargets
                .slice(0, 2)
                .map((id) => db.aug[id]?.name)
                .filter(Boolean) ?? [],
            aug: db.aug[st.id],
            combo: st.trio?.map((id) => db.aug[id]?.name).join(" × "),
          }
        : null,
    ),
    capacity: a.capacity,
    picked: a.pickedCount,
    pentakill: a.pentakill,
    hacked: a.hackedReroll,
    best: a.best,
    tie: a.tie,
    reroll: a.reroll,
    centers,
  };
}
function CardRoute({
  route,
  items,
  targets,
  hud,
}: {
  route: Route;
  items: IconData[];
  targets: string[];
  hud: boolean;
}) {
  return (
    <div
      className={"card-route" + (route.switched ? " switched" : "")}
      title={route.summary}
    >
      <div className="route-order">
        <b>
          {hud
            ? route.styleLabel
            : translate(locale, "path", [route.styleLabel])}
        </b>
        <span className="route-items">
          {items.map((item, i) => (
            <span key={i}>
              {i > 0 && !hud && <span aria-hidden="true">›</span>}
              <Icon data={item} size={hud ? 20 : 24} square />
            </span>
          ))}
        </span>
      </div>
      {!hud && targets.length > 0 && (
        <small title={targets.join(" · ")}>
          {translate(locale, "nextPicks") + " "}
          {targets.join(" · ")}
        </small>
      )}
    </div>
  );
}
// Preserve the full explanation in the title and on desktop. The overlay
// has a fixed width because each plate must align with its in-game card.
function hudCells(text: string) {
  return text.replace(/[^\x00-\x7f]/g, "xx").length;
}
function hudNote(text: string, budget: number, fallback: string) {
  if (hudCells(text) <= budget) return text;
  const lead = text.split(/ · |, |[，。]/)[0];
  return hudCells(lead) <= budget ? lead : fallback;
}
export function Cards({
  data,
  confirm,
  remove,
  hud = false,
}: {
  data: OfferData;
  confirm: (i: number) => void;
  remove?: (i: number) => void;
  hud?: boolean;
}) {
  const { cards, best, reroll, tie, centers } = data;
  // Reserve the outer 8% of the strip for KDA and the shop drawer.
  // Clamp noisy OCR readings to disjoint slots without reordering the cards.
  const pitch = cards.length === 4 ? 21 : 28;
  const maximum = cards.find((c) => c?.stat.id === best)?.stat.score ?? 0;
  return (
    <div
      className={hud ? "offer native-offer" : "offer"}
      style={{
        gridTemplateColumns:
          "repeat(" + Math.max(3, cards.length) + ",minmax(0,1fr))",
      }}
    >
      {hud && (data.capacity === 5 || !!data.pentakill?.length) && (
        <div className="offer-state">
          {data.capacity === 5 && <b>{data.picked ?? 0}/5</b>}
          {!!data.pentakill?.length && (
            <b>{data.pentakill.map((id) => "QWER"[id - 3170]).join("+")}</b>
          )}
        </div>
      )}
      {reroll && !best && (
        <div className="offer-reroll" role="status">
          <Shuffle size={13} />
          {translate(locale, "rerollAdvice")}
        </div>
      )}
      {cards.map((c, i) => {
        const first = c?.stat.id === best && !!best;
        const tied =
          tie && !!c && !c.stat.conflict && maximum - c.stat.score <= 1.5;
        const center = 50 + (i - (cards.length - 1) / 2) * pitch;
        const style = hud
          ? {
              left: `clamp(${center - 1}%, ${aligned(i, cards.length, centers)}%, ${center + 1}%)`,
              width: pitch - 3 + "%",
            }
          : undefined;
        if (!c)
          return (
            <div className="candidate empty" key={i} style={style}>
              <b>0{i + 1}</b>
              {translate(locale, "unknown")}
            </div>
          );
        const { stat: v, aug, combo } = c;
        if (hud) {
          const compact = data.hudMeta?.compact;
          const tag =
            v.conflict ||
            v.notes[0] ||
            (v.games
              ? num(v.games) + (" " + translate(locale, "games"))
              : translate(locale, "mechanics"));
          const shortTag = hudNote(
            tag,
            compact ? 14 : 30,
            translate(locale, v.conflict ? "avoid" : "mechanics"),
          );
          return (
            <div
              key={i}
              style={style}
              title={text(aug)}
              className={
                "candidate crown-plate rarity" +
                aug.rarity +
                (v.conflict ? " trap" : first || tied ? " winner" : "")
              }
            >
              <div className="crown-rail">
                {compact && <Tier value={v.tier} />}
                {v.conflict
                  ? !compact && <b>{translate(locale, "avoid")}</b>
                  : first || tied
                    ? !(
                        compact &&
                        v.tier === translate(locale, "trioBadge") &&
                        !tied
                      ) && (
                        <b>
                          <Crown />
                          {tied
                            ? translate(locale, "tie")
                            : v.tier === translate(locale, "trioBadge")
                              ? translate(locale, "trioBadge")
                              : translate(locale, "bestPick")}
                        </b>
                      )
                    : !compact && (
                        <b>
                          {translate(locale, "pick")}
                          {i + 1}
                        </b>
                      )}
                {compact && !(first || tied) && (
                  <span className="crown-tag" title={tag}>
                    {shortTag}
                  </span>
                )}
                {first && reroll && (
                  <span className="reroll">{translate(locale, "reroll")}</span>
                )}
                <kbd>Alt+{i + 1}</kbd>
              </div>
              <div className="crown-title">
                <Icon data={aug} size={32} />
                <strong className={aug.name.length > 6 ? "long-name" : ""}>
                  {aug.name}
                </strong>
                <b className="score">
                  {v.upgrade ? v.tier : v.score.toFixed(0)}
                </b>
              </div>
              {!compact && (
                <div className="crown-detail">
                  <Tier value={v.tier} />
                  <span title={tag}>{shortTag}</span>
                </div>
              )}
              {v.route && (
                <CardRoute
                  route={v.route}
                  items={c.items}
                  targets={c.targets}
                  hud
                />
              )}
              {data.interactive && (
                <button className="confirm" onClick={() => confirm(i)}>
                  {translate(locale, "logPick")}
                </button>
              )}
            </div>
          );
        }
        return (
          <div
            key={i}
            className={
              "candidate rarity" +
              aug.rarity +
              " " +
              (first || tied ? "winner " : "") +
              (v.conflict ? "trap" : "")
            }
            title={text(aug)}
          >
            <div className="row spread tiny">
              <span className="row">
                {first || tied ? (
                  <>
                    <Crown size={14} />
                    {tied
                      ? translate(locale, "tie")
                      : translate(locale, "bestFit")}
                  </>
                ) : (
                  <span className="muted">
                    {translate(locale, "pick")}
                    {i + 1}
                  </span>
                )}
              </span>
              {remove ? (
                <button
                  onClick={() => remove(i)}
                  aria-label={translate(locale, "removePick")}
                >
                  <X size={14} />
                </button>
              ) : (
                <kbd>Alt+{i + 1}</kbd>
              )}
            </div>
            <div className="row spread">
              <div className="row">
                <Icon data={aug} size={40} />
                <strong>{aug.name}</strong>
              </div>
              <b className="score">{v.upgrade ? v.tier : v.score.toFixed(0)}</b>
            </div>
            <div className="row card-sample">
              <Tier value={v.tier} />
              <small>
                {v.games
                  ? num(v.games) + (" " + translate(locale, "games"))
                  : translate(locale, "mechanics")}{" "}
                {v.rank ? " · #" + v.rank + "/" + v.total : ""}
              </small>
            </div>
            {combo && <div className="combo">{combo}</div>}
            <div className="pills">
              {[v.conflict, ...v.notes]
                .filter(Boolean)
                .slice(0, 3)
                .map((t, i) => (
                  <span
                    key={i}
                    className={
                      v.conflict ||
                      t?.includes(translate(locale, "overflow")) ||
                      t?.includes(translate(locale, "mismatch")) ||
                      t?.includes(translate(locale, "highRisk")) ||
                      t?.includes(translate(locale, "forFun")) ||
                      warningText(t ?? "")
                        ? "bad"
                        : "accent"
                    }
                  >
                    {t}
                  </span>
                ))}
            </div>
            {v.gold != null && <small>+{v.gold} G</small>}
            {v.sticker && <small>{v.sticker}</small>}
            <p className="description">{text(aug)}</p>
            {v.route && (
              <CardRoute
                route={v.route}
                items={c.items}
                targets={c.targets}
                hud={hud}
              />
            )}
            {first && reroll && (
              <small className="accent">
                {translate(locale, "rerollAdvice")}
              </small>
            )}
            <button className="confirm" onClick={() => confirm(i)}>
              {translate(locale, "logPick")}
              <ArrowRight size={14} />
            </button>
          </div>
        );
      })}
    </div>
  );
}
function BootBadge({ reason }: { reason?: string }) {
  return reason ? (
    <span
      className="boot-badge"
      title={reason}
      aria-label={translate(locale, "boots")}
    >
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <path
          fill="currentColor"
          d="M3 1h7l-1 7 5 2 1 3H8l-2-1v1H2l1-5zM2 14h13v1H2z"
        />
      </svg>
    </span>
  ) : null;
}
const delta = (n: number) => (n > 0 ? "+" : "") + n.toFixed(1);
export function BuildPath({
  steps,
  db,
  end,
  live = false,
}: {
  steps: Step[];
  db: DB;
  end?: Endgame;
  live?: boolean;
}) {
  const boot = end?.bootId ? db.item[end.bootId] : undefined;
  const swap = end?.replacementId ? db.item[end.replacementId] : undefined;
  return (
    <>
      <Path steps={steps} live={live} />
      {end && (
        <aside className="endgame-strip" data-action={end.action}>
          <div className="endgame-title">
            <strong>{translate(locale, "endTitle")}</strong>
            {boot && swap && (
              <b>
                {translate(
                  locale,
                  end.action === "save" ? "saveCost" : "swapCost",
                  [num(end.requiredGold)],
                )}
              </b>
            )}
          </div>
          {boot && (
            <div className="endgame-choice">
              <Icon data={boot} square size={26} />
              {swap ? (
                <>
                  <span>{boot.name}</span>
                  <ArrowRight size={14} />
                  <Icon data={swap} square size={26} />
                  <strong>{swap.name}</strong>
                </>
              ) : (
                <strong>{translate(locale, "keepBoot", [boot.name])}</strong>
              )}
            </div>
          )}
          <div className="endgame-reason">
            {boot && (
              <b>
                {translate(locale, "msChange", [delta(end.passiveMsDelta)])}
              </b>
            )}
            {end.combatMsDelta != null && (
              <b>
                {translate(locale, "combatSpeed", [delta(end.combatMsDelta)])}
              </b>
            )}
            <span>{end.impactSummary}</span>
          </div>
          <div className="endgame-pills">
            <span>
              <Icon data={db.item[end.consumableId]} square size={18} />
              {db.item[end.consumableId]?.name
                ? translate(locale, "elixirPill", [
                    db.item[end.consumableId].name,
                  ])
                : translate(locale, "genericElixir")}
            </span>
            {end.anvilId && (
              <span>
                <Icon data={db.item[end.anvilId]} square size={18} />
                {translate(locale, "anvilPill")}
              </span>
            )}
          </div>
        </aside>
      )}
    </>
  );
}
export function Path({
  steps,
  live = false,
  compact = false,
}: {
  steps: Step[];
  live?: boolean;
  compact?: boolean;
}) {
  if (!steps.length)
    return <p className="muted">{translate(locale, "noReliableBuildYet")}</p>;
  const next =
    steps.find((x) => !x.owned && !x.blocked) ?? steps.find((x) => !x.owned);
  return (
    <div className={"path " + (compact ? "compact" : "")}>
      {steps.map((x, i) => (
        <div
          className={
            "step " +
            (x.owned
              ? "owned"
              : live && x.available && next === x
                ? "buy"
                : next === x
                  ? "next"
                  : "")
          }
          key={x.id}
          title={[x.item.name, x.quest, x.bootReason]
            .filter(Boolean)
            .join(" · ")}
        >
          <small>
            {compact ? i + 1 : translate(locale, "slotLabel", [i + 1])}
          </small>
          <span className="relative">
            <Icon data={x.item} square size={compact ? 36 : 40} />
            <BootBadge reason={x.bootReason} />
            {x.owned && <Check className="checked" size={17} />}
          </span>
          {!compact && <span className="item-name">{x.item.name}</span>}
          <b>
            {x.owned
              ? translate(locale, "owned")
              : x.blocked
                ? translate(locale, "openSlot")
                : !x.item.price
                  ? "—"
                  : live && x.available && next === x
                    ? translate(locale, "affordable")
                    : live && next === x
                      ? translate(locale, "need") + " " + num(x.left)
                      : num(x.price) + " G"}
          </b>
        </div>
      ))}
    </div>
  );
}
export type ShopData = {
  endgame?: { action: Endgame["action"]; replacement?: IconData; cost: number };
  locale?: Locale;
  decisionCallout?: { badge: string; text: string; urgent: boolean };
  updateVersion?: string;
  hasOffer?: boolean;
  pickedCount?: number;
  capacity?: number;
  pentakill?: number[];
  hudMeta?: HudMeta;
  collapsed: boolean;
  opening: boolean;
  dead: boolean;
  style: string;
  keyHint: string;
  name: string;
  gold: number;
  steps: Step[];
  notes: string[];
  ap: number | null;
  healing: number;
  guard: IconData[];
  speed?: number;
  crit: number;
};
export function shopDecision(plan?: TeamPlan): ShopData["decisionCallout"] {
  const decision = plan?.decisions?.find((d) => d.hudCallout);
  if (decision?.hudCallout)
    return {
      badge: decision.lockBadge,
      text: decision.hudCallout,
      urgent: decision.urgent,
    };
}
export function shopData(
  db: DB,
  frame: Frame,
  steps: Step[],
  a: Analysis,
  collapsed = false,
  keyHint = "Alt+B",
  decisionCallout?: ShopData["decisionCallout"],
): ShopData {
  const enemy = a.enemyAnalysis;
  const end = a.build.endgame;
  const complete = steps.length === 6 && steps.every((x) => x.owned);
  return {
    endgame:
      complete && end?.bootId
        ? {
            action: end.action,
            replacement: end.replacementId
              ? db.item[end.replacementId]
              : undefined,
            cost: end.requiredGold,
          }
        : undefined,
    locale: db.locale ?? locale,
    decisionCallout,
    name: db.champ[frame.id]?.name,
    style: a.activeStyle?.label ?? translate(locale, "auto"),
    collapsed,
    keyHint,
    opening: (frame.time ?? 0) < 45,
    dead: !!frame.dead,
    gold: frame.gold ?? 0,
    // Only the capacity-checked route is actionable. Late alternatives stay in the build panel.
    steps: steps.slice(0, 6),
    notes: a.build.notes,
    capacity: a.capacity,
    pentakill: a.pentakill,
    pickedCount: frame.mode === "mayhem" ? (a.pickedCount ?? 0) : undefined,
    ap: enemy?.apPct ?? null,
    healing: enemy?.healCount ?? 0,
    guard: visibleGuards(frame.enemies ?? [])
      .map((id) => db.item[id])
      .filter(Boolean),
    speed: frame.speed,
    crit: a.build.crit,
  };
}
export function Threat({ data: d }: { data: ShopData }) {
  return (
    <div className="threat">
      <div className="row spread">
        <span>{translate(locale, "enemyDamage")}</span>
        {d.ap != null ? (
          <b>
            <span style={{ color: "var(--magic)" }}>AP {d.ap}%</span> · AD{" "}
            {100 - d.ap}%
          </b>
        ) : (
          <small>{translate(locale, "waitingForData")}</small>
        )}
      </div>
      {d.ap != null && (
        <div className="bar">
          <div style={{ width: d.ap + "%" }} />
        </div>
      )}
      <div className="row spread">
        {d.healing >= 2 ? (
          <span className="row warn">
            <CircleAlert size={13} />
            {translate(locale, "highSustainApplyGrievousWounds")}
          </span>
        ) : (
          <small>
            {translate(locale, "healingFrom") + " "}
            {d.healing}
            {" " + translate(locale, "champs")}
          </small>
        )}
        <div className="row">
          {d.guard.length > 0 && <Shield size={14} />}
          {d.guard.map((g, i) => (
            <Icon data={g} key={i} size={22} square />
          ))}
        </div>
      </div>
    </div>
  );
}
export function ShopHUD({ data: d }: { data: ShopData }) {
  const next =
    d.steps.find((s) => !s.owned && !s.blocked) ??
    d.steps.find((s) => !s.owned);
  const status = !next
    ? translate(locale, "done")
    : next.blocked
      ? translate(locale, "openSlot")
      : !next.item.price
        ? translate(locale, "noPrice")
        : next.available
          ? translate(locale, "buy")
          : translate(locale, "need") + " " + num(next.left) + " G";
  const healing = d.healing >= 2 && (
    <span className="heal-alert">{translate(locale, "antiHeal")}</span>
  );
  const ap = d.ap == null ? "AP —" : "AP " + d.ap + "%";
  const gold = <b className="shop-gold">{num(d.gold)} G</b>;
  if (d.collapsed) {
    const name = next?.available ? next.item.name : "";
    // Wide glyphs consume roughly two Latin character cells at pill size.
    const cells = hudCells(status + name);
    return (
      <div className="shop-float micro-pill" title={name}>
        {next ? <Icon data={next.item} square size={26} /> : <Check />}
        <strong className={next?.available ? "ok" : ""}>
          {status}
          {name && cells <= 16 && " · " + name}
        </strong>
        {gold}
        <span className="pill-threat">
          <span className="shop-magic">{ap}</span>
          {healing}
        </span>
        <kbd>{d.keyHint ?? "Alt+B"}</kbd>
      </div>
    );
  }
  return (
    <div className="shop-float tactical-drawer">
      <div className="shop-head">
        <b className="display">RZ</b>
        <div className="shop-hero">
          <strong
            className={hudCells(d.name ?? "") > 16 ? "long-name" : undefined}
          >
            {d.name}
          </strong>
          <span className={hudCells(d.style) > 18 ? "long-name" : undefined}>
            {d.style}
          </span>
        </div>
        <span className="buy-phase">
          {d.dead
            ? translate(locale, "respawn")
            : d.opening
              ? translate(locale, "opening")
              : translate(locale, "live")}
        </span>
        {gold}
      </div>
      <div className="shop-route">
        <div className="shop-items">
          {d.steps.map((step) => (
            <span
              key={step.id}
              className={
                step.owned
                  ? "owned"
                  : step.available && step === next
                    ? "ready"
                    : step === next
                      ? "next"
                      : ""
              }
            >
              <Icon data={step.item} square size={30} />
              <BootBadge reason={step.bootReason} />
              {step.owned && <Check />}
            </span>
          ))}
        </div>
        {d.endgame && d.steps.length === 6 && d.steps.every((x) => x.owned) ? (
          <div className="shop-endgame">
            <strong>
              {translate(
                locale,
                d.endgame.action === "keep"
                  ? "bootKeep"
                  : d.endgame.action === "save"
                    ? "bootSave"
                    : "bootSwap",
              )}
            </strong>
            {d.endgame.replacement && (
              <>
                <ArrowRight size={12} />
                <Icon data={d.endgame.replacement} square size={18} />
                <b>{num(d.endgame.cost)} G</b>
              </>
            )}
          </div>
        ) : (
          <div className="shop-callout">
            <strong
              className={
                hudCells(next?.item.name ?? "") > 25 ? "long-name" : undefined
              }
            >
              {next?.item.name ?? translate(locale, "buildPath")}
            </strong>
            <b className={next?.available ? "ok" : ""}>{status}</b>
          </div>
        )}
      </div>
      <div className="shop-context">
        <div className="adapt-reason" title={d.notes[0]}>
          {[
            d.pickedCount != null
              ? translate(locale, "picks", [d.pickedCount, d.capacity ?? 4]) +
                (d.pentakill?.length
                  ? " " + d.pentakill.map((v) => "QWER"[v - 3170]).join("+")
                  : "")
              : "",
            hudNote(
              d.notes[0] || translate(locale, "followBuildOrder"),
              d.pentakill?.length ? 15 : 22,
              translate(locale, "followBuildOrder"),
            ),
          ]
            .filter(Boolean)
            .join(" · ")}
        </div>
        {d.decisionCallout ? (
          <div
            className={
              "shop-decision" + (d.decisionCallout.urgent ? " urgent" : "")
            }
            title={d.decisionCallout.badge}
          >
            {d.decisionCallout.text}
          </div>
        ) : (
          d.dead &&
          !d.hasOffer &&
          d.updateVersion && (
            <div className="shop-update">
              {translate(locale, "updateV")}
              {d.updateVersion}
              {" " + translate(locale, "afterGame")}
            </div>
          )
        )}
      </div>
      <div className="shop-tactics">
        <div className="damage-split">
          <span className="shop-magic">{ap}</span>
          {d.ap != null && (
            <>
              <span>AD {100 - d.ap}%</span>
              <i>
                <i style={{ width: d.ap + "%" }} />
              </i>
            </>
          )}
        </div>
        {healing}
        <div className="shop-counters">
          {d.guard.slice(0, 3).map((g, i) => (
            <Icon key={i} data={g} square size={20} />
          ))}
        </div>
        <div className="shop-stats">
          <span>
            {translate(locale, "crit") + " "}
            {Math.min(100, Math.round(d.crit * 100))}%
          </span>
          <span>
            {translate(locale, "as") + " "}
            {d.speed?.toFixed(2) ?? "—"}
          </span>
        </div>
      </div>
    </div>
  );
}
// The closest two relics differ by 65 units vertically on this 1000-unit
// square. Keep their badges below that height at every monitor DPI.
export function MinimapHUD({ data }: { data: MinimapData }) {
  return (
    <svg
      className="minimap-hud"
      viewBox="0 0 1000 1000"
      aria-label={translate(locale, "minimapTimers")}
    >
      {[...data.inhibs, ...data.relics].map((t) => {
        if (t.remaining <= 0 || t.state === "ready" || t.state === "alive")
          return null;
        const relic = "slot" in t;
        const phase =
          t.remaining < 15
            ? relic
              ? "imminent"
              : "critical"
            : !relic && t.remaining < 30
              ? "warning"
              : "normal";
        const w = relic ? 140 : 154;
        return (
          <g
            key={t.key}
            data-key={t.key}
            data-phase={phase}
            className={
              relic ? "relic" : t.key === "inhib_blue" ? "blue" : "red"
            }
            transform={`translate(${t.u * 1000} ${t.v * 1000})`}
          >
            <rect
              x={-w / 2}
              y="-27"
              width={w}
              height="54"
              rx="15"
              vectorEffect="non-scaling-stroke"
            />
            <text
              y="17"
              textAnchor="middle"
              textLength={w - 22}
              lengthAdjust="spacingAndGlyphs"
            >
              {countdown(t.remaining)}
            </text>
          </g>
        );
      })}
    </svg>
  );
}

export type MinimapData = MapTimers & { locale?: Locale };
export type LoadingData = {
  locale: Locale;
  mode: Mode;
  matchup: Matchup;
  urgent?: string;
  hudMeta?: HudMeta;
};
export function loadingData(
  mode: Mode,
  plan: TeamPlan,
  lang: Locale,
): LoadingData | null {
  if (!plan.matchup) return null;
  const decision = plan.decisions?.find(
    (d) =>
      d.urgent ||
      d.kind === "kalista_oath" ||
      d.kind === "sylas_spear" ||
      d.kind === "yuumi_best_friend",
  );
  const best = decision?.options.find((o) => o.recommended && !o.avoid);
  const urgent =
    decision?.hudCallout ??
    (decision && best
      ? translate(lang, "openingTarget", [decision.title, best.label])
      : undefined);
  return { locale: lang, mode, matchup: plan.matchup, urgent };
}
export function LoadingHUD({ data }: { data: LoadingData }) {
  const { matchup: m, mode, urgent, locale: lang } = data;
  const comparison = (comp: TeamComp) => {
    const ad = Math.round(comp.damageSplit.adPct);
    return (
      <span className="loading-comp">
        AD {ad}% / AP {100 - ad}% ·{" "}
        {translate(lang, "compShort", [
          comp.capabilities.frontline,
          comp.capabilities.hardEngage,
        ])}
      </span>
    );
  };
  const factors = [...m.matchupFactors]
    .sort((a, b) => Math.abs(b.deltaPp) - Math.abs(a.deltaPp))
    .slice(0, 3);
  return (
    <div className="loading-hud">
      <div className="loading-header">
        <strong className="display">RZ</strong>
        <b>
          {modeName(mode)} {queue(mode)}
        </b>
        <span>{translate(lang, "loadingTitle")}</span>
        {urgent && (
          <strong className="loading-urgent">
            <LockKeyhole />
            {urgent}
          </strong>
        )}
      </div>
      <div className="loading-split">
        <strong>
          {translate(lang, "allyOdds", [m.allyWinPct.toFixed(1)])}{" "}
          <b>{m.allyComp.grade}</b>
        </strong>
        <div>
          <i style={{ width: m.allyWinPct + "%" }} />
        </div>
        <strong>
          <b>{m.enemyComp.grade}</b>{" "}
          {translate(lang, "enemyOdds", [m.enemyWinPct.toFixed(1)])}
        </strong>
      </div>
      <div className="loading-line">
        {comparison(m.allyComp)}
        <strong>{m.gameplan}</strong>
        {comparison(m.enemyComp)}
      </div>
      {factors.length > 0 && (
        <div className="loading-factors">
          {factors.map((factor, i) => (
            <span key={i} data-kind={factor.kind}>
              {factor.label} <b>{delta(factor.deltaPp)}%</b>
            </span>
          ))}
        </div>
      )}
    </div>
  );
}
type OverlayData = OfferData | ShopData | MinimapData | LoadingData | null;
export function Overlay() {
  const [data, setData] = useState<OverlayData>(null);
  function set(payload: OverlayData) {
    if (payload) setLocale(payload.locale);
    setData(payload);
  }
  useEffect(() => {
    let received = false;
    const sub = listen<OverlayData>(location.hash.slice(1), (e) => {
      received = true;
      set(e.payload);
    });
    void sub
      .then(() => invoke<OverlayData>("read_hud"))
      .then((x) => {
        if (!received) set(x);
      })
      .catch(() => {});
    return () => {
      void sub.then((fn) => fn());
    };
  }, []);
  if (!data) return null;
  if ("relics" in data) return <MinimapHUD data={data} />;
  return (
    <div
      className="overlay"
      data-compact={data.hudMeta?.compact}
      data-anchor={data.hudMeta?.anchor}
      style={
        {
          "--hud-scale": data.hudMeta?.uiScale ?? 1,
          "--hud-opacity": data.hudMeta?.opacity ?? 0.88,
        } as CSSProperties
      }
    >
      {"matchup" in data ? (
        <LoadingHUD data={data} />
      ) : "cards" in data ? (
        <Cards
          data={data}
          hud
          confirm={(i) => void invoke("key", { event: String(i + 1) })}
        />
      ) : (
        <ShopHUD data={data} />
      )}
    </div>
  );
}
