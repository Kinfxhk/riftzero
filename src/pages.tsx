import { UpdateSettings } from "./updates";
import { useState, useRef, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ArrowLeft,
  Check,
  Copy,
  Download,
  FlaskConical,
  Layers,
  RefreshCw,
  ScanLine,
  Search,
  Settings2,
  Signal,
  Trophy,
  Wifi,
} from "lucide-react";
import { Balance, Cards, Icon, Path, Tier } from "./visuals";
import {
  choose,
  languageCommand,
  matchChampion,
  num,
  pct,
  roleNames,
  text,
  tier,
  type Config,
  type StyleHealth,
  type StyleId,
  modeName,
  categories,
  type Champ,
} from "./domain";
import {
  HealthBadge,
  BuildPanel,
  Hero,
  ModeToggle,
  Picks,
  PlaystyleSelector,
} from "./work";
import type { Ready } from "./useRift";
function Trios({ u }: { u: Ready }) {
  return (
    <section className="trios">
      <h2>
        <Layers />
        實戰三卡組合
      </h2>
      {u.detail?.trios.slice(0, 8).map((t) => (
        <div className="row spread" key={t.ids.join("-")}>
          <div className="row">
            {t.ids.map((id) => (
              <div key={id} className="row">
                <Icon data={u.db.aug[id]} size={27} />
                {u.db.aug[id]?.name}
              </div>
            ))}
          </div>
          <small>{num(t.games)} 場</small>
        </div>
      ))}
      {!u.detail?.trios.length && <p>暫無組合資料</p>}
    </section>
  );
}
function SearchField({
  value,
  set,
  placeholder,
}: {
  value: string;
  set: (s: string) => void;
  placeholder: string;
}) {
  return (
    <label className="search">
      <Search />
      <input
        value={value}
        placeholder={placeholder}
        onChange={(e) => set(e.target.value)}
      />
    </label>
  );
}
export function Lab({ u }: { u: Ready }) {
  const [search, setSearch] = useState(""),
    [q, setQ] = useState(""),
    [record, setRecord] = useState(false);
  const { db, detail, picks, options, offerSize } = u;
  const champions = Object.values(db.champ)
    .filter((c) => matchChampion(c, search))
    .sort((a, b) => a.alias.localeCompare(b.alias));
  const augs = Object.values(db.aug)
    .filter((a) =>
      (a.name + " " + a.key + " " + (a.en ?? "") + " " + (a.cn ?? ""))
        .toLowerCase()
        .includes(q.toLowerCase()),
    )
    .sort(
      (a, b) =>
        (detail?.stats[a.id]?.rank ?? 999) - (detail?.stats[b.id]?.rank ?? 999),
    );
  function add(id: number) {
    if (record) {
      u.setPicks((x) => choose(x, id));
      u.setOptions((x) => x.filter((i) => i !== id));
    } else if (options.length < offerSize && !picks.includes(id))
      u.setOptions((x) => choose(x, id));
  }
  return (
    <div className="stack">
      <div className="row spread">
        <h1 className="page-title">
          <FlaskConical />
          海克斯選卡助手
        </h1>
        <div className="row">
          <SearchField
            value={search}
            set={setSearch}
            placeholder="搜尋英雄 / Alias"
          />
          <select
            aria-label="分析英雄"
            value={u.current}
            onChange={(e) => u.labFor(Number(e.target.value))}
          >
            {!champions.find((c) => c.id === u.current) && (
              <option value={u.current}>{db.champ[u.current]?.name}</option>
            )}
            {champions.map((c) => (
              <option key={c.id} value={c.id}>
                {c.name} · {c.alias}
              </option>
            ))}
          </select>
          {search && (
            <button
              disabled={!champions.length}
              onClick={() => {
                u.labFor(champions[0].id);
                setSearch("");
              }}
            >
              套用 {champions[0]?.name}
            </button>
          )}
        </div>
      </div>
      <section className="stack">
        <div className="row spread">
          <Picks u={u} />
          <div className="row">
            <div className="switch">
              {[3, 4].map((i) => (
                <button
                  key={i}
                  className={offerSize === i ? "selected" : ""}
                  onClick={() => {
                    u.setSize(i);
                    u.setOptions((a) => a.slice(0, i));
                  }}
                >
                  {i} 選 1
                </button>
              ))}
            </div>
            <button onClick={() => u.setOptions([])}>清除比較</button>
          </div>
        </div>
        <PlaystyleSelector u={u} />
        {u.data && options.length ? (
          <Cards
            data={u.data}
            confirm={(i) => {
              if (picks.length < 4) {
                u.setPicks((x) => choose(x, options[i]));
                u.setOptions([]);
              }
            }}
            remove={(i) => u.setOptions((x) => x.filter((_, j) => j !== i))}
          />
        ) : (
          <div className="callout">
            按遊戲畫面由左至右加入候選卡，最多可比較 {offerSize}{" "}
            張。選卡後會重算出裝。
          </div>
        )}
        <div className="row spread">
          <div className="switch">
            <button
              className={!record ? "selected" : ""}
              onClick={() => setRecord(false)}
            >
              加入比較 {options.length}/{offerSize}
            </button>
            <button
              className={record ? "selected" : ""}
              onClick={() => setRecord(true)}
            >
              記錄已選
            </button>
          </div>
          <SearchField value={q} set={setQ} placeholder="搜尋海克斯" />
        </div>
        <div className="catalog">
          {augs.map((a) => (
            <button
              key={a.id}
              title={text(a)}
              disabled={
                picks.includes(a.id) ||
                (record
                  ? picks.length >= 4
                  : options.includes(a.id) || options.length === offerSize)
              }
              onClick={() => add(a.id)}
            >
              <Icon data={a} size={29} />
              <span>{a.name}</span>
              {picks.includes(a.id) && <Check />}
            </button>
          ))}
        </div>
      </section>
      <div className="split bottom">
        <section className="stack">
          <div className="row spread">
            <h2>動態出裝</h2>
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
              同步動態出裝到商店
            </button>
          </div>
          <Path steps={u.steps.slice(0, 5)} />
          <div className="pills">
            {u.analysis.build.notes.map((t) => (
              <span className="accent" key={t}>
                {t}
              </span>
            ))}
          </div>
        </section>
        <Trios u={u} />
      </div>
    </div>
  );
}
const filters = { all: "全部英雄", tech: "黑科技總覽", ...categories };
type Filter = keyof typeof filters;
type Summary = Record<number, Partial<Record<StyleId, StyleHealth>>>;
const byHealth = {
  all: "全部",
  recommended: "本版推薦",
  weak: "偏弱慎選",
  unobserved: "娛樂實驗",
};
type HealthFilter = keyof typeof byHealth;

