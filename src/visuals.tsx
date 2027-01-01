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
      ? "高難度 0.25s"
      : combo.reliability >= 0.85
        ? "穩定"
        : "需配合";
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
            {d.urgent && <strong className="decision-urgent">立即確認</strong>}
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
                    {o.recommended ? " 推薦" : ""}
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
                      {o.ready ? "可立即鍛造" : "待出傳說裝"}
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
          隊伍技能聯動
        </h2>
        <small>目前陣容沒有已覆核的連招</small>
      </section>
    );
  return (
    <section className="team-combos" aria-label="隊伍連招">
      {timeline && (
        <div className="combo-columns">
          <div className="combo-main">
            <div className="row spread">
              <h2>
                <Swords />
                最優連招時間軸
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
              <h2>隊伍技能聯動</h2>
              <span className="wiki-tag">
                <Check />
                Wiki 已覆核
              </span>
            </div>
            {pairs.slice(0, 2).map((c, i) => (
              <ComboRow combo={c} key={i} />
            ))}
            {pairs.length > 2 && (
              <details>
                <summary>其餘 {pairs.length - 2} 組聯動</summary>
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
            反配合防雷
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
        {best && <strong>成隊最優</strong>}
        {d.combo > 0 && <span className="ok">聯動 {signed(d.combo)}</span>}
        {reasons.slice(0, 2).map((r) => (
          <span className="accent" key={r}>
            {r}
          </span>
        ))}
        {!!warnings.length && (
          <span className="warn">防雷 {warnings.length}</span>
        )}
      </div>
      <details>
        <summary>
          {top ? (
            <>
              {top.headline} · {cue?.at} {comboMetric(top)}
            </>
          ) : (
            "查看評分"
          )}
        </summary>
        <div className="bench-details">
          <span>
            評分 {row.totalScore.toFixed(2)}（{signed(row.deltaVsCurrent)}
            ）　基礎 {signed(d.base)}　陣容 {signed(d.comp)}　聯動{" "}
            {signed(d.combo)}
            　防雷 {signed(-d.anti)}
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
        (name === "避雷"
          ? "bad"
          : name === "EXODIA"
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
export function Balance({ c, small = false }: { c: Champ; small?: boolean }) {
  const mods = modifiers(c);
  return (
    <div className="pills">
      {mods.length ? (
        mods.slice(0, small ? 2 : 10).map((m) => (
          <span key={m.label} className={m.change > 0 ? "good" : "bad"}>
            {m.label}
          </span>
        ))
      ) : (
        <small>{c.balance ? "無額外調整" : "調整資料未載入"}</small>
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
      aria-label={values.map((v, i) => axes[i] + v).join("、")}
    >
      {[18, 36, 54].map((r) => (
        <polygon
          key={r}
          points={poly(axes.map(() => r))}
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
              {axes[i]} {v}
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
          {!hud && "路線："}
          {route.styleLabel}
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
          未來搭檔　{targets.join(" · ")}
        </small>
      )}
    </div>
  );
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
              <b>0{i + 1}</b>未辨識
            </div>
          );
        const { stat: v, aug, combo } = c;
        if (hud) {
          const compact = data.hudMeta?.compact;
          const tag =
            v.conflict ||
            v.notes[0] ||
            (v.games ? num(v.games) + " 場" : "機制評估");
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
                  ? !compact && <b>避雷</b>
                  : first || tied
                    ? !(compact && v.tier === "EXODIA" && !tied) && (
                        <b>
                          <Crown />
                          {tied
                            ? "平手"
                            : v.tier === "EXODIA"
                              ? "EXODIA"
                              : "最優推薦"}
                        </b>
                      )
                    : !compact && <b>選項 0{i + 1}</b>}
                {compact && !(first || tied) && (
                  <span className="crown-tag">{tag}</span>
                )}
                {first && reroll && <span className="reroll">可重骰</span>}
                <kbd>Alt+{i + 1}</kbd>
              </div>
              <div className="crown-title">
                <Icon data={aug} size={32} />
                <strong className={aug.name.length > 6 ? "long-name" : ""}>
                  {aug.name}
                </strong>
                <b className="score">{v.score.toFixed(0)}</b>
              </div>
              {!compact && (
                <div className="crown-detail">
                  <Tier value={v.tier} />
                  <span>{tag}</span>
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
                  記錄此卡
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
                    {tied ? "平手" : "契合度最高"}
                  </>
                ) : (
                  <span className="muted">選項 0{i + 1}</span>
                )}
              </span>
              {remove ? (
                <button onClick={() => remove(i)} aria-label="移除此卡">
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
              <b className="score">{v.score.toFixed(0)}</b>
            </div>
            <div className="row card-sample">
              <Tier value={v.tier} />
              <small>
                {v.games ? num(v.games) + " 場" : "機制評估"}{" "}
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
                      t?.includes("溢出") ||
                      t?.includes("不合") ||
                      t?.includes("風險極高") ||
                      t?.includes("偏向娛樂") ||
                      /遞減|效益偏低|沒收|遠程減半|全場高風險|缺單招爆發/.test(
                        t ?? "",
                      )
                        ? "bad"
                        : "accent"
                    }
                  >
                    {t}
                  </span>
                ))}
            </div>
            <p className="description">{text(aug)}</p>
            {v.route && (
              <CardRoute
                route={v.route}
                items={c.items}
                targets={c.targets}
                hud={hud}
              />
            )}
            <button className="confirm" onClick={() => confirm(i)}>
              {first && reroll ? (
                <>
                  <Shuffle size={14} />
                  低於同級卡池 P65 · 可重骰
                </>
              ) : (
                "記錄此卡"
              )}
              <ArrowRight size={14} />
            </button>
          </div>
        );
      })}
    </div>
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
  if (!steps.length) return <p className="muted">尚無可靠出裝資料</p>;
  const next = steps.find((x) => !x.owned);
  return (
    <div className={"path " + (compact ? "compact" : "")}>
      {steps.map((x, i) => (
        <div
          className={
            "step " +
            (x.owned
              ? "owned"
              : live && x.available
                ? "buy"
                : next === x
                  ? "next"
                  : "")
          }
          key={x.id}
          title={x.item.name}
        >
          <small>{compact ? i + 1 : "第 " + (i + 1) + " 件"}</small>
          <span className="relative">
            <Icon data={x.item} square size={compact ? 36 : 40} />
            {x.owned && <Check className="checked" size={17} />}
          </span>
          {!compact && <span className="item-name">{x.item.name}</span>}
          <b>
            {x.owned
              ? "已擁有"
              : !x.item.price
                ? "—"
                : live && x.available
                  ? "可購買"
                  : live && next === x
                    ? "差 " + num(x.left)
                    : num(x.price) + "G"}
          </b>
        </div>
      ))}
    </div>
  );
}
export type ShopData = {
  decisionCallout?: { badge: string; text: string; urgent: boolean };
  updateVersion?: string;
  hasOffer?: boolean;
  pickedCount?: number;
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
  return {
    decisionCallout,
    name: db.champ[frame.id]?.name,
    style: a.activeStyle?.label ?? "自動",
    collapsed,
    keyHint,
    opening: (frame.time ?? 0) < 45,
    dead: !!frame.dead,
    gold: frame.gold ?? 0,
    steps: steps.slice(0, 6),
    notes: a.build.notes,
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
        <span>敵方傷害傾向</span>
        {d.ap != null ? (
          <b>
            <span style={{ color: "var(--magic)" }}>AP {d.ap}%</span> · AD{" "}
            {100 - d.ap}%
          </b>
        ) : (
          <small>等待資料</small>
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
            高回復 · 重傷可降低治療
          </span>
        ) : (
          <small>回復來源 {d.healing} 位</small>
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
  const next = d.steps.find((s) => !s.owned);
  const status = !next
    ? "已完成"
    : !next.item.price
      ? "待估價"
      : next.available
        ? "可買"
        : "差 " + num(next.left) + " G";
  const healing = d.healing >= 2 && <span className="heal-alert">重傷</span>;
  const ap = d.ap == null ? "AP —" : "AP " + d.ap + "%";
  const gold = <b className="shop-gold">{num(d.gold)} G</b>;
  if (d.collapsed)
    return (
      <div className="shop-float micro-pill">
        {next ? <Icon data={next.item} square size={26} /> : <Check />}
        <strong className={next?.available ? "ok" : ""}>
          {status}
          {next?.available && " · " + next.item.name}
        </strong>
        {gold}
        <span className="pill-threat">
          <span className="shop-magic">{ap}</span>
          {healing}
        </span>
        <kbd>{d.keyHint ?? "Alt+B"}</kbd>
      </div>
    );
  return (
    <div className="shop-float tactical-drawer">
      <div className="shop-head">
        <b className="display">RZ</b>
        <div className="shop-hero">
          <strong>{d.name}</strong>
          <span>{d.style}</span>
        </div>
        <span className="buy-phase">
          {d.dead ? "死亡購裝" : d.opening ? "開局購裝" : "對戰中"}
        </span>
        {gold}
      </div>
      <div className="shop-route">
        <div className="shop-items">
          {d.steps.slice(0, 6).map((step) => (
            <span
              key={step.id}
              className={
                step.owned
                  ? "owned"
                  : step.available
                    ? "ready"
                    : step === next
                      ? "next"
                      : ""
              }
            >
              <Icon data={step.item} square size={30} />
              {step.owned && <Check />}
            </span>
          ))}
        </div>
        <div className="shop-callout">
          <strong>{next?.item.name ?? "裝備路線"}</strong>
          <b className={next?.available ? "ok" : ""}>{status}</b>
        </div>
      </div>
      <div className="shop-context">
        <div className="adapt-reason">
          {[
            d.pickedCount != null ? `已記 ${d.pickedCount}/4` : "",
            d.notes[0] || "依建議順序購裝",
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
              有新版 v{d.updateVersion} · 賽後查看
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
          <span>暴擊 {Math.min(100, Math.round(d.crit * 100))}%</span>
          <span>攻速 {d.speed?.toFixed(2) ?? "—"}</span>
        </div>
      </div>
    </div>
  );
}
// The closest two relics differ by 65 units vertically on this 1000-unit
// square. Keep their badges below that height at every monitor DPI.
export function MinimapHUD({ data }: { data: MapTimers }) {
  return (
    <svg
      className="minimap-hud"
      viewBox="0 0 1000 1000"
      aria-label="小地圖計時"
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

type OverlayData = OfferData | ShopData | MapTimers | null;
export function Overlay() {
  const [data, set] = useState<OverlayData>(null);
  useEffect(() => {
    const sub = listen<OverlayData>(location.hash.slice(1), (e) =>
      set(e.payload),
    );
    void sub
      .then(() => invoke<OverlayData>("read_hud"))
      .then(set)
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
      {"cards" in data ? (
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
