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
  Path,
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
          極地大亂鬥
        </h1>
        <div className="rule" />
        <span className="muted">
          {frame.connected ? "已連線 · 等待進入選角" : "等候 League Client"}
        </span>
      </div>
      <div className="split idle">
        <section>
          <div className="row spread">
            <h2>
              <Swords />
              版本英雄
            </h2>
            <ModeToggle value={mode} change={setMode} />
          </div>
          <div className="table idle-rank">
            <div className="thead">
              <span>排名</span>
              <span>英雄</span>
              <span>級別</span>
              <span>勝率</span>
              <span>選用率</span>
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
            完整排行榜 <ArrowRight />
          </button>
        </section>
        <div className="stack">
          <section className="training">
            <div className="training-art" />
            <div className="training-content">
              <div className="eyebrow">PRACTICE　/　{queue(mode)}</div>
              <h2>{modeName(mode)}</h2>
              <div className="row">
                <button
                  className="primary"
                  onClick={() => void u.enter("select", 3, mode)}
                >
                  <MonitorPlay />
                  模擬選角
                </button>
                <button onClick={() => void u.enter("live")}>
                  <Hexagon />
                  模擬海克斯
                </button>
              </div>
            </div>
          </section>
          <section className="tools">
            <div className="row spread">
              <h2>
                <CloudCog />
                對戰準備
              </h2>
              <button className="link" onClick={() => u.setPage("settings")}>
                調整設定 <ArrowRight />
              </button>
            </div>
            {[
              [
                ShoppingBag,
                "自訂裝備配置",
                "選角及換角時自動同步",
                u.config.auto_sync,
              ],
              [
                Layers,
                "開啟商店分頁",
                "自訂裝備 · Tab 2",
                u.config.auto_switch_shop_tab,
              ],
              [
                Zap,
                "符文及召喚師技能",
                "閃現鍵位 · " + u.config.flash,
                u.config.auto_runes && u.config.auto_spells,
              ],
              [
                ScanLine,
                "自動辨識海克斯",
                u.config.scan_key + " 手動掃描",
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
                    {on ? "已開啟" : "未全開"}
                  </span>
                </div>
              );
            })}
          </section>
          <section className="row spread shortcuts">
            <span>
              <kbd>{u.config.scan_key}</kbd> 掃描
            </span>
            <span>
              <kbd>{u.config.hud_key}</kbd> 商店
            </span>
            <span>
              <kbd>{u.config.guide_key}</kbd> 選卡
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
          {modeName(u.activeMode)}　/　{queue(u.activeMode)}　·　
          {manual ? "英雄資料" : "你的英雄"}
        </div>
        <div className="row identity">
          <Icon data={c} size={56} />
          <div>
            <div className="row">
              <h1>{c.name}</h1>
              <Tier value={stats?.tier} />
            </div>
            <span>
              {c.title}　/　{c.alias}
            </span>
          </div>
        </div>
        <div className="row metric">
          <div>
            勝率 <b>{pct(stats?.winRate)}</b>
          </div>
          <div>
            選用率 <b>{pct(stats?.pickRate)}</b>
          </div>
        </div>
        <Balance c={c} />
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
                套用至本場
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
                立即同步至遊戲商店
              </button>
              <button
                disabled={
                  u.pending ||
                  !u.b?.runes.selectedPerkIds.length ||
                  u.analysis.syncAllowed === false
                }
                onClick={() => void u.act("runes")}
              >
                套用符文
              </button>
              <button disabled={u.pending} onClick={() => void u.act("spells")}>
                套用技能
              </button>
            </>
          )}
          {u.activeMode === "mayhem" && (
            <button onClick={() => u.labFor(c.id)}>
              <Hexagon />
              海克斯指南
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
          title={label + " · 以五五波為基準的單項影響，百分點不可直接相加"}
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
        <strong>整隊預估勝率</strong>
        <div className="row">
          <b className={"estimate " + (grade === "D" ? "bad" : "accent")}>
            {pct(estimatedWr)}
          </b>
          <span className="grade">{grade}</span>
        </div>
      </div>
      <div className="row spread wrap">
        <span>
          個人均勝 {pct(naiveAvgWr)} · 陣容修正{" "}
          <b className={compDeltaPp < 0 ? "bad" : "ok"}>{pp(compDeltaPp)}</b>
        </span>
        <small>模型推算 · 隊友換角即時重算</small>
      </div>
      <Factors items={factors} compact />
      <div className="row spread">
        <span className="accent">物傷 {ad}%</span>
        <span className="ap-share">魔傷 {100 - ad}%</span>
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
      !n ? "欠" + axes[i] : n >= 4 && i < 2 ? n + " 位" + axes[i] : "",
    )
    .filter(Boolean);
  return (
    <section className="team">
      <div className="row spread">
        <h2>
          <Users />
          陣容診斷
        </h2>
        <small>己方 {list.length}/5</small>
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
          {alerts.join(" · ") || "傷害及功能分佈均衡"}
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
                ? "模擬同步"
                : u.game.phase === "live"
                  ? "本局即時出裝請看浮窗"
                  : "已儲存開局裝備頁") +
              " · " +
              (u.db.champ[u.current]?.name ?? "") +
              " · " +
              result.patch +
              " · " +
              result.method +
              " " +
              result.time
            : u.pending
              ? "同步中…"
              : "尚未核實裝備配置")}
      </div>
      <div className="row spread">
        <span
          className={
            result?.tab === "ok" || result?.tab === "local" ? "ok" : "muted"
          }
        >
          {result?.tab === "ok"
            ? "商店分頁已設為「自訂裝備」Tab 2"
            : result?.tab === "local"
              ? "本機商店已設為「裝備配置」Tab 2（進場若開推薦頁，按 Ctrl+Tab）"
              : result?.tab ||
                (!u.config.auto_switch_shop_tab
                  ? "自動切換已關閉"
                  : "尚未確認商店分頁")}
        </span>
        <button className="link" onClick={() => void u.act("tab")}>
          切換預設分頁
        </button>
      </div>
      {(result?.spells || result?.runes) && (
        <small>
          {[
            ["符文", result.runes],
            ["技能", result.spells],
          ]
            .map(([k, v]) => (v ? k + (v === "ok" ? "已套用" : " · " + v) : ""))
            .join("　")}
        </small>
      )}
    </div>
  );
}
const healthText = {
  strong: "強勢",
  viable: "可用",
  weak: "偏弱",
  unobserved: "娛樂",
  invalid: "失效",
};
export function HealthBadge({ health: h }: { health?: StyleHealth }) {
  if (!h) return null;
  const data = { live: "即時資料", snapshot: "離線快照", stale: "舊版資料" }[
    h.freshness
  ];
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
    <div className="playstyle-strip" role="group" aria-label="出裝流派">
      {playstyles.length > 1 ? (
        <div className="playstyle-options">
          <button
            aria-pressed={selected === "auto"}
            onClick={() => u.selectStyle("auto")}
          >
            {selected === "auto" ? "自動 · " + active.label : "自動"}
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
                  <span className="tech-tag">黑科技</span>
                )}
                <HealthBadge health={style.health} />
              </button>
            ))}
          {policy === "balanced" && hidden.length > 0 && (
            <button
              aria-expanded={showAll}
              onClick={() => setExpanded(showAll ? "" : key)}
            >
              {showAll ? "收起玩法" : "更多玩法 (+" + hidden.length + ")"}
            </button>
          )}
        </div>
      ) : (
        <b className="playstyle-name">
          {active.label}
          <HealthBadge health={h} />
        </b>
      )}
      <small className="playstyle-reason">{active.reason}</small>
      {!active.conversion && (playstyles.length > 1 || h) && (
        <button
          className="style-pin"
          aria-pressed={pinned}
          title={pinned ? "已釘選預設 · 取消" : "設為本英雄預設"}
          disabled={
            u.evaluated === false || (!pinned && h?.syncAllowed === false)
          }
          onClick={togglePin}
        >
          <Pin />
          {pinned ? "已設為預設" : "設為預設"}
        </button>
      )}
      {h && h.freshness !== "live" && (
        <small className="muted">
          {h.patch} · {h.freshness === "snapshot" ? "快照" : "舊版資料"}
        </small>
      )}
      {risk && (
        <div className="style-risk">
          {h.summary}
          {h.status === "weak" && h.deltaBest != null && h.deltaBest < 0
            ? "（較最佳流派約 " + h.deltaBest.toFixed(1) + " 個百分點）"
            : ""}{" "}
          · 仍可自由遊玩並同步商店
        </div>
      )}
      {h?.status === "invalid" && (
        <div className="style-risk invalid">{h.summary} · 無法同步</div>
      )}
      {(active.scalingNote || keys.length > 0) && (
        <div className="style-note">
          <span>{active.scalingNote}</span>
          {keys.length > 0 && (
            <div className="row" aria-label="流派核心海克斯">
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
          商店配置
        </h2>
        <small>
          {b?.source} {u.detail?.offline ? "· 離線快照" : ""}
        </small>
      </div>
      {b ? (
        <>
          <PlaystyleSelector u={u} />
          <div className="loadout">
            <div>
              <small>起手 · 1,400 G</small>
              <div className="row">
                {b.starter.map((i, j) => (
                  <Icon data={db.item[i]} size={36} square key={j} />
                ))}
              </div>
            </div>
            <div>
              <small>鞋子</small>
              <div className="row">
                {b.boots.slice(0, full ? 3 : 1).map((i) => (
                  <Icon key={i} square size={30} data={db.item[i]} />
                ))}
              </div>
            </div>
            <div>
              <small>技能主點</small>
              <div className="row">
                {b.skills.map((key) => (
                  <kbd key={key}>{key}</kbd>
                ))}
              </div>
            </div>
            <div>
              <small>召喚師技能 · {b.spellMode}</small>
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
          <Path steps={u.steps.slice(0, full ? 6 : 4)} />
          <Decisions cards={u.analysis.build.decisions} />
          <div className="row runes">
            <small>符文 · {queue(u.activeMode)}</small>
            {b.runes.selectedPerkIds.slice(0, 6).map((id, i) => (
              <Icon key={i} data={db.rune[id]} size={i ? 24 : 30} />
            ))}
          </div>
          {(full || u.analysis.activeStyle?.curated) && (
            <>
              {b.games && (
                <small>
                  {b.single ? "熱門裝備參考" : "核心組合勝率"} {pct(b.coreWr)} ·{" "}
                  {num(b.games)} 場
                </small>
              )}
              {[b.late, b.counter].map((items, i) => (
                <div key={i} className="row wrap">
                  <small>{i ? "局勢" : "延伸"}</small>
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
        <p className="muted">正在整理出裝…</p>
      )}
    </section>
  );
}
function Select({ u }: { u: Ready }) {
  const { teamPlan } = u;
  const candidates = rankBench(u.db, u.game, teamPlan);
  const c = u.db.champ[u.game.id];
  if (!c) return <section>等待選擇英雄…</section>;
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
              候選區分析
            </h2>
            <small className={teamPlan?.shouldSwap ? "ok" : ""}>
              {teamPlan
                ? teamPlan.shouldSwap
                  ? "建議交換 · " + u.db.champ[teamPlan.bestId]?.name
                  : "建議保留目前英雄"
                : "等待整隊勝率推算"}
            </small>
          </div>
          <div className="table bench">
            <div className="thead">
              <span title="模型推算 · 較目前陣容增加至少 1.5 個百分點才建議交換">
                換後整隊勝率 / 變化
              </span>
              <span>英雄</span>
              <span>個人勝率</span>
              <span>陣容與技能聯動</span>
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
                    title={ranking && "模型推算 · " + ranking.projectedGrade}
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
                    <Balance c={c} small />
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
                  <small className="ok">使用中</small>
                ) : (
                  <button
                    disabled={u.pending}
                    onClick={() => void u.act("swap", c.id)}
                  >
                    交換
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
      <small>已記錄 {u.picks.length}/4</small>
      {u.picks.map((id) => (
        <button
          key={id}
          onClick={() => u.setPicks((old) => old.filter((x) => x !== id))}
        >
          <Icon data={u.db.aug[id]} size={24} />
          {u.db.aug[id]?.name}
          <X size={13} />
        </button>
      ))}
      {!u.picks.length && <small>尚未選擇</small>}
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
          敵方針對與海克斯威脅
        </h2>
        <small>
          {e
            ? `AP ${e.apPct ?? "—"}% · 坦克 ${e.tankCount} · 疊血 ${e.hpStackers} · 物防 ${e.armorStackers} · 魔防 ${e.mrStackers} · 回復 ${e.healCount} · 護盾 ${e.shieldCount}`
            : "等待敵方資料"}
        </small>
        {u.game.mode === "mayhem" && (
          <div className="row wrap">
            {(
              [
                ["giant", "敵方巨人/疊血"],
                ["heal", "敵方吸血海克斯"],
                ["shield", "敵方厚盾海克斯"],
                ["resist", "敵方雙防海克斯"],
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
          AD {ad}% / AP {100 - ad}% · 前排 {frontline} · 開戰 {hardEngage} ·
          切坦 {tankShred} · 等級 {comp.grade}
        </span>
      </div>
    );
  };
  return (
    <section className="matchup">
      <div className="row spread wrap">
        <h2>
          <Swords />
          雙方陣容勝率對比
        </h2>
        <small>模型推算 · 依版本勝率、陣容結構、425 組連招與雙方克制計算</small>
      </div>
      <div className="row spread matchup-odds">
        <strong>
          我方 <b>{m.allyWinPct.toFixed(1)}%</b>
        </strong>
        <strong>
          <b>{m.enemyWinPct.toFixed(1)}%</b> 敵方
        </strong>
      </div>
      <div className="match-track">
        <div style={{ width: m.allyWinPct + "%" }} />
      </div>
      <div className="match-teams">
        {side(m.allyComp, [game.id, ...(game.team ?? [])])}
        {side(m.enemyComp, game.enemies?.map((e) => e.id) ?? [])}
      </div>
      <Factors items={m.matchupFactors} />
      <div className="opening">
        <strong>開局打法提示</strong>
        {m.gameplan}
      </div>
    </section>
  );
}
const slotLabels = {
  blue_inner: "藍內",
  blue_outer: "藍外",
  red_outer: "紅外",
  red_inner: "紅內",
};
export function TimerStrip({
  timers,
  log,
}: {
  timers: MapTimers;
  log: (message: string) => void;
}) {
  return (
    <section className="map-timers" aria-label="地圖物件計時（兵營 ＆ 補血包）">
      <strong>
        地圖物件計時<small>兵營 ＆ 補血包</small>
      </strong>
      {timers.inhibs.map((t) => (
        <span key={t.key} className={t.key === "inhib_blue" ? "blue" : "red"}>
          {t.key === "inhib_blue" ? "藍方兵營" : "紅方兵營"}
          <b className="mono">
            {t.remaining > 0 ? countdown(t.remaining) : "存活"}
          </b>
        </span>
      ))}
      {timers.relics.map((t) => (
        <button
          key={t.key}
          disabled={t.state === "initial"}
          title={
            t.state === "initial"
              ? "等待首次生成"
              : t.state === "ready"
                ? "記錄拾取，開始 92.5 秒倒數"
                : "清除倒數，標記為就緒"
          }
          onClick={() =>
            void invoke("trigger_relic", { slot: t.slot }).catch((e) =>
              log(String(e)),
            )
          }
        >
          {slotLabels[t.slot]}
          <b className="mono">
            {t.remaining > 0 ? countdown(t.remaining) : "就緒"}
          </b>
        </button>
      ))}
    </section>
  );
}
function Live({ u }: { u: Ready }) {
  const { db, game, shopPayload: d, analysis: a } = u;
  return (
    <div className="stack">
      <section className="row spread live-title">
        <div className="row">
          <Icon data={db.champ[game.id]} size={50} />
          <div>
            <small>
              {modeName(game.mode)}　·　
              {game.loading ? "對戰載入中" : "LV " + game.level}
            </small>
            <h2>{db.champ[game.id]?.name}</h2>
          </div>
        </div>
        {game.mode === "mayhem" && <Picks u={u} />}
        <div className="row wrap">
          {!game.loading && (
            <span className="row accent mono">
              <Coins />
              {num(game.gold)} G
            </span>
          )}
          <button onClick={() => u.setShop(!u.shop)}>
            {u.shop ? <Check /> : <ShoppingBag />}商店浮窗
          </button>
          {u.demo && (
            <>
              <button onClick={u.toggleDemoLife}>
                {game.dead ? "模擬存活精簡" : "模擬死亡展開"}
              </button>
              <button onClick={() => u.setPreview(!u.preview)}>
                <MonitorPlay />
                {u.preview ? "收起原生浮窗" : "預覽原生浮窗"}
              </button>
            </>
          )}
        </div>
      </section>
      {!game.loading && game.timers && (
        <TimerStrip timers={game.timers} log={u.log} />
      )}
      <PermanentDecisions db={db} plan={u.teamPlan} />
      <MatchupPanel u={u} />
      <EnemyPanel u={u} />
      {game.mode === "mayhem" && (
        <section className="offers">
          <div className="row spread">
            <h2>
              <Compass />
              海克斯選卡比較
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
                      {n} 選 1
                    </button>
                  ))}
                </>
              ) : (
                <button onClick={() => void invoke("scan", { light: false })}>
                  <ScanLine />
                  {u.config.scan_key} 掃描
                </button>
              )}
              <button onClick={() => u.labFor(game.id)}>手動選卡</button>
              {u.options.length > 0 && (
                <button onClick={u.dismiss}>收起</button>
              )}
            </div>
          </div>
          <PlaystyleSelector u={u} />
          {u.options.length && u.data ? (
            <Cards data={u.data} confirm={u.confirm} />
          ) : (
            <p className="muted">
              等待選卡畫面 · {u.config.scan_key} 可即時掃描，Alt +
              數字鍵記錄實際選擇。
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
              即時出裝
            </h2>
            <div className="row">
              <small>按持有散件計算差額</small>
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
                  同步商店
                </button>
              )}
            </div>
          </div>
          {game.mode === "aram" && <PlaystyleSelector u={u} />}
          <small>
            本局即時出裝請看浮窗
            {game.mode === "mayhem" ? "（選卡後按 Alt+1–4 記錄以連動）" : ""}
          </small>
          <Path steps={u.steps.slice(0, 6)} live />
          <Decisions cards={a.build.decisions} />
          <div className="pills">
            {a.build.notes.map((t) => (
              <span key={t} className="accent">
                {t}
              </span>
            ))}
          </div>
          <div className="row wrap">
            <small>持有物品</small>
            {game.owned?.map((id, i) => (
              <Icon key={i} data={db.item[id]} size={28} square />
            ))}
          </div>
          <SyncStatus u={u} />
        </section>
        <section className="stack">
          <h2>
            <ShieldCheck />
            {u.demo && u.shop ? "商店浮窗預覽" : "敵方概況"}
          </h2>
          {d && (u.demo && u.shop ? <ShopHUD data={d} /> : <Threat data={d} />)}
          <div className="row">
            {game.enemies?.map((x, i) => (
              <Icon data={db.champ[x.id]} key={i} />
            ))}
          </div>
          <small>傷害傾向按英雄、裝備、等級及戰績估算</small>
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
