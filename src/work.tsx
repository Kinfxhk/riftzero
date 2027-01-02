import { Headliner } from "./Headliner";
import { t as translate, locale } from "./i18n";
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ArrowLeftRight,
  ArrowRight,
  Check,
  CircleCheck,
  CloudCog,
  Coins,
  Compass,
  Hexagon,
  Layers,
  MonitorPlay,
  Pin,
  RefreshCw,
  ScanLine,
  ShieldCheck,
  ShoppingBag,
  Swords,
  Users,
  WifiOff,
  X,
  Zap,
} from "lucide-react";
import {
  Balance,
  BenchValue,
  TeamCombos,
  PermanentDecisions,
  Cards,
  Icon,
  BuildPath,
  Radar,
  ShopHUD,
  Threat,
  Tier,
} from "./visuals";
import {
  axes,
  composition,
  modeName,
  modes,
  num,
  pct,
  queue,
  rankBench,
  type TeamComp,
  type MapTimers,
  countdown,
  type CompFactor,
  type Decision,
  spellOrder,
  type Champ,
  type Mode,
  type StyleHealth,
} from "./domain";
import { type Ready } from "./useRift";
export function ModeToggle({
  value,
  change,
}: {
  value: Mode;
  change: (mode: Mode) => void;
}) {
  return (
    <div className="switch">
      {modes.map((m) => (
        <button
          key={m}
          className={value === m ? "selected" : ""}
          onClick={() => change(m)}
        >
          {modeName(m)} <small>{queue(m)}</small>
        </button>
      ))}
    </div>
  );
}
export function Idle({ u }: { u: Ready }) {
  const { db, frame, mode, setMode } = u;
  const ranked = Object.values(db.champ)
    .filter((c) => c[mode]?.winRate)
    .sort(
      (a, b) =>
        (a[mode]?.tier ?? 9) - (b[mode]?.tier ?? 9) ||
        (b[mode]?.winRate ?? 0) - (a[mode]?.winRate ?? 0),
    )
    .slice(0, 8);
  return (
    <div className="stack">
      <div className="row spread queue-head">
        <h1 className="page-title">
          <Swords />
          {translate(locale, "aramLabel")}
        </h1>
        <div className="rule" />
        <span className="muted">
          {frame.connected
            ? translate(locale, "connectedWaitingForDraft")
            : translate(locale, "waitingForLeagueClient")}
        </span>
      </div>
      <div className="split idle">
        <section>
          <div className="row spread">
            <h2>
              <Swords />
              {translate(locale, "topChampions")}
            </h2>
            <ModeToggle value={mode} change={setMode} />
          </div>
          <div className="table idle-rank">
            <div className="thead">
              <span>{translate(locale, "rank")}</span>
              <span>{translate(locale, "champions")}</span>
              <span>{translate(locale, "tierLabel")}</span>
              <span>{translate(locale, "winRate")}</span>
              <span>{translate(locale, "pickRate")}</span>
            </div>
            {ranked.map((c, i) => (
              <button
                key={c.id}
                onClick={() => {
                  u.setInspect(c.id);
                  u.setPage("tiers");
                }}
              >
                <b className="muted">0{i + 1}</b>
                <span className="row">
                  <Icon data={c} size={42} />
                  <span>
                    {c.name}
                    <small>{c.alias}</small>
                  </span>
                </span>
                <Tier value={c[mode]?.tier} />
                <b>{pct(c[mode]?.winRate)}</b>
                <span className="mono muted">{pct(c[mode]?.pickRate)}</span>
              </button>
            ))}
          </div>
          <button
            className="link wide"
            onClick={() => {
              u.setInspect(0);
              u.setPage("tiers");
            }}
          >
            {translate(locale, "fullRankings") + " "}
            <ArrowRight />
          </button>
        </section>
        <div className="stack">
          <section className="training">
            <div className="training-art" />
            <div className="training-content">
              <div className="eyebrow">PRACTICE / {queue(mode)}</div>
              <h2>{modeName(mode)}</h2>
              <div className="row">
                <button
                  className="primary"
                  onClick={() => void u.enter("select", 3, mode)}
                >
                  <MonitorPlay />
                  {translate(locale, "draft")}
                </button>
                <button onClick={() => void u.enter("live")}>
                  <Hexagon />
                  {translate(locale, "augmentsLabel")}
                </button>
              </div>
            </div>
          </section>
          <section className="tools">
            <div className="row spread">
              <h2>
                <CloudCog />
                {translate(locale, "matchSetup")}
              </h2>
              <button className="link" onClick={() => u.setPage("settings")}>
                {translate(locale, "settingsLabel") + " "}
                <ArrowRight />
              </button>
            </div>
            {[
              [
                ShoppingBag,
                translate(locale, "itemSets"),
                translate(locale, "autoSyncOnPickOrSwap"),
                u.config.auto_sync,
              ],
              [
                Layers,
                translate(locale, "openShopTab"),
                translate(locale, "itemSetsTab"),
                u.config.auto_switch_shop_tab,
              ],
              [
                Zap,
                translate(locale, "runesSpells"),
                translate(locale, "flash") + " " + u.config.flash,
                u.config.auto_runes && u.config.auto_spells,
              ],
              [
                ScanLine,
                translate(locale, "autoDetectAugments"),
                u.config.scan_key + (" " + translate(locale, "manualScan")),
                u.config.watch,
              ],
            ].map(([I, name, desc, on], i) => {
              const Glyph = I as typeof Layers;
              return (
                <div className="tool" key={i}>
                  <span className="glyph">
                    <Glyph />
                  </span>
                  <div>
                    <strong>{String(name)}</strong>
                    <small>{String(desc)}</small>
                  </div>
                  <span className={on ? "ok" : "muted"}>
                    {on
                      ? translate(locale, "enabled")
                      : translate(locale, "partial")}
                  </span>
                </div>
              );
            })}
          </section>
          <section className="row spread shortcuts">
            <span>
              <kbd>{u.config.scan_key}</kbd>
              {" " + translate(locale, "scan")}
            </span>
            <span>
              <kbd>{u.config.hud_key}</kbd>
              {" " + translate(locale, "shop")}
            </span>
            <span>
              <kbd>{u.config.guide_key}</kbd>
              {" " + translate(locale, "picksLabel")}
            </span>
          </section>
        </div>
      </div>
    </div>
  );
}
export function Hero({
  u,
  c,
  manual = false,
}: {
  u: Ready;
  c: Champ;
  manual?: boolean;
}) {
  const stats = c[u.activeMode];
  const image = [222, 223].includes(c.id)
    ? "/demo/" + c.alias + "_0.jpg"
    : "https://ddragon.leagueoflegends.com/cdn/img/champion/splash/" +
      c.alias +
      "_0.jpg";
  return (
    <section className="hero champion">
      <div className="art" style={{ backgroundImage: "url(" + image + ")" }} />
      <div className="hero-copy">
        <div className="eyebrow">
          {modeName(u.activeMode)} / {queue(u.activeMode)} ·{" "}
          {manual
            ? translate(locale, "championDetails")
            : translate(locale, "yourChampion")}
        </div>
        <div className="row identity">
          <Icon data={c} size={56} />
          <div>
            <div className="row">
              <h1>{c.name}</h1>
              <Tier value={stats?.tier} />
            </div>
            <span>
              {c.title} / {c.alias}
            </span>
          </div>
        </div>
        <div className="row metric">
          <div>
            {translate(locale, "winRate") + " "}
            <b>{pct(stats?.winRate)}</b>
          </div>
          <div>
            {translate(locale, "pickRate") + " "}
            <b>{pct(stats?.pickRate)}</b>
          </div>
        </div>
        <Balance mode={u.activeMode} c={c} />
        <div className="row actions">
          {manual ? (
            u.game.phase !== "idle" &&
            u.game.id === c.id &&
            u.game.mode === u.activeMode && (
              <button
                className="primary"
                disabled={
                  !u.evaluated || u.analysis.syncAllowed === false || u.pending
                }
                onClick={u.applyToMatch}
              >
                {translate(locale, "useThisMatch")}
              </button>
            )
          ) : (
            <>
              <button
                className="primary"
                disabled={
                  u.pending ||
                  !u.b?.core.length ||
                  u.analysis.syncAllowed === false ||
                  u.evaluated === false
                }
                onClick={() => void u.act("shop")}
              >
                <RefreshCw />
                {translate(locale, "syncToShop")}
              </button>
              <button
                disabled={
                  u.pending ||
                  !u.b?.runes.selectedPerkIds.length ||
                  u.analysis.syncAllowed === false
                }
                onClick={() => void u.act("runes")}
              >
                {translate(locale, "applyRunes")}
              </button>
              <button disabled={u.pending} onClick={() => void u.act("spells")}>
                {translate(locale, "applySpells")}
              </button>
            </>
          )}
          {u.activeMode === "mayhem" && (
            <button onClick={() => u.labFor(c.id)}>
              <Hexagon />
              {translate(locale, "augmentGuideLabel")}
            </button>
          )}
        </div>
      </div>
    </section>
  );
}
const pp = (value: number) => (value > 0 ? "+" : "") + value.toFixed(1) + "%";
function Factors({
  items,
  compact = false,
}: {
  items: CompFactor[];
  compact?: boolean;
}) {
  if (!items.length) return null;
  return (
    <div className="factor-list">
      {items.map(({ label, kind, deltaPp }) => (
        <span
          className={kind}
          key={kind + label}
          title={
            label +
            (" " + translate(locale, "individualEffectsAssumeABaselineAnd"))
          }
        >
          {compact ? label.split(" · ")[0] : label} <b>{pp(deltaPp)}</b>
        </span>
      ))}
    </div>
  );
}
function TeamEstimate({ model }: { model: TeamComp }) {
  const { estimatedWr, naiveAvgWr, compDeltaPp, grade, damageSplit, factors } =
    model;
  const ad = Math.round(damageSplit.adPct);
  return (
    <div className="team-estimate" aria-live="polite">
      <div className="row spread">
        <strong>{translate(locale, "projectedTeamWinRate")}</strong>
        <div className="row">
          <b className={"estimate " + (grade === "D" ? "bad" : "accent")}>
            {pct(estimatedWr)}
          </b>
          <span className="grade">{grade}</span>
        </div>
      </div>
      <div className="row spread wrap">
        <span>
          {translate(locale, "avgSoloWr") + " "}
          {pct(naiveAvgWr)}
          {model.baseWr != null && (
            <>
              {" "}
              · {translate(locale, "strengthBase")} {pct(model.baseWr)}
            </>
          )}
          {" " + translate(locale, "teamAdjustment")}{" "}
          <b className={compDeltaPp < 0 ? "bad" : "ok"}>{pp(compDeltaPp)}</b>
        </span>
        <small>{translate(locale, "modelReliability")}</small>
      </div>
      <Factors items={factors} compact />
      <div className="row spread">
        <span className="accent">
          {translate(locale, "physical") + " "}
          {ad}%
        </span>
        <span className="ap-share">
          {translate(locale, "magicLabel") + " "}
          {100 - ad}%
        </span>
      </div>
      <div className="damage-track">
        <div style={{ width: damageSplit.adPct + "%" }} />
      </div>
    </div>
  );
}
function Team({ u }: { u: Ready }) {
  const list = [u.game.id, ...(u.game.team ?? [])]
    .map((id) => u.db.champ[id])
    .filter(Boolean);
  const values = composition(list);
  const alerts = values
    .map((n, i) =>
      !n
        ? translate(locale, "needs", [axes()[i]])
        : n >= 4 && i < 2
          ? translate(locale, "compExcess", [n, axes()[i]])
          : "",
    )
    .filter(Boolean);
  return (
    <section className="team">
      <div className="row spread">
        <h2>
          <Users />
          {translate(locale, "teamAnalysis")}
        </h2>
        <small>
          {translate(locale, "allies") + " "}
          {list.length}/5
        </small>
      </div>
      {u.teamPlan?.teamComp && <TeamEstimate model={u.teamPlan.teamComp} />}
      <div className="row portraits">
        {list.map((c, i) => (
          <Icon data={c} key={i} size={42} />
        ))}
      </div>
      <Radar values={values} />
      {!u.teamPlan?.teamComp && (
        <div className={"diagnosis " + (alerts.length ? "warn" : "ok")}>
          {alerts.join(" · ") || translate(locale, "balancedDamageAndUtility")}
        </div>
      )}
    </section>
  );
}
export function SyncStatus({ u }: { u: Ready }) {
  const result = u.receipt?.id === u.current ? u.receipt : undefined;
  return (
    <div className="status">
      <div
        className={
          "row " + (result?.error ? "warn" : result?.method ? "ok" : "muted")
        }
      >
        {result?.method ? <CircleCheck /> : <WifiOff />}
        {result?.error ??
          (result?.method
            ? (result.method === "DEMO"
                ? translate(locale, "simulatedSync")
                : u.game.phase === "live"
                  ? translate(locale, "seeHudForLiveBuild")
                  : translate(locale, "openingSetSaved")) +
              " · " +
              (u.db.champ[u.current]?.name ?? "") +
              " · " +
              result.patch +
              " · " +
              result.method +
              " " +
              result.time
            : u.pending
              ? translate(locale, "syncing")
              : translate(locale, "itemSetUnverified"))}
      </div>
      <div className="row spread">
        <span
          className={
            result?.tab === "ok" || result?.tab === "local" ? "ok" : "muted"
          }
        >
          {result?.tab === "ok"
            ? translate(locale, "shopSetToItemSetsTab")
            : result?.tab === "local"
              ? translate(locale, "localItemSetsTabCtrlTab")
              : result?.tab ||
                (!u.config.auto_switch_shop_tab
                  ? translate(locale, "autoSwitchOff")
                  : translate(locale, "tabUnverified"))}
        </span>
        <button className="link" onClick={() => void u.act("tab")}>
          {translate(locale, "switchDefaultTab")}
        </button>
      </div>
      {(result?.spells || result?.runes) && (
        <small>
          {(
            [
              [translate(locale, "runes"), result.runes],
              [translate(locale, "spells"), result.spells],
            ] as const
          )
            .map(([k, v]) =>
              v
                ? v === "ok"
                  ? translate(locale, "appliedPair", [k])
                  : k + " · " + v
                : "",
            )
            .filter(Boolean)
            .join(" · ")}
        </small>
      )}
    </div>
  );
}
const healthText = {
  get strong() {
    return translate(locale, "meta");
  },
  get viable() {
    return translate(locale, "viable");
  },
  get weak() {
    return translate(locale, "weakLabel");
  },
  get unobserved() {
    return translate(locale, "lowData");
  },
  get invalid() {
    return translate(locale, "invalid");
  },
};
export function HealthBadge({ health: h }: { health?: StyleHealth }) {
  if (!h) return null;
  const data = {
    live: translate(locale, "liveData"),
    snapshot: translate(locale, "offlineSnapshot"),
    stale: translate(locale, "staleData"),
  }[h.freshness];
  return (
    <small
      className={"style-health " + h.status}
      title={[h.label, h.summary, h.patch, data].filter(Boolean).join(" · ")}
    >
      {healthText[h.status]}
    </small>
  );
}
export function PlaystyleSelector({ u }: { u: Ready }) {
  const [expanded, setExpanded] = useState("");
  const { activeStyle: active, playstyles = [] } = u.analysis;
  if (!active) return null;
  const keys =
    u.activeMode === "mayhem"
      ? (active.keyAugments ?? []).filter((id) => u.db.aug[id]).slice(0, 4)
      : [];
  const selected = u.selectedStyle ?? "auto";
  const key = u.activeMode + ":" + u.current;
  const policy = u.config.offmeta_policy ?? "balanced";
  const pin = u.config.custom_styles?.[key];
  const pinned = pin === active.id;
  function togglePin() {
    if (!active) return;
    const custom_styles = { ...u.config.custom_styles };
    if (pinned) delete custom_styles[key];
    else custom_styles[key] = active.id;
    void u.update({ custom_styles });
  }
  const hidden = playstyles.filter(
    (st) =>
      (st.health?.status === "weak" || st.health?.status === "unobserved") &&
      (active.conversion || st.id !== active.id) &&
      !(policy === "balanced" && pin === st.id),
  );
  const showAll =
    policy === "explore" || (policy === "balanced" && expanded === key);
  const h = active.health;
  const risk = h?.status === "weak" || h?.status === "unobserved";
  return (
    <div
      className="playstyle-strip"
      role="group"
      aria-label={translate(locale, "buildStyle")}
    >
      {playstyles.length > 1 ? (
        <div className="playstyle-options">
          <button
            aria-pressed={selected === "auto"}
            onClick={() => u.selectStyle("auto")}
          >
            {selected === "auto"
              ? translate(locale, "autoLabelShort") + " " + active.label
              : translate(locale, "auto")}
          </button>
          {playstyles
            .filter((st) => showAll || !hidden.includes(st))
            .map((style) => (
              <button
                key={style.id}
                disabled={style.health?.syncAllowed === false}
                aria-pressed={selected === style.id}
                onClick={() => u.selectStyle(style.id)}
              >
                {style.label}
                {style.offmeta && style.curated && (
                  <span className="tech-tag">
                    {translate(locale, "offMeta")}
                  </span>
                )}
                <HealthBadge health={style.health} />
              </button>
            ))}
          {policy === "balanced" && hidden.length > 0 && (
            <button
              aria-expanded={showAll}
              onClick={() => setExpanded(showAll ? "" : key)}
            >
              {showAll
                ? translate(locale, "showLess")
                : translate(locale, "more") + hidden.length + ")"}
            </button>
          )}
        </div>
      ) : (
        <b className="playstyle-name">
          {active.label}
          <HealthBadge health={h} />
        </b>
      )}
      <small className="playstyle-reason">
        {active.reason}
        {!!active.share && (
          <>
            {" "}
            · {translate(locale, "itemWeight")} {pct(active.share)}
          </>
        )}
      </small>
      {!active.conversion && (playstyles.length > 1 || h) && (
        <button
          className="style-pin"
          aria-pressed={pinned}
          title={
            pinned
              ? translate(locale, "unpinDefault")
              : translate(locale, "pinForThisChampion")
          }
          disabled={
            u.evaluated === false || (!pinned && h?.syncAllowed === false)
          }
          onClick={togglePin}
        >
          <Pin />
          {pinned ? translate(locale, "pinned") : translate(locale, "pin")}
        </button>
      )}
      {h && h.freshness !== "live" && (
        <small className="muted">
          {h.patch} ·{" "}
          {h.freshness === "snapshot"
            ? translate(locale, "snapshot")
            : translate(locale, "staleData")}
        </small>
      )}
      {risk && (
        <div className="style-risk">
          {h.summary}
          {h.status === "weak" && h.deltaBest != null && h.deltaBest < 0
            ? translate(locale, "vsBestBuildDelta", [h.deltaBest.toFixed(1)])
            : ""}{" "}
          {translate(locale, "availableForPlayAndSync")}
        </div>
      )}
      {h?.status === "invalid" && (
        <div className="style-risk invalid">
          {h.summary}
          {" " + translate(locale, "cannotSync")}
        </div>
      )}
      {(active.scalingNote || keys.length > 0) && (
        <div className="style-note">
          <span>{active.scalingNote}</span>
          {keys.length > 0 && (
            <div className="row" aria-label={translate(locale, "keyAugments")}>
              {keys.map((id) => (
                <Icon key={id} size={22} data={u.db.aug[id]} />
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}

function Decisions({ cards }: { cards?: Decision[] }) {
  if (!cards?.length) return null;
  return (
    <div className="decisions">
      {cards.slice(0, 3).map((card) => (
        <div key={card.title} data-kind={card.kind}>
          <strong>{card.title}</strong> {card.rule}
        </div>
      ))}
    </div>
  );
}
export function BuildPanel({ u, full = false }: { u: Ready; full?: boolean }) {
  const { b, db, config } = u;
  return (
    <section className="build-panel">
      <div className="row spread">
        <h2>
          <ShoppingBag />
          {translate(locale, "itemSet")}
        </h2>
        <small>
          {b?.source}{" "}
          {u.detail?.offline ? translate(locale, "offlineLabel") : ""}
        </small>
      </div>
      {b ? (
        <>
          <PlaystyleSelector u={u} />
          <div className="loadout">
            <div>
              <small>{translate(locale, "startG")}</small>
              <div className="row">
                {b.starter.map((i, j) => (
                  <Icon data={db.item[i]} size={36} square key={j} />
                ))}
              </div>
            </div>
            <div>
              <small>{translate(locale, "skillPriority")}</small>
              <div className="row">
                {b.skills.map((key) => (
                  <kbd key={key}>{key}</kbd>
                ))}
              </div>
            </div>
            <div>
              <small>
                {translate(locale, "spellsLabel") + " "}
                {b.spellMode}
              </small>
              <div className="row">
                {spellOrder(b.spells, config.flash).map((id, i) => (
                  <span className="spell" key={i}>
                    <Icon data={db.spell[id]} size={36} square />
                    <b>{i ? "F" : "D"}</b>
                  </span>
                ))}
              </div>
            </div>
          </div>
          <BuildPath steps={u.steps} db={db} end={u.analysis.build.endgame} />
          <Decisions cards={u.analysis.build.decisions} />
          <div className="row runes">
            <small>
              {translate(locale, "runesLabel") + " "}
              {queue(u.activeMode)}
            </small>
            {b.runes.selectedPerkIds.slice(0, 6).map((id, i) => (
              <Icon key={i} data={db.rune[id]} size={i ? 24 : 30} />
            ))}
          </div>
          {(full || u.analysis.activeStyle?.curated) && (
            <>
              {b.games && (
                <small>
                  {b.single
                    ? translate(locale, "popularItem")
                    : translate(locale, "coreWinRate")}{" "}
                  {pct(b.coreWr)} · {num(b.games)}
                  {" " + translate(locale, "games")}
                </small>
              )}
              {[b.late, b.counter].map((items, i) => (
                <div key={i} className="row wrap">
                  <small>
                    {i
                      ? translate(locale, "situational")
                      : translate(locale, "lateGame")}
                  </small>
                  {items.map((id) => (
                    <Icon data={db.item[id]} square key={id} size={30} />
                  ))}
                </div>
              ))}
            </>
          )}
          {u.page !== "tiers" && <SyncStatus u={u} />}
        </>
      ) : (
        <p className="muted">{translate(locale, "preparingBuild")}</p>
      )}
    </section>
  );
}
function Select({ u }: { u: Ready }) {
  const { teamPlan } = u;
  const candidates = rankBench(u.db, u.game, teamPlan);
  const c = u.db.champ[u.game.id];
  if (!c) return <section>{translate(locale, "waitingForPick")}</section>;
  return (
    <div className="stack">
      <div className="split top">
        <Hero u={u} c={c} />
        <Team u={u} />
      </div>
      <PermanentDecisions db={u.db} plan={u.teamPlan} />
      <TeamCombos db={u.db} plan={u.teamPlan} />
      <div className="split bottom">
        <section>
          <div className="row spread">
            <h2>
              <ArrowLeftRight />
              {translate(locale, "benchAnalysis")}
            </h2>
            <small className={teamPlan?.shouldSwap ? "ok" : ""}>
              {teamPlan
                ? teamPlan.shouldSwap
                  ? translate(locale, "swapTo") +
                    " " +
                    u.db.champ[teamPlan.bestId]?.name
                  : translate(locale, "keepYourChampion")
                : translate(locale, "estimatingTeamWinRate")}
            </small>
          </div>
          <div className="table bench">
            <div className="thead">
              <span
                title={translate(locale, "estimateSwapSuggestedOnlyForGains")}
              >
                {translate(locale, "teamWrChange")}
              </span>
              <span>{translate(locale, "champions")}</span>
              <span>{translate(locale, "soloWr")}</span>
              <span>{translate(locale, "compCombos")}</span>
              <span />
            </div>
            {candidates.map(({ c, reasons, ranking }) => (
              <div
                key={c.id}
                className={"bench-row " + (c.id === u.current ? "current" : "")}
              >
                <div className="bench-score">
                  <b
                    className="accent"
                    title={
                      ranking &&
                      translate(locale, "estimate") +
                        " " +
                        ranking.projectedGrade
                    }
                  >
                    {pct(ranking?.projectedTeamWr)}
                  </b>
                  {ranking && c.id !== u.current && (
                    <small
                      className={
                        ranking.teamWrDeltaPp > 0 ? "ok mono" : "muted mono"
                      }
                    >
                      {pp(ranking.teamWrDeltaPp)}
                    </small>
                  )}
                </div>
                <div className="row">
                  <Icon data={c} size={40} square />
                  <div>
                    <div className="row">
                      {c.name}
                      <Tier value={c[u.activeMode]?.tier} />
                    </div>
                    <Balance mode={u.activeMode} c={c} small />
                  </div>
                </div>
                <b>{pct(ranking?.individualWr ?? c[u.activeMode]?.winRate)}</b>
                {ranking ? (
                  <BenchValue row={ranking} best={teamPlan?.bestId === c.id} />
                ) : (
                  <div className="pills">
                    {reasons.slice(0, 2).map((r) => (
                      <span className="accent" key={r}>
                        {r}
                      </span>
                    ))}
                  </div>
                )}
                {c.id === u.current ? (
                  <small className="ok">{translate(locale, "current")}</small>
                ) : (
                  <button
                    disabled={u.pending}
                    onClick={() => void u.act("swap", c.id)}
                  >
                    {translate(locale, "swap")}
                  </button>
                )}
              </div>
            ))}
          </div>
        </section>
        <BuildPanel u={u} />
      </div>
    </div>
  );
}
export function Picks({ u }: { u: Ready }) {
  return (
    <div className="row wrap picked">
      <small>
        {translate(locale, "logged") + " "}
        {u.picks.length}/{u.pickLimit ?? 4}
      </small>
      {!!u.rules?.pentakill.length && (
        <small className="accent">
          Pentakill ·{" "}
          {u.rules.pentakill.map((id) => "QWER"[id - 3170]).join(" + ")}
        </small>
      )}
      {u.picks.map((id) => (
        <button
          key={id}
          onClick={() => {
            u.setPicks((old) => old.filter((x) => x !== id));
            u.setRules((m) => ({
              ...m,
              seen_offer_ids: m.seen_offer_ids.filter((x) => x !== id),
              bonus_id: m.bonus_id === id ? 0 : m.bonus_id,
            }));
          }}
        >
          <Icon data={u.db.aug[id]} size={24} />
          {u.db.aug[id]?.name}
          <X size={13} />
        </button>
      ))}
      {!u.picks.length && <small>{translate(locale, "noneSelected")}</small>}
    </div>
  );
}
export function EnemyPanel({ u }: { u: Ready }) {
  const e = u.analysis.enemyAnalysis;
  return (
    <section className="enemy-panel">
      <div className="row spread wrap">
        <h2>
          <ShieldCheck />
          {translate(locale, "countersAugmentThreats")}
        </h2>
        <small>
          {e
            ? translate(locale, "apTanksHpArmorMrHeals", [
                e.apPct ?? "—",
                e.tankCount,
                e.hpStackers,
                e.armorStackers,
                e.mrStackers,
                e.healCount,
                e.shieldCount,
              ])
            : translate(locale, "waitingForEnemies")}
        </small>
        {u.game.mode === "mayhem" && (
          <div className="row wrap">
            {(
              [
                ["giant", translate(locale, "giantHpStacking")],
                ["heal", translate(locale, "lifestealAugment")],
                ["shield", translate(locale, "shieldAugment")],
                ["resist", translate(locale, "resistAugment")],
              ] as const
            ).map(([key, label]) => (
              <button
                key={key}
                aria-pressed={!!u.enemyThreats?.[key]}
                className={u.enemyThreats?.[key] ? "selected" : ""}
                onClick={() => u.toggleThreat(key)}
              >
                {label}
              </button>
            ))}
          </div>
        )}
      </div>
      {e?.recommendations.length ? (
        <div className="row wrap">
          {e.recommendations.map((r) => (
            <small key={r.kind} className="row accent">
              {r.items.map((id) => (
                <Icon key={id} data={u.db.item[id]} size={20} square />
              ))}
              {r.reason}
            </small>
          ))}
        </div>
      ) : null}
    </section>
  );
}
function MatchupPanel({ u }: { u: Ready }) {
  const m = u.teamPlan?.matchup;
  if (!m) return null;
  const { game, db } = u;
  const side = (comp: TeamComp, ids: number[]) => {
    const { frontline, hardEngage, tankShred } = comp.capabilities;
    const ad = Math.round(comp.damageSplit.adPct);
    return (
      <div className="match-side">
        <div className="row">
          {ids.map((id) => (
            <Icon key={id} square data={db.champ[id]} size={32} />
          ))}
        </div>
        <span>
          AD {ad}% / AP {100 - ad}
          {translate(locale, "frontLabel") + " "}
          {frontline}
          {" " + translate(locale, "engageLabel") + " "}
          {hardEngage}
          {" " + translate(locale, "tankShred") + " "}
          {tankShred}
          {" " + translate(locale, "grade") + " "}
          {comp.grade}
        </span>
      </div>
    );
  };
  return (
    <section className="matchup">
      <div className="row spread wrap">
        <h2>
          <Swords />
          {translate(locale, "teamMatchup")}
        </h2>
        <small>{translate(locale, "estimateBasedOnPatchStatsTeam")}</small>
      </div>
      <div className="row spread matchup-odds">
        <strong>
          {translate(locale, "alliesLabel") + " "}
          <b>{m.allyWinPct.toFixed(1)}%</b>
        </strong>
        <strong>
          <b>{m.enemyWinPct.toFixed(1)}%</b>
          {" " + translate(locale, "enemies")}
        </strong>
      </div>
      <div className="match-track">
        <div style={{ width: m.allyWinPct + "%" }} />
      </div>
      <div className="match-teams">
        {side(m.allyComp, [game.id, ...(game.team ?? [])])}
        {side(m.enemyComp, game.enemies?.map((e) => e.id) ?? [])}
      </div>
      {m.interactionPp != null && (
        <small>
          {translate(locale, "interaction")} {pp(m.interactionPp)} ·{" "}
          {translate(locale, "modelReliability")}
        </small>
      )}
      <Factors items={m.matchupFactors} />
      <div className="opening">
        <strong>{translate(locale, "openingPlan")}</strong>
        {m.gameplan}
      </div>
    </section>
  );
}
const slotLabels = {
  get blue_base() {
    return translate(locale, "blueBase");
  },
  get red_base() {
    return translate(locale, "redBase");
  },
  get blue_inner() {
    return translate(locale, "blueInner");
  },
  get blue_outer() {
    return translate(locale, "blueOuter");
  },
  get red_outer() {
    return translate(locale, "redOuter");
  },
  get red_inner() {
    return translate(locale, "redInner");
  },
};
export function TimerStrip({
  timers,
  log,
}: {
  timers: MapTimers;
  log: (message: string) => void;
}) {
  return (
    <section
      className="map-timers"
      aria-label={translate(locale, "inhibitorRelicTimers")}
    >
      <strong>
        {translate(locale, "mapTimers")}
        <small>{translate(locale, "inhibitorsRelics")}</small>
      </strong>
      {timers.inhibs.map((t) => (
        <span key={t.key} className={t.key === "inhib_blue" ? "blue" : "red"}>
          {t.key === "inhib_blue"
            ? translate(locale, "blueInhib")
            : translate(locale, "redInhib")}
          <b className="mono">
            {t.remaining > 0 ? countdown(t.remaining) : translate(locale, "up")}
          </b>
        </span>
      ))}
      {timers.relics.map((t) => (
        <button
          key={t.key}
          disabled={t.state === "initial"}
          title={
            t.state === "initial"
              ? translate(locale, "notSpawned")
              : t.state === "ready"
                ? translate(locale, "startSTimer")
                : translate(locale, "resetToReady")
          }
          onClick={() =>
            void invoke("trigger_relic", { slot: t.slot }).catch((e) =>
              log(String(e)),
            )
          }
        >
          {slotLabels[t.slot]}
          <b className="mono">
            {t.remaining > 0
              ? countdown(t.remaining)
              : translate(locale, "ready")}
          </b>
        </button>
      ))}
    </section>
  );
}
function Live({ u }: { u: Ready }) {
  const { db, game, shopPayload: d, analysis: a } = u;
  if (game.loading)
    return (
      <div className="stack loading-match">
        <section className="row spread">
          <h2>
            <Swords />
            {modeName(game.mode)} {queue(game.mode)} ·{" "}
            {translate(locale, "loadingMatch")}
          </h2>
          {u.demo && (
            <button onClick={() => u.setPreview(!u.preview)}>
              <MonitorPlay />
              {translate(
                locale,
                u.preview ? "hideOverlays" : "previewOverlays",
              )}
            </button>
          )}
        </section>
        <MatchupPanel u={u} />
        <PermanentDecisions db={db} plan={u.teamPlan} />
        <EnemyPanel u={u} />
        <TeamCombos db={db} plan={u.teamPlan} />
      </div>
    );
  return (
    <div className="stack">
      <section className="row spread wrap live-title">
        <div className="row">
          <Icon data={db.champ[game.id]} size={50} />
          <div>
            <small>
              {modeName(game.mode)} · {"LV " + game.level}
            </small>
            <h2>{db.champ[game.id]?.name}</h2>
          </div>
        </div>
        {game.mode === "mayhem" && <Picks u={u} />}
        <div className="row wrap">
          <span className="row accent mono">
            <Coins />
            {num(game.gold)} G
          </span>
          <button onClick={() => u.setShop(!u.shop)}>
            {u.shop ? <Check /> : <ShoppingBag />}
            {translate(locale, "shopHudLabel")}
          </button>
          {u.demo && (
            <>
              <button onClick={u.toggleDemoLife}>
                {game.dead
                  ? translate(locale, "previewCompact")
                  : translate(locale, "previewExpanded")}
              </button>
              <button onClick={() => u.setPreview(!u.preview)}>
                <MonitorPlay />
                {u.preview
                  ? translate(locale, "hideOverlays")
                  : translate(locale, "previewOverlays")}
              </button>
            </>
          )}
        </div>
      </section>
      {game.timers && <TimerStrip timers={game.timers} log={u.log} />}
      <PermanentDecisions db={db} plan={u.teamPlan} />
      <MatchupPanel u={u} />
      <EnemyPanel u={u} />
      {game.mode === "mayhem" && (
        <section className="offers">
          <div className="row spread">
            <h2>
              <Compass />
              {translate(locale, "compareAugments")}
            </h2>
            <div className="row">
              {u.demo ? (
                <>
                  {[3, 4].map((n) => (
                    <button
                      key={n}
                      className={u.options.length === n ? "selected" : ""}
                      onClick={() => void u.enter("live", n)}
                    >
                      {translate(locale, "offerChoices", [n])}
                    </button>
                  ))}
                </>
              ) : (
                <button onClick={() => void invoke("scan", { light: false })}>
                  <ScanLine />
                  {u.config.scan_key}
                  {" " + translate(locale, "scan")}
                </button>
              )}
              <button onClick={() => u.labFor(game.id)}>
                {translate(locale, "manualPick")}
              </button>
              {u.options.length > 0 && (
                <button onClick={u.dismiss}>
                  {translate(locale, "collapse")}
                </button>
              )}
            </div>
          </div>
          <Headliner u={u} />
          <PlaystyleSelector u={u} />
          {u.options.length && u.data ? (
            <Cards data={u.data} confirm={u.confirm} />
          ) : (
            <p className="muted">
              {translate(locale, "waitingForCards") + " "}
              {u.config.scan_key}
              {" " + translate(locale, "toScanLogWithAltNumber")}
            </p>
          )}
        </section>
      )}
      <TeamCombos db={u.db} plan={u.teamPlan} />
      <div className="split bottom">
        <section className="stack">
          <div className="row spread">
            <h2>
              <ShoppingBag />
              {translate(locale, "liveBuild")}
            </h2>
            <div className="row">
              <small>{translate(locale, "costAfterComponents")}</small>
              {!u.config.auto_sync && (
                <button
                  disabled={
                    u.pending ||
                    !u.b?.core.length ||
                    u.analysis.syncAllowed === false ||
                    u.evaluated === false
                  }
                  onClick={() => void u.act("shop")}
                >
                  <RefreshCw />
                  {translate(locale, "syncShop")}
                </button>
              )}
            </div>
          </div>
          {game.mode === "aram" && <PlaystyleSelector u={u} />}
          <small>
            {translate(locale, "seeHudForLiveBuild")}
            {game.mode === "mayhem"
              ? translate(locale, "logViaAltAfterPicking")
              : ""}
          </small>
          <BuildPath steps={u.steps} db={db} end={a.build.endgame} live />
          <Decisions cards={a.build.decisions} />
          <div className="pills">
            {a.build.notes.map((t) => (
              <span key={t} className="accent">
                {t}
              </span>
            ))}
          </div>
          <div className="row wrap">
            <small>{translate(locale, "inventory")}</small>
            {game.owned?.map((id, i) => (
              <Icon key={i} data={db.item[id]} size={28} square />
            ))}
          </div>
          <SyncStatus u={u} />
        </section>
        <section className="stack">
          <h2>
            <ShieldCheck />
            {u.demo && u.shop
              ? translate(locale, "shopPreview")
              : translate(locale, "enemyOverview")}
          </h2>
          {d && (u.demo && u.shop ? <ShopHUD data={d} /> : <Threat data={d} />)}
          <div className="row">
            {game.enemies?.map((x, i) => (
              <Icon data={db.champ[x.id]} key={i} />
            ))}
          </div>
          <small>
            {translate(locale, "damageEstimatesUseChampionsItemsLevels")}
          </small>
        </section>
      </div>
    </div>
  );
}
export function Work({ u }: { u: Ready }) {
  return u.game.phase === "select" ? (
    <Select u={u} />
  ) : u.game.phase === "live" ? (
    <Live u={u} />
  ) : (
    <Idle u={u} />
  );
}