export function LazyExplorer({
  u,
  filter,
  champs,
}: {
  u: Ready;
  filter: Exclude<Filter, "all">;
  champs: Champ[];
}) {
  const [health, setHealth] = useState<Summary>({});
  const [selected, setSelected] = useState<HealthFilter>("all");
  const container = useRef<HTMLDivElement>(null);
  const ids = [
    ...new Set(
      u.offmetaIndex
        .filter(
          (b) =>
            champs.some((c) => c.id === b.champId) &&
            (filter === "tech" || filter === b.category),
        )
        .map((b) => b.champId),
    ),
  ].join(",");
  useEffect(() => {
    setHealth({});
    if (!ids) return;
    const session = crypto.randomUUID();
    const call = (action: string, ids: number[]) =>
      invoke<Summary>("health_cache", { mode: u.mode, session, action, ids });
    let alive = true;
    let running = 0;
    const requested = new Set<number>();
    const visible = new Set<Element>();
    const pump = () => {
      if (!alive) return;
      for (const row of visible) {
        if (running >= 2) return;
        const id = Number(row.getAttribute("data-champ"));
        if (!row.isConnected || requested.has(id)) continue;
        requested.add(id);
        running++;
        void call("load", [id])
          .then((result) => {
            if (alive) setHealth((old) => ({ ...old, ...result }));
          })
          .catch(() => {
            if (alive) setHealth((old) => ({ ...old, [id]: {} }));
          })
          .finally(() => {
            running--;
            pump();
          });
      }
    };
    const observer = new IntersectionObserver((entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) visible.add(entry.target);
        else visible.delete(entry.target);
      }
      pump();
    });
    // Read existing summaries without requesting details. Observe only uncached rows.
    void call("cached", ids.split(",").map(Number))
      .then((result) => {
        if (!alive) return;
        setHealth(result);
        Object.keys(result).forEach((id) => requested.add(+id));
      })
      .catch(() => {})
      .finally(() => {
        if (alive)
          container.current
            ?.querySelectorAll("[data-champ]")
            .forEach((row) => observer.observe(row));
      });
    return () => {
      alive = false;
      observer.disconnect();
      void call("cancel", []).catch(() => {});
    };
  }, [ids, u.db, u.mode, filter]);
  return (
    <>
      <div className="playstyle-options" role="group" aria-label="版本表現">
        {(Object.keys(byHealth) as HealthFilter[]).map((key) => (
          <button
            key={key}
            aria-pressed={selected === key}
            onClick={() => setSelected(key)}
          >
            {byHealth[key]}
          </button>
        ))}
      </div>
      <div ref={container}>
        <Explorer
          u={u}
          filter={filter}
          champs={champs}
          health={health}
          selected={selected}
        />
      </div>
    </>
  );
}
export function Explorer({
  u,
  filter,
  champs,
  health = {},
  selected = "all",
}: {
  health?: Summary;
  selected?: HealthFilter;
  u: Ready;
  filter: Exclude<Filter, "all">;
  champs: Champ[];
}) {
  const allowed = new Set(champs.map((c) => c.id));
  const builds = u.offmetaIndex.filter((b) => {
    if (!allowed.has(b.champId) || (filter !== "tech" && b.category !== filter))
      return false;
    const h = health[b.champId]?.[b.style];
    return (
      selected === "all" ||
      !health[b.champId] ||
      (selected === "recommended" ? h?.autoEligible : h?.status === selected)
    );
  });
  return (
    <div className="tech-list">
      {builds.length === 0 && <p className="muted">沒有符合篩選條件的流派</p>}
      {builds.map((b) => {
        const c = u.db.champ[b.champId];
        return (
          <button
            data-champ={b.champId}
            key={b.champId + "/" + b.style}
            disabled={selected !== "all" && !health[b.champId]}
            onClick={() => u.inspectBuild(b)}
          >
            {selected !== "all" && !health[b.champId] ? (
              <span className="row">{c.name} · 待評估</span>
            ) : (
              <>
                <span className="row">
                  <Icon data={c} size={40} />
                  {c.name}
                </span>
                <span>
                  <strong>{b.title}</strong>
                  <small className="tech-tag">{categories[b.category]}</small>
                  {health[b.champId]?.[b.style] ? (
                    <HealthBadge health={health[b.champId][b.style]} />
                  ) : (
                    <small className="muted">
                      {" "}
                      · {health[b.champId] ? "暫無資料" : "待評估"}
                    </small>
                  )}
                </span>
                <span className="row">
                  {b.core.slice(0, 3).map((id) => (
                    <Icon key={id} data={u.db.item[id]} square size={24} />
                  ))}
                </span>
                <span className="tech-description">{b.scalingNote}</span>
              </>
            )}
          </button>
        );
      })}
    </div>
  );
}
export function Tiers({ u }: { u: Ready }) {
  const [filter, setFilter] = useState<Filter>("all");
  const [aug, setAug] = useState(false),
    [q, setQ] = useState(""),
    [role, setRole] = useState(""),
    [grade, setGrade] = useState("");
  const { db, mode } = u;
  const c = db.champ[u.inspect];
  if (c)
    return (
      <div className="stack">
        <div className="row spread">
          <button onClick={() => u.setInspect(0)}>
            <ArrowLeft />
            返回排行榜
          </button>
          <ModeToggle value={mode} change={u.setMode} />
        </div>
        <Hero u={u} c={c} manual />
        <div className={mode === "mayhem" ? "split bottom" : "stack"}>
          <BuildPanel full u={u} />
          {mode === "mayhem" && (
            <div className="stack">
              <section>
                <h2>英雄海克斯排行</h2>
                {Object.entries(u.detail?.stats ?? {})
                  .sort(([, a], [, b]) => (a.rank ?? 999) - (b.rank ?? 999))
                  .slice(0, 5)
                  .map(([id, st]) => (
                    <div className="row spread topaug" key={id}>
                      <div className="row">
                        <Icon data={db.aug[+id]} size={30} />
                        {db.aug[+id]?.name}
                        <Tier value={st.tier} />
                      </div>
                      <small>
                        #{st.rank} / {st.total} · {num(st.games)} 場
                      </small>
                    </div>
                  ))}
              </section>
              <Trios u={u} />
            </div>
          )}
        </div>
      </div>
    );
  const champs = Object.values(db.champ)
    .filter(
      (c) =>
        matchChampion(c, q) &&
        (!role || c.roles.includes(role)) &&
        (!grade || tier(c[mode]?.tier) === grade),
    )
    .sort(
      (a, b) =>
        (a[mode]?.tier ?? 9) - (b[mode]?.tier ?? 9) ||
        (b[mode]?.winRate ?? 0) - (a[mode]?.winRate ?? 0),
    );
  const augs = Object.values(db.aug)
    .filter(
      (a) =>
        (a.name + a.key + a.en + a.cn)
          .toLowerCase()
          .includes(q.toLowerCase()) &&
        (!grade || tier(a.tier) === grade),
    )
    .sort(
      (a, b) =>
        (a.tier ?? 9) - (b.tier ?? 9) || (b.pickRate ?? 0) - (a.pickRate ?? 0),
    );
  return (
    <div className="stack">
      <div className="row spread">
        <h1 className="page-title">
          <Trophy />
          英雄與海克斯榜
        </h1>
        <ModeToggle
          value={mode}
          change={(m) => {
            u.setMode(m);
            setAug(false);
          }}
        />
      </div>
      <section className="stack">
        <div className="row spread">
          <div className="switch">
            <button
              className={!aug ? "selected" : ""}
              onClick={() => {
                setAug(false);
                setQ("");
              }}
            >
              英雄
            </button>
            {mode === "mayhem" && (
              <button
                className={aug ? "selected" : ""}
                onClick={() => {
                  setAug(true);
                  setQ("");
                }}
              >
                海克斯
              </button>
            )}
          </div>
          <div className="row">
            <SearchField
              value={q}
              set={setQ}
              placeholder={aug ? "搜尋海克斯" : "搜尋英雄 / Alias"}
            />
            {!aug && (
              <select
                aria-label="定位"
                value={role}
                onChange={(e) => setRole(e.target.value)}
              >
                <option value="">全部定位</option>
                {Object.entries(roleNames).map(([r, l]) => (
                  <option key={r} value={r}>
                    {l}
                  </option>
                ))}
              </select>
            )}
            <select
              aria-label="級別"
              value={grade}
              onChange={(e) => setGrade(e.target.value)}
            >
              <option value="">全部級別</option>
              {["S+", "S", "A", "B", "C"].map((t) => (
                <option key={t}>{t}</option>
              ))}
            </select>
          </div>
        </div>
        {!aug && (
          <div
            className="playstyle-options tech-filters"
            role="group"
            aria-label="流派分類"
          >
            {(Object.keys(filters) as Filter[]).map((id) => (
              <button
                key={id}
                aria-pressed={filter === id}
                onClick={() => setFilter(id)}
              >
                {filters[id]}
              </button>
            ))}
          </div>
        )}
        {aug ? (
          <div className="aug-grid">
            {augs.map((a) => (
              <article key={a.id}>
                <div className="row spread">
                  <strong className="row">
                    <Icon data={a} />
                    {a.name}
                    <Tier value={a.tier} />
                  </strong>
                  <small>選用 {pct(a.pickRate)}</small>
                </div>
                <p>{text(a)}</p>
              </article>
            ))}
          </div>
        ) : filter !== "all" ? (
          <LazyExplorer
            key={mode + filter}
            u={u}
            filter={filter}
            champs={champs}
          />
        ) : (
          <div className="table ranking">
            <div className="thead">
              <span>排名</span>
              <span>英雄</span>
              <span>級別</span>
              <span>勝率</span>
              <span>選用率</span>
              <span>單中平衡調整</span>
            </div>
            {champs.map((c, i) => (
              <button key={c.id} onClick={() => u.setInspect(c.id)}>
                <b className="muted">{String(i + 1).padStart(2, "0")}</b>
                <div className="row">
                  <Icon data={c} size={40} />
                  <div>
                    {c.name}
                    <small>
                      {c.alias} · {roleNames[c.roles[0]]}
                    </small>
                  </div>
                </div>
                <Tier value={c[mode]?.tier} />
                <b>{pct(c[mode]?.winRate)}</b>
                <span className="mono">{pct(c[mode]?.pickRate)}</span>
                <Balance c={c} />
              </button>
            ))}
          </div>
        )}
        {!(aug ? augs : champs).length && <p>沒有符合條件的資料</p>}
      </section>
    </div>
  );
}
const switches: [keyof Config, string][] = [
  ["auto_sync", "自動同步商店裝備配置"],
  ["auto_switch_shop_tab", "自動切換至自訂裝備分頁 · Tab 2"],
  ["auto_runes", "自動套用 [RiftZero] 符文頁"],
  ["auto_spells", "自動套用召喚師技能"],
  ["auto_accept", "自動接受對戰 · 單中 / 海克斯大亂鬥"],
  ["watch", "自動偵測海克斯選卡"],
  ["minimap_timers", "小地圖計時浮窗（兵營＋補血包）"],
  ["shop_hud", "進入對戰時開啟商店浮窗"],
  ["tray", "關閉主視窗時縮到系統匣"],
  ["light", "淺色紙墨主題"],
];
const hudOptions = [
  [
    "minimap_flip",
    "小地圖位置",
    [
      ["auto", "自動偵測"],
      ["right", "右下"],
      ["left", "左下"],
    ],
  ],
  [
    "overlay_mode",
    "商店顯示",
    [
      ["smart", "智慧"],
      ["dead_only", "僅購裝時"],
      ["pill", "固定精簡"],
      ["expanded", "固定展開"],
    ],
  ],
  [
    "overlay_anchor",
    "商店位置",
    [
      ["top_left", "左上"],
      ["top_right", "右上"],
      ["mid_left", "左中"],
      ["bottom_left", "左下"],
      ["bottom_hud", "右下縫隙"],
    ],
  ],
  [
    "overlay_scale",
    "浮窗大小",
    [
      [0.85, "85%"],
      [1, "100%"],
      [1.15, "115%"],
    ],
  ],
  [
    "overlay_opacity",
    "背景不透明度",
    [
      [0.75, "75%"],
      [0.88, "88%"],
      [1, "100%"],
    ],
  ],
] as const;

