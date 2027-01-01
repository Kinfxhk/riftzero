import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  Check,
  Crown,
  Shield,
  ArrowRight,
  Coins,
  Shuffle,
  X,
  CircleAlert,
  Swords,
} from "lucide-react";
import {
  type IconData,
  type Champ,
  type DB,
  type Aug,
  type Step,
  type Frame,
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
  threat,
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
            基礎 {signed(d.base)}　陣容 {signed(d.comp)}　聯動 {signed(d.combo)}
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
export type OfferData = {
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
        const style = hud
          ? {
              left: aligned(i, cards.length, centers) + "%",
              width: (cards.length === 4 ? 23 : 28) + "%",
            }
          : undefined;
        if (!c)
          return (
            <div className="candidate empty" key={i} style={style}>
              <b>0{i + 1}</b>未辨識
            </div>
          );
        const { stat: v, aug, combo } = c;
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
            style={style}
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
                <Icon data={aug} size={hud ? 29 : 40} />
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
            {combo && !hud && <div className="combo">{combo}</div>}
            <div className="pills">
              {[v.conflict, ...v.notes]
                .filter(Boolean)
                .slice(0, hud ? 1 : 3)
                .map((t, i) => (
                  <span
                    key={i}
                    className={
                      v.conflict || t?.includes("溢出") || t?.includes("不合")
                        ? "bad"
                        : "accent"
                    }
                  >
                    {t}
                  </span>
                ))}
            </div>
            {!hud && <p className="description">{text(aug)}</p>}
            {v.route && (
              <CardRoute
                route={v.route}
                items={c.items}
                targets={c.targets}
                hud={hud}
              />
            )}
            <button
              className="confirm"
              disabled={hud && !data.interactive}
              onClick={() => confirm(i)}
            >
              {first && reroll ? (
                <>
                  <Shuffle size={14} />
                  低於同級卡池 P65 · 可重骰
                </>
              ) : hud && !data.interactive ? (
                "Alt+" + (i + 1) + " 記錄選擇"
              ) : (
                "記錄此卡"
              )}
              {!hud && <ArrowRight size={14} />}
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
export function shopData(
  db: DB,
  frame: Frame,
  steps: Step[],
  a: Analysis,
): ShopData {
  const t = threat(db, frame.enemies ?? []);
  return {
    name: db.champ[frame.id]?.name,
    gold: frame.gold ?? 0,
    steps: steps.slice(0, 6),
    notes: a.build.notes,
    ap: t.ap,
    healing: t.healing,
    guard: t.items.map((id) => db.item[id]),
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
  return (
    <div className="shop-float">
      <div className="row spread">
        <div className="row">
          <b className="accent display">RZ</b>
          {d.name}
        </div>
        <b className="row accent">
          <Coins size={15} />
          {num(d.gold)} G
        </b>
      </div>
      <Path steps={d.steps} live compact />
      {next && (
        <b className={next.available ? "ok" : ""}>
          {next.item.name} ·{" "}
          {next.available ? "金幣足夠可買" : "還差 " + num(next.left) + " G"}
        </b>
      )}
      <div className="tiny muted">
        暴擊 {Math.min(100, Math.round(d.crit * 100))}%　攻速{" "}
        {d.speed?.toFixed(2)}　{d.notes.slice(0, 3).join(" · ")}
      </div>
      <Threat data={d} />
    </div>
  );
}
export function Overlay() {
  const [data, set] = useState<OfferData | ShopData | null>(null);
  useEffect(() => {
    const sub = listen<OfferData | ShopData | null>(
      location.hash.slice(1),
      (e) => set(e.payload),
    );
    void sub
      .then(() => invoke<OfferData | ShopData | null>("read_hud"))
      .then(set)
      .catch(() => {});
    return () => {
      void sub.then((fn) => fn());
    };
  }, []);
  if (!data) return null;
  return (
    <div className="overlay">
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
