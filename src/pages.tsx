import { useState } from "react";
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
  categories,
  type Champ,
} from "./domain";
import { BuildPanel, Hero, ModeToggle, Picks, PlaystyleSelector } from "./work";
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
              disabled={u.pending || !u.b?.core.length}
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
export function Explorer({
  u,
  filter,
  champs,
}: {
  u: Ready;
  filter: Exclude<Filter, "all">;
  champs: Champ[];
}) {
  const allowed = new Set(champs.map((c) => c.id));
  const builds = u.offmetaIndex.filter(
    (b) =>
      allowed.has(b.champId) && (filter === "tech" || b.category === filter),
  );
  return (
    <div className="tech-list">
      {builds.length === 0 && <p className="muted">沒有符合篩選條件的流派</p>}
      {builds.map((b) => {
        const c = u.db.champ[b.champId];
        return (
          <button
            key={b.champId + "/" + b.style}
            onClick={() => u.inspectBuild(b)}
          >
            <span className="row">
              <Icon data={c} size={40} />
              {c.name}
            </span>
            <span>
              <strong>{b.title}</strong>
              <small className="tech-tag">{categories[b.category]}</small>
            </span>
            <span className="row">
              {b.core.slice(0, 3).map((id) => (
                <Icon key={id} data={u.db.item[id]} square size={24} />
              ))}
            </span>
            <span className="tech-description">{b.scalingNote}</span>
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
          <Explorer u={u} filter={filter} champs={champs} />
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
  ["shop_hud", "進入對戰時開啟商店浮窗"],
  ["tray", "關閉主視窗時縮到系統匣"],
  ["light", "淺色紙墨主題"],
];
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
                ["hud_key", "開關商店", ["Alt+B", "Alt+M"]],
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
            <p>Alt + 1–4 記錄卡片　·　Esc 收起選卡浮窗</p>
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