function HudSettings({ u }: { u: Ready }) {
  const {
    overlay_anchor: anchor,
    overlay_mode: mode,
    overlay_scale: scale,
    overlay_opacity: opacity,
  } = u.config;
  const manual = u.config.minimap_scale_override || 0;
  const [adjust, setAdjust] = useState(manual || 1);
  const pill = mode === "pill";
  const bottomHud = anchor === "bottom_hud";
  const bottomLeft = anchor === "bottom_left";
  const w = bottomHud
    ? Math.min(39, (pill ? 36 : 39) * Math.min(scale, 1.05))
    : bottomLeft
      ? Math.min(54, (pill ? 39 : 51) * scale)
      : (pill ? 39 : 53) * scale;
  const h = bottomHud
    ? Math.min(35, (pill ? 8 : 30) * scale)
    : bottomLeft
      ? Math.min(38, (pill ? 8 : 34) * scale)
      : (pill ? 8 : 37) * scale;
  const x = bottomHud
    ? 224 + (41 - w) / 2
    : anchor === "top_right"
      ? 317 - w
      : 3;
  const y = bottomHud || bottomLeft ? 177 - h : anchor === "mid_left" ? 43 : 19;
  return (
    <section className="hud-settings">
      <div>
        <h2>
          <ScanLine />
          局內浮窗顯示與安全區
        </h2>
        {hudOptions.map(([field, label, options]) => (
          <div className="row spread setting" key={field}>
            {label}
            <div role="group" aria-label={label} className="switch">
              {options.map(([value, name]) => (
                <button
                  key={value}
                  aria-pressed={u.config[field] === value}
                  className={u.config[field] === value ? "selected" : ""}
                  onClick={() => void u.update({ [field]: value })}
                >
                  {name}
                </button>
              ))}
            </div>
          </div>
        ))}
        <div className="row spread setting">
          小地圖縮放微調
          <div className="switch">
            <button
              aria-pressed={!manual}
              className={!manual ? "selected" : ""}
              onClick={() => void u.update({ minimap_scale_override: 0 })}
            >
              自動讀取遊戲設定
            </button>
            <button
              aria-pressed={!!manual}
              className={manual ? "selected" : ""}
              onClick={() => void u.update({ minimap_scale_override: adjust })}
            >
              手動
            </button>
          </div>
        </div>
        {!!manual && (
          <label className="row setting">
            <input
              className="grow"
              type="range"
              min="0.6"
              max="3"
              step="0.05"
              aria-label="小地圖縮放微調"
              value={adjust}
              onChange={(e) => setAdjust(e.currentTarget.valueAsNumber)}
              onPointerUp={(e) =>
                void u.update({
                  minimap_scale_override: e.currentTarget.valueAsNumber,
                })
              }
              onKeyUp={(e) =>
                void u.update({
                  minimap_scale_override: e.currentTarget.valueAsNumber,
                })
              }
            />
            <output className="mono">{adjust.toFixed(2)}×</output>
          </label>
        )}
        <small>
          {mode === "smart" || mode === "dead_only"
            ? "開局 45 秒內或死亡時展開，存活時" +
              (mode === "smart" ? "精簡顯示" : "隱藏") +
              "。按 " +
              u.config.hud_key +
              " 固定展開或恢復自動。"
            : "按 " + u.config.hud_key + " 顯示或隱藏商店浮窗。"}
          {bottomHud
            ? " 右下縫隙會預留小地圖空間。"
            : bottomLeft
              ? " 小地圖靠左時，商店會移到右下縫隙。"
              : ""}
        </small>
      </div>
      <svg
        className="safe-map"
        viewBox="0 0 320 180"
        role="img"
        aria-label="咆哮深淵安全區示意圖"
      >
        <rect width="320" height="180" fill="#010a13" />
        <path d="M42 182 226 -2H284L100 182Z" fill="#102b3d" stroke="#2e5568" />
        <path d="M75 180 255 0" stroke="#40788a" strokeDasharray="4 5" />
        <g fill="#192739" stroke="#3b5060">
          <rect x="3" y="2" width="50" height="14" />
          <rect x="250" y="2" width="67" height="14" />
          <rect x="3" y="102" width="84" height="36" />
          <rect x="62" y="148" width="160" height="29" />
          <rect x="267" y="122" width="50" height="55" />
          <rect x="261" y="76" width="56" height="23" />
        </g>
        <g fill="#b8ccda" fontSize="9" textAnchor="middle">
          <text x="28" y="12">
            目標
          </text>
          <text x="284" y="12">
            KDA / 時間
          </text>
          <text x="45" y="123">
            聊天
          </text>
          <text x="142" y="166">
            技能與金幣
          </text>
          <text x="292" y="152">
            小地圖
          </text>
          <text x="289" y="91">
            通知
          </text>
          <text x="161" y="91" transform="rotate(-45 161 91)" fill="#99eee2">
            咆哮深淵
          </text>
        </g>
        {[0, 1, 2].map((i) => (
          <rect
            key={i}
            x={78 + i * 57}
            y="4"
            width="51"
            height="24"
            stroke="#c8aa6e"
            fill="#42351c"
            fillOpacity={opacity}
          />
        ))}
        <text x="160" y="19" textAnchor="middle" fontSize="9" fill="#f0e6d2">
          選卡
        </text>
        <g data-anchor={anchor}>
          <rect
            x={x}
            y={y}
            width={w}
            height={h}
            stroke="#6be5d9"
            fill="#005a62"
            fillOpacity={opacity}
          />
          <text
            x={x + w / 2}
            y={y + h / 2}
            dominantBaseline="central"
            textAnchor="middle"
            fill="#e1fffb"
            fontSize={pill ? 6 : 10}
          >
            RZ
          </text>
        </g>
      </svg>
    </section>
  );
}

