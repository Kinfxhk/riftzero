import { ordinary, removeSlot } from "./mayhem";
import { Headliner } from "./Headliner";
import {
  t as translate,
  locale,
  type Locale,
  ocrCommand,
  LOCALES,
} from "./i18n";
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
import { Balance, Cards, Icon, BuildPath, Tier } from "./visuals";
import {
  choose,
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
        {translate(locale, "popularTrios")}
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
          <small>
            {num(t.games)}
            {" " + translate(locale, "games")}
          </small>
        </div>
      ))}
      {!u.detail?.trios.length && <p>{translate(locale, "noTrioData")}</p>}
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
    .filter(
      (a) =>
        ordinary(a.id) &&
        a.mech?.enabled !== false &&
        a.name.trim() &&
        !/_generic$/i.test(a.key),
    )
    .filter((a) =>
      [a.name, a.key, a.tw, a.cn, a.en, a.ko, a.ja]
        .join(" ")
        .toLowerCase()
        .includes(q.toLowerCase()),
    )
    .sort(
      (a, b) =>
        (detail?.stats[a.id]?.rank ?? 999) - (detail?.stats[b.id]?.rank ?? 999),
    );
  function add(id: number) {
    if (record) u.recordPick(id);
    else if (!picks.includes(id))
      u.setOptions((x) =>
        x.includes(0)
          ? x.map((v, j) => (j === x.indexOf(0) ? id : v))
          : x.length < offerSize
            ? choose(x, id)
            : x,
      );
  }
  return (
    <div className="stack">
      <div className="row spread">
        <h1 className="page-title">
          <FlaskConical />
          {translate(locale, "augmentLab")}
        </h1>
        <div className="row">
          <SearchField
            value={search}
            set={setSearch}
            placeholder={translate(locale, "searchChampionAlias")}
          />
          <select
            aria-label={translate(locale, "champion")}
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
              {translate(locale, "apply") + " "}
              {champions[0]?.name}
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
                  {translate(locale, "offerChoices", [i])}
                </button>
              ))}
            </div>
            <button
              onClick={() => {
                u.setOptions([]);
                u.setRules((m) => ({
                  ...m,
                  seen_offer_ids: [],
                  rerolled_slots: [],
                  stickers: [],
                  offer_gold: [],
                }));
              }}
            >
              {translate(locale, "clear")}
            </button>
          </div>
        </div>
        <Headliner u={u} />
        <PlaystyleSelector u={u} />
        {u.data && options.length ? (
          <Cards
            data={u.data}
            confirm={(i) => u.recordPick(options[i])}
            remove={(i) => {
              u.setOptions((x) => x.filter((_, j) => j !== i));
              u.setRules((m) => removeSlot(m, i));
            }}
          />
        ) : (
          <div className="callout">
            {translate(locale, "addCardsFromLeftToRight") + " "}
            {offerSize} {translate(locale, "cardsPicksUpdateTheBuild")}
          </div>
        )}
        <div className="row spread">
          <div className="switch">
            <button
              className={!record ? "selected" : ""}
              onClick={() => setRecord(false)}
            >
              {translate(locale, "compare") + " "}
              {options.filter(Boolean).length}/{offerSize}
            </button>
            <button
              className={record ? "selected" : ""}
              onClick={() => setRecord(true)}
            >
              {translate(locale, "logPickLabel")}
            </button>
          </div>
          <SearchField
            value={q}
            set={setQ}
            placeholder={translate(locale, "searchAugments")}
          />
        </div>
        <div className="catalog">
          {augs.map((a) => (
            <button
              key={a.id}
              title={text(a)}
              disabled={
                picks.includes(a.id) ||
                (record
                  ? picks.length >= (u.pickLimit ?? 4)
                  : options.includes(a.id) ||
                    u.rules?.seen_offer_ids.includes(a.id) ||
                    (options.length === offerSize && !options.includes(0)))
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
            <h2>{translate(locale, "adaptiveBuild")}</h2>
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
              {translate(locale, "syncBuildToShop")}
            </button>
          </div>
          <BuildPath steps={u.steps} db={u.db} end={u.analysis.build.endgame} />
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
const filters = () => ({
  get all() {
    return translate(locale, "allChampions");
  },
  get tech() {
    return translate(locale, "offMetaBuilds");
  },
  ...categories,
});
type Filter = keyof ReturnType<typeof filters>;
type Summary = Record<number, Partial<Record<StyleId, StyleHealth>>>;
const byHealth = {
  get all() {
    return translate(locale, "all");
  },
  get recommended() {
    return translate(locale, "recommendedLabel");
  },
  get weak() {
    return translate(locale, "weak");
  },
  get unobserved() {
    return translate(locale, "experimental");
  },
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
      <div
        className="playstyle-options"
        role="group"
        aria-label={translate(locale, "patchForm")}
      >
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
      {builds.length === 0 && (
        <p className="muted">
          {translate(locale, "noBuildsMatchTheseFilters")}
        </p>
      )}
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
              <span className="row">
                {c.name}
                {" " + translate(locale, "pending")}
              </span>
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
                      ·{" "}
                      {health[b.champId]
                        ? translate(locale, "noData")
                        : translate(locale, "pendingLabel")}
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
            {translate(locale, "backToTiers")}
          </button>
          <ModeToggle value={mode} change={u.setMode} />
        </div>
        <Hero u={u} c={c} manual />
        <div className={mode === "mayhem" ? "split bottom" : "stack"}>
          <BuildPanel full u={u} />
          {mode === "mayhem" && (
            <div className="stack">
              <section>
                <h2>{translate(locale, "augmentTiersByChampion")}</h2>
                {Object.entries(u.detail?.stats ?? {})
                  .filter(([id]) => ordinary(+id) && db.aug[+id])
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
                        #{st.rank} / {st.total} · {num(st.games)}
                        {" " + translate(locale, "games")}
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
        ordinary(a.id) &&
        a.mech?.enabled !== false &&
        a.name.trim() &&
        !/_generic$/i.test(a.key),
    )
    .filter(
      (a) =>
        [a.name, a.key, a.tw, a.cn, a.en, a.ko, a.ja]
          .join(" ")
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
          {translate(locale, "championAugmentTiers")}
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
              {translate(locale, "champions")}
            </button>
            {mode === "mayhem" && (
              <button
                className={aug ? "selected" : ""}
                onClick={() => {
                  setAug(true);
                  setQ("");
                }}
              >
                {translate(locale, "augmentsLabelShort")}
              </button>
            )}
          </div>
          <div className="row">
            <SearchField
              value={q}
              set={setQ}
              placeholder={
                aug
                  ? translate(locale, "searchAugments")
                  : translate(locale, "searchChampionAlias")
              }
            />
            {!aug && (
              <select
                aria-label={translate(locale, "role")}
                value={role}
                onChange={(e) => setRole(e.target.value)}
              >
                <option value="">{translate(locale, "allRoles")}</option>
                {Object.entries(roleNames).map(([r, l]) => (
                  <option key={r} value={r}>
                    {l}
                  </option>
                ))}
              </select>
            )}
            <select
              aria-label={translate(locale, "tierLabel")}
              value={grade}
              onChange={(e) => setGrade(e.target.value)}
            >
              <option value="">{translate(locale, "allTiers")}</option>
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
            aria-label={translate(locale, "buildType")}
          >
            {(Object.keys(filters()) as Filter[]).map((id) => (
              <button
                key={id}
                aria-pressed={filter === id}
                onClick={() => setFilter(id)}
              >
                {filters()[id]}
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
                  <small>
                    {a.availability === "unobserved" || a.pickRate == null
                      ? translate(locale, "unknownSample")
                      : translate(locale, "pickLabelShort") +
                        " " +
                        pct(a.pickRate)}
                  </small>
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
              <span>{translate(locale, "rank")}</span>
              <span>{translate(locale, "champions")}</span>
              <span>{translate(locale, "tierLabel")}</span>
              <span>{translate(locale, "winRate")}</span>
              <span>{translate(locale, "pickRate")}</span>
              <span>{translate(locale, "aramBalance")}</span>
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
                <Balance c={c} mode={mode} />
              </button>
            ))}
          </div>
        )}
        {!(aug ? augs : champs).length && (
          <p>{translate(locale, "noMatchingResults")}</p>
        )}
      </section>
    </div>
  );
}
const switches = (): [keyof Config, string][] => [
  ["auto_sync", translate(locale, "autoSyncItemSets")],
  ["auto_switch_shop_tab", translate(locale, "switchToItemSetsTab")],
  ["auto_runes", translate(locale, "applyRiftzeroRunePage")],
  ["auto_spells", translate(locale, "applySummonerSpells")],
  ["auto_accept", translate(locale, "autoAcceptAramMayhem")],
  ["watch", translate(locale, "detectAugments")],
  ["minimap_timers", translate(locale, "minimapTimersForInhibitorsAndRelics")],
  ["loading_hud", translate(locale, "loadingHud")],
  ["shop_hud", translate(locale, "openShopHudOnMatchStart")],
  ["auto_start", translate(locale, "launchAtStartup")],
  ["start_minimized", translate(locale, "startMinimizedToTray")],
  ["tray", translate(locale, "closeToSystemTray")],
  ["light", translate(locale, "lightTheme")],
];
const hudOptions = () =>
  [
    [
      "map_profile",
      translate(locale, "mapProfile"),
      [
        ["abyss", "Howling Abyss"],
        ["bridge", "Butcher's Bridge"],
        ["koeshin", "Koeshin’s Crossing"],
      ],
    ],
    [
      "minimap_flip",
      translate(locale, "minimapPosition"),
      [
        ["auto", translate(locale, "autoLabel")],
        ["right", translate(locale, "bottomRight")],
        ["left", translate(locale, "bottomLeft")],
      ],
    ],
    [
      "overlay_mode",
      translate(locale, "shopHud"),
      [
        ["smart", translate(locale, "smart")],
        ["dead_only", translate(locale, "whileShopping")],
        ["pill", translate(locale, "compact")],
        ["expanded", translate(locale, "expanded")],
      ],
    ],
    [
      "overlay_anchor",
      translate(locale, "shopPosition"),
      [
        ["top_left", translate(locale, "topLeft")],
        ["top_right", translate(locale, "topRight")],
        ["mid_left", translate(locale, "middleLeft")],
        ["bottom_left", translate(locale, "bottomLeft")],
        ["bottom_hud", translate(locale, "bottomGap")],
      ],
    ],
    [
      "overlay_scale",
      translate(locale, "hudSize"),
      [
        [0.85, "85%"],
        [1, "100%"],
        [1.15, "115%"],
      ],
    ],
    [
      "overlay_opacity",
      translate(locale, "opacity"),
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
          {translate(locale, "hudSafeZones")}
        </h2>
        {hudOptions().map(([field, label, options]) => (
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
          {translate(locale, "minimapScale")}
          <div className="switch">
            <button
              aria-pressed={!manual}
              className={!manual ? "selected" : ""}
              onClick={() => void u.update({ minimap_scale_override: 0 })}
            >
              {translate(locale, "useGameSettings")}
            </button>
            <button
              aria-pressed={!!manual}
              className={manual ? "selected" : ""}
              onClick={() => void u.update({ minimap_scale_override: adjust })}
            >
              {translate(locale, "manual")}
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
              aria-label={translate(locale, "minimapScale")}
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
            ? translate(locale, "hudSmartHint", [
                mode === "smart"
                  ? translate(locale, "compactLabel")
                  : translate(locale, "hidden"),
                u.config.hud_key,
              ])
            : translate(locale, "hudManualHint", [u.config.hud_key])}
          {bottomHud
            ? " " + translate(locale, "theBottomGapReservesSpaceFor")
            : bottomLeft
              ? " " + translate(locale, "withALeftMinimapTheShop")
              : ""}
        </small>
      </div>
      <svg
        className="safe-map"
        viewBox="0 0 320 180"
        role="img"
        aria-label={translate(locale, "howlingAbyssSafeZones")}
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
            {translate(locale, "objectives")}
          </text>
          <text x="284" y="12">
            {translate(locale, "kdaTime")}
          </text>
          <text x="45" y="123">
            {translate(locale, "chat")}
          </text>
          <text x="142" y="166">
            {translate(locale, "skillsGold")}
          </text>
          <text x="292" y="152">
            {translate(locale, "minimap")}
          </text>
          <text x="289" y="91">
            {translate(locale, "alerts")}
          </text>
          <text x="161" y="91" transform="rotate(-45 161 91)" fill="#99eee2">
            {translate(locale, "howlingAbyss")}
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
          {translate(locale, "picksLabel")}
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
  get crit() {
    return translate(locale, "critAdc");
  },
  get onhit() {
    return translate(locale, "onHit");
  },
  get lethality() {
    return translate(locale, "lethality");
  },
  get ap_burst() {
    return translate(locale, "apBurst");
  },
  get ap_burn() {
    return translate(locale, "apBurn");
  },
  get tank() {
    return translate(locale, "tankLabel");
  },
  get bruiser() {
    return translate(locale, "bruiser");
  },
  get enchanter() {
    return translate(locale, "enchanter");
  },
  get ult_haste() {
    return translate(locale, "ultHaste");
  },
};
export function StyleSettings({ u }: { u: Ready }) {
  const pins = Object.entries(u.config.custom_styles ?? {});
  return (
    <section className="stack">
      <h2>
        <Layers />
        {translate(locale, "offMetaDefaults")}
      </h2>
      <div
        className="policy-choices"
        role="group"
        aria-label={translate(locale, "offMetaSuggestions")}
      >
        {(
          [
            [
              "balanced",
              translate(locale, "balancedDefault"),
              translate(locale, "prioritizeViableBuildsExpandToExplore"),
            ],
            [
              "explore",
              translate(locale, "explore"),
              translate(locale, "showAllBuildsAndLetAugments"),
            ],
            [
              "strict",
              translate(locale, "competitive"),
              translate(locale, "hideWeakOrExperimentalBuildsIn"),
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
            <strong>
              {translate(locale, "pinnedBuilds") + " "}
              {pins.length}
            </strong>
            <button onClick={() => void u.update({ custom_styles: {} })}>
              {translate(locale, "clearAll")}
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
                  {translate(locale, "remove")}
                </button>
              </div>
            );
          })}
        </div>
      ) : (
        <small>{translate(locale, "noPinnedBuilds")}</small>
      )}
    </section>
  );
}
export function LanguageSelect({
  u,
  compact = false,
}: {
  u: Ready;
  compact?: boolean;
}) {
  return (
    <select
      className={compact ? "locale-select compact" : "locale-select"}
      aria-label={translate(locale, "language")}
      value={u.config.locale ?? "zh-TW"}
      onChange={(e) =>
        void u.update({ locale: e.currentTarget.value as Locale })
      }
    >
      {LOCALES.map(({ tag, label, short }) => (
        <option key={tag} lang={tag} value={tag}>
          {compact ? short : label}
        </option>
      ))}
    </select>
  );
}
export function Settings({ u }: { u: Ready }) {
  const c = u.config;
  const languageCommand = ocrCommand(c.locale);
  const [folder, setFolder] = useState(c.folder);
  async function copy() {
    try {
      await navigator.clipboard.writeText(languageCommand);
      u.log(translate(locale, "powershellCommandCopied"));
    } catch {
      const el = document.createElement("textarea");
      el.value = languageCommand;
      document.body.appendChild(el);
      el.select();
      u.log(
        document.execCommand("copy")
          ? translate(locale, "powershellCommandCopied")
          : translate(locale, "copyTheCommandBelowManually"),
      );
      el.remove();
    }
  }
  return (
    <div className="stack">
      <h1 className="page-title">
        <Settings2 />
        {translate(locale, "settingsDiagnostics")}
      </h1>
      <section className="row spread language-settings">
        <h2>{translate(locale, "language")}</h2>
        <LanguageSelect u={u} />
      </section>
      <UpdateSettings u={u} />
      <StyleSettings u={u} />
      <HudSettings u={u} />
      <div className="split settings">
        <section>
          <h2>
            <Settings2 />
            {translate(locale, "preferences")}
          </h2>
          <div className="row spread setting">
            {translate(locale, "flashKey")}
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
          {switches().map(([k, label]) => (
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
                {u.frame.connected
                  ? translate(locale, "connected")
                  : translate(locale, "offline")}
              </span>
            </div>
            <div className="row">
              <input
                className="grow"
                placeholder={translate(
                  locale,
                  "autoDetectOrPasteInstallFolder",
                )}
                value={folder}
                onChange={(e) => setFolder(e.target.value)}
              />
              <button onClick={() => void u.update({ folder })}>
                {translate(locale, "save")}
              </button>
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
              {translate(locale, "copyAdminPowershellCommand")}
            </button>
          </section>
          <section>
            <h2>{translate(locale, "hotkeys")}</h2>
            {(
              [
                [
                  "scan_key",
                  translate(locale, "scanNow"),
                  ["F7", "F8", "F9", "F10"],
                ],
                [
                  "hud_key",
                  translate(locale, "toggleShopHud"),
                  ["Alt+B", "Alt+M"],
                ],
                [
                  "guide_key",
                  translate(locale, "augmentGuide"),
                  ["Alt+H", "Alt+G"],
                ],
                [
                  "interact_key",
                  translate(locale, "interactS"),
                  ["Alt+I", "Alt+J"],
                ],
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
            <p>{translate(locale, "altLogPickAltEscHide")}</p>
          </section>
        </div>
      </div>
      <section className="stack">
        <div className="row spread">
          <h2>
            <Signal />
            {translate(locale, "eventLog")}
          </h2>
          <button
            onClick={() =>
              void invoke<string>("export_log", {
                logs: [u.ocr, u.db.patch, ...u.logs],
              })
                .then((p) => u.log(translate(locale, "savedTo") + " " + p))
                .catch((e) => u.log(String(e)))
            }
          >
            <Download />
            {translate(locale, "exportDiagnostics")}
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