const labels: Record<StyleId, string> = {
  crit: "暴擊射手",
  onhit: "攻速特效",
  lethality: "穿甲消耗",
  ap_burst: "AP 爆發",
  ap_burn: "AP 灼燒",
  tank: "護甲坦克",
  bruiser: "鬥士續戰",
  enchanter: "治療護盾",
  ult_haste: "大招冷卻",
};
export function StyleSettings({ u }: { u: Ready }) {
  const pins = Object.entries(u.config.custom_styles ?? {});
  return (
    <section className="stack">
      <h2>
        <Layers />
        冷門流派與自訂預設
      </h2>
      <div
        className="policy-choices"
        role="group"
        aria-label="冷門流派推薦方式"
      >
        {(
          [
            [
              "balanced",
              "穩健推薦（預設）",
              "優先推薦本版可用流派，更多玩法可隨時展開。",
            ],
            [
              "explore",
              "自由探索",
              "展開所有流派，允許海克斯與陣容解鎖娛樂玩法。",
            ],
            [
              "strict",
              "嚴謹上分",
              "對戰中收起偏弱與娛樂玩法，保留已投入或釘選的路線。",
            ],
          ] as const
        ).map(([policy, label, hint]) => (
          <button
            key={policy}
            aria-pressed={(u.config.offmeta_policy ?? "balanced") === policy}
            onClick={() => void u.update({ offmeta_policy: policy })}
          >
            {label}
            <small>{hint}</small>
          </button>
        ))}
      </div>
      {pins.length ? (
        <div>
          <div className="row spread">
            <strong>個人預設流派 · {pins.length}</strong>
            <button onClick={() => void u.update({ custom_styles: {} })}>
              全部清除
            </button>
          </div>
          {pins.map(([key, style]) => {
            const [mode, id] = key.split(":");
            const name =
              u.offmetaIndex?.find(
                (row) => row.champId === +id && row.style === style,
              )?.title ??
              labels[style] ??
              style;
            return (
              <div className="row spread setting" key={key}>
                <span className="row">
                  <small>{modeName(mode === "aram" ? "aram" : "mayhem")}</small>
                  {u.db.champ[+id]?.name ?? id} · {name}
                </span>
                <button
                  onClick={() => {
                    const custom_styles = { ...u.config.custom_styles };
                    delete custom_styles[key];
                    void u.update({ custom_styles });
                  }}
                >
                  移除
                </button>
              </div>
            );
          })}
        </div>
      ) : (
        <small>尚未設定個人預設流派</small>
      )}
    </section>
  );
}
export function Settings({ u }: { u: Ready }) {
  const c = u.config;
  const [folder, setFolder] = useState(c.folder);
  async function copy() {
    try {
      await navigator.clipboard.writeText(languageCommand);
      u.log("已複製 PowerShell 指令");
    } catch {
      const el = document.createElement("textarea");
      el.value = languageCommand;
      document.body.appendChild(el);
      el.select();
      u.log(
        document.execCommand("copy")
          ? "已複製 PowerShell 指令"
          : "請手動複製下方指令",
      );
      el.remove();
    }
  }
  return (
    <div className="stack">
      <h1 className="page-title">
        <Settings2 />
        設定與診斷
      </h1>
      <UpdateSettings u={u} />
      <StyleSettings u={u} />
      <HudSettings u={u} />
      <div className="split settings">
        <section>
          <h2>
            <Settings2 />
            個人偏好
          </h2>
          <div className="row spread setting">
            閃現鍵位
            <div className="switch">
              {["D", "F"].map((x) => (
                <button
                  key={x}
                  onClick={() => void u.update({ flash: x })}
                  className={c.flash === x ? "selected" : ""}
                >
                  {x}
                </button>
              ))}
            </div>
          </div>
          {switches.map(([k, label]) => (
            <div className="row spread setting" key={k}>
              {label}
              <button
                aria-label={label}
                role="switch"
                aria-checked={!!c[k]}
                className={"toggle " + (c[k] ? "on" : "")}
                onClick={() => void u.update({ [k]: !c[k] })}
              >
                <span />
              </button>
            </div>
          ))}
        </section>
        <div className="stack">
          <section className="stack">
            <div className="row spread">
              <h2>
                <Wifi />
                League Client
              </h2>
              <span className={u.frame.connected ? "ok" : "muted"}>
                {u.frame.connected ? "已連線" : "未連線"}
              </span>
            </div>
            <div className="row">
              <input
                className="grow"
                placeholder="自動偵測 · 或貼上遊戲安裝資料夾"
                value={folder}
                onChange={(e) => setFolder(e.target.value)}
              />
              <button onClick={() => void u.update({ folder })}>儲存</button>
            </div>
            <div className="row spread">
              <h2>
                <ScanLine />
                Windows OCR
              </h2>
              <span className="muted">{u.ocr}</span>
            </div>
            <code>{languageCommand}</code>
            <button onClick={() => void copy()}>
              <Copy />
              複製系統管理員 PowerShell 指令
            </button>
          </section>
          <section>
            <h2>快捷鍵</h2>
            {(
              [
                ["scan_key", "立即掃描", ["F7", "F8", "F9", "F10"]],
                ["hud_key", "切換商店浮窗", ["Alt+B", "Alt+M"]],
                ["guide_key", "海克斯助手", ["Alt+H", "Alt+G"]],
                ["interact_key", "互動模式 · 5 秒", ["Alt+I", "Alt+J"]],
              ] as const
            ).map(([key, label, keys]) => (
              <div className="row spread setting" key={key}>
                {label}
                <select
                  value={c[key]}
                  onChange={(e) => void u.update({ [key]: e.target.value })}
                >
                  {keys.map((x) => (
                    <option key={x}>{x}</option>
                  ))}
                </select>
              </div>
            ))}
            <p>Alt + 1–4 記錄卡片　·　Alt + Esc 收起選卡浮窗</p>
          </section>
        </div>
      </div>
      <section className="stack">
        <div className="row spread">
          <h2>
            <Signal />
            事件記錄
          </h2>
          <button
            onClick={() =>
              void invoke<string>("export_log", {
                logs: [u.ocr, u.db.patch, ...u.logs],
              })
                .then((p) => u.log("已儲存至 " + p))
                .catch((e) => u.log(String(e)))
            }
          >
            <Download />
            匯出診斷
          </button>
        </div>
        <div className="logs">
          {u.logs.map((l, i) => (
            <div key={i}>{l}</div>
          ))}
        </div>
      </section>
    </div>
  );
}
