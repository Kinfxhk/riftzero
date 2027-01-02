import {
  capacity,
  emptyMatch,
  finishOffer,
  isUpgrade,
  ordinary,
  replaceSlot,
  upgrade,
} from "./mayhem";
import { t as translate, locale, setLocale } from "./i18n";
import { useEffect, useRef, useState, useMemo } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  type DB,
  type EnemyThreats,
  type UpdateStatus,
  type Detail,
  type Frame,
  type Mode,
  type Config,
  type Analysis,
  type Page,
  type Receipt,
  type StyleChoice,
  type OffmetaRow,
  type TeamPlan,
  shopState,
  shopFingerprint,
  teamRequest,
  styleParams,
  projectedBuild,
  selectDemo,
  liveDemo,
  choose,
  loadingDemo,
  buildSteps,
} from "./domain";
import { offerData, shopData, shopDecision, loadingData } from "./visuals";
type Scan = {
  result: { offer?: number[]; error?: string; centers?: number[] } | null;
  auto: boolean;
  generation: number;
};
const idle: Frame = {
  id: 0,
  generation: 0,
  connected: false,
  phase: "idle",
  mode: "mayhem",
};
const empty: Analysis = {
  tie: false,
  reroll: false,
  cards: [],
  build: { path: [], notes: [], crit: 0, capped: false },
};
export type Controller = ReturnType<typeof useRift>;
export type Ready = Controller & { db: DB; config: Config };
// Game windows can move or change DPI without any change in the live data.
// Native code compares the physical rect and metadata before touching the webview.
function useHud(
  label: string,
  payload: object | null,
  config: Config | undefined,
  interactive: boolean,
  log: (message: string) => void,
) {
  useEffect(() => {
    const send = () =>
      void invoke("hud", { label, payload, interactive }).catch((e) =>
        log(String(e)),
      );
    send();
    if (!payload) return;
    const timer = window.setInterval(send, 1000);
    return () => window.clearInterval(timer);
  }, [
    label,
    JSON.stringify(payload),
    config?.overlay_anchor,
    config?.overlay_scale,
    config?.overlay_opacity,
    interactive,
  ]);
}

export function useRift() {
  const [appVersion, setAppVersion] = useState("");
  const [release, setRelease] = useState<UpdateStatus>();
  const [checking, setChecking] = useState(false);
  const [snoozed, setSnoozed] = useState("");
  const [enemyThreats, setThreats] = useState<EnemyThreats>({});
  const [config, setConfig] = useState<Config>(),
    [db, setDB] = useState<DB>(),
    [frame, setFrame] = useState<Frame>(idle),
    [demo, setDemo] = useState<Frame>(),
    [ocr, setOcr] = useState(""),
    [error, setError] = useState("");
  const [page, setPage] = useState<Page>("work"),
    [labId, setLab] = useState(222),
    [inspect, setInspect] = useState(0),
    [mode, setMode] = useState<Mode>("mayhem");
  const [matchRules, setMatchRules] = useState(emptyMatch);
  const [labRules, setLabRules] = useState(emptyMatch);
  const [picked, setPicked] = useState<number[]>([]),
    [offer, setOffer] = useState<number[]>([]),
    [centers, setCenters] = useState<number[]>(),
    [labPicks, setLabPicks] = useState<number[]>([]),
    [labOffer, setLabOffer] = useState<number[]>([]),
    [offerSize, setSize] = useState(3);
  const [offmetaIndex, setOffmetaIndex] = useState<OffmetaRow[]>([]);
  const [choice, setChoice] = useState<{ scope: string; style: StyleChoice }>();
  const [browseChoice, setBrowseChoice] = useState<typeof choice>();
  const [evaluated, setEvaluated] = useState("");
  const [analysis, setAnalysis] = useState<Analysis>(empty),
    [detail, setDetail] = useState<Detail>(),
    [receipt, setReceipt] = useState<Receipt>(),
    [pending, setPending] = useState(false);
  const [shop, setShop] = useState(true),
    [pinned, setPinned] = useState(false),
    [interactive, setInteractive] = useState(false),
    [logs, setLogs] = useState<string[]>([]),
    [toast, setToast] = useState(""),
    [preview, setPreview] = useState(false);
  const updateAlert =
    release?.available &&
    release.latest &&
    release.latest !== config?.dismissed_version &&
    release.latest !== snoozed
      ? release
      : undefined;
  async function checkUpdates() {
    setChecking(true);
    try {
      setRelease(await invoke<UpdateStatus>("check_updates_now"));
    } catch {
      setRelease((old) => ({ available: false, ...old, error: true }));
    } finally {
      setChecking(false);
    }
  }
  function toggleThreat(key: keyof EnemyThreats) {
    setThreats((old) => ({ ...old, [key]: !old[key] }));
  }
  const [retry, setRetry] = useState(0);
  const failedSync = useRef({ key: "", count: 0 });
  const previousHero = useRef(0),
    timer = useRef(0),
    lastAuto = useRef(""),
    misses = useRef(0),
    suppressed = useRef(false),
    lastShop = useRef<{
      inventory: string;
      payload: ReturnType<typeof shopData>;
    } | null>(null);
  const game = demo ?? frame;
  const lab = page === "lab",
    browsing = page === "tiers" && inspect !== 0;
  const current = lab ? labId : browsing ? inspect : game.id;
  const activeMode = lab
    ? "mayhem"
    : browsing || game.phase === "idle"
      ? mode
      : game.mode;
  // Team planning is independent of the hero detail, shop and augment requests.
  // Repeated live frames with changing gold/time share the same roster key.
  const roster = teamRequest(game, game.mode);
  const [planned, setPlanned] = useState<{
    key: string;
    result: TeamPlan;
    db: DB;
  }>();
  const teamPlan =
    planned && planned.key === roster && planned.db === db
      ? planned.result
      : undefined;
  useEffect(() => {
    if (!db || !roster) return;
    let valid = true;
    void invoke<TeamPlan>("team_plan", { p: JSON.parse(roster) })
      .then((result) => {
        if (valid) setPlanned({ key: roster, result, db });
      })
      .catch((e) => {
        if (valid)
          log(
            translate(locale, "teamCalculationFailed") + " " + String(e),
            false,
          );
      });
    return () => {
      valid = false;
    };
  }, [db, roster]);
  const linked =
    lab && game.phase === "live" && game.mode === "mayhem" && labId === game.id;
  const live = game.phase === "live" && (!lab || linked) && !browsing;
  const independent = lab && !linked;
  const rules = independent ? labRules : matchRules;
  const setRules = independent ? setLabRules : setMatchRules;
  const level = live ? (game.level ?? 1) : rules.level;
  const pickLimit = capacity(rules, level);
  const liveLimit = capacity(matchRules, game.level ?? 1);
  const livePicks = activeMode === "mayhem" ? picked : [];
  const picks = (independent ? labPicks : browsing ? [] : livePicks).slice(
    0,
    pickLimit,
  );
  const options = lab ? labOffer : browsing ? [] : offer;
  const setOptions = lab ? setLabOffer : setOffer;
  const setPicks = lab && !linked ? setLabPicks : setPicked;
  const store = useRef({
    game,
    liveLimit,
    page,
    offer,
    picked,
    interactive,
    shop,
    demo,
    config,
  });
  store.current = {
    game,
    liveLimit,
    page,
    offer,
    picked,
    interactive,
    shop,
    demo,
    config,
  };
  function log(message: string, pop = true) {
    setLogs((l) =>
      [
        new Date().toLocaleTimeString(locale, { hour12: false }) +
          "　" +
          message,
        ...l,
      ].slice(0, 80),
    );
    if (pop) {
      setToast(message);
      window.clearTimeout(timer.current);
      timer.current = window.setTimeout(() => setToast(""), 3700);
    }
  }
  function status(r: Receipt) {
    setReceipt((prev) => ({
      ...(prev?.id === r.id && !r.error ? prev : {}),
      ...r,
    }));
    const problems = [r.error, r.tab, r.spells, r.runes].filter(
      (x) => x && x !== "ok" && x !== "local",
    );
    log(
      problems.length
        ? problems.join(" · ")
        : r.swap
          ? translate(locale, "swapRequested")
          : r.method
            ? r.method === "DEMO"
              ? translate(locale, "shopSyncSimulated")
              : translate(locale, "itemSetVerified") + " " + r.method
            : translate(locale, "settingsApplied"),
    );
  }
  function dismiss() {
    setOffer([]);
    setCenters(undefined);
    setInteractive(false);
    suppressed.current = true;
    misses.current = 0;
  }
  function confirm(i: number) {
    const { offer, picked } = store.current;
    if (!offer[i]) return;
    if (isUpgrade(offer[i]))
      setMatchRules((m) => upgrade(m, offer[i], store.current.game.level ?? 1));
    else {
      if (!ordinary(offer[i]) || picked.length >= store.current.liveLimit)
        return;
      setPicked((v) => choose(v, offer[i], store.current.liveLimit));
      setMatchRules((m) => finishOffer(m, offer, i));
    }
    dismiss();
  }
  function keyEvent(event: string) {
    const value = store.current;
    if (event === "guide") {
      setPage("lab");
      if (value.game.id) setLab(value.game.id);
      return;
    }
    if (event === "shop") {
      const mode = value.demo
        ? "smart"
        : (value.config?.overlay_mode ?? "smart");
      if (mode === "smart" || mode === "dead_only") {
        setShop(true);
        setPinned((open) => !value.shop || !open);
      } else {
        setShop((x) => !x);
      }
      return;
    }
    if (event === "dismiss") {
      dismiss();
      return;
    }
    if (event === "interactive") {
      setInteractive((x) => !x);
      return;
    }
    if (/^[1-4]$/.test(event)) confirm(Number(event) - 1);
  }
  function scanEvent({ result, auto, generation }: Scan) {
    if (store.current.demo || store.current.game.generation !== generation)
      return;
    const ids = result?.offer ?? [];
    if (
      !ids.filter(Boolean).length ||
      (auto && ids.filter(Boolean).length < 2)
    ) {
      if (!auto)
        log(result?.error ?? translate(locale, "noCardsDetectedCheckTheOcr"));
      if (++misses.current >= 2) {
        setOffer([]);
        setInteractive(false);
        suppressed.current = false;
      }
      return;
    }
    misses.current = 0;
    if (auto && suppressed.current) return;
    suppressed.current = false;
    if (!auto) setPage("work");
    const old = store.current.offer;
    if (old.join() !== ids.join()) {
      if (ids.some(isUpgrade))
        setMatchRules((m) => ({ ...m, headliner: "Pentakill" }));
      else if (ids.length === old.length && !old.some(isUpgrade))
        setMatchRules((m) =>
          ids.reduce(
            (model, id, i) =>
              id && old[i] && id !== old[i]
                ? replaceSlot(model, old, i)
                : model,
            m,
          ),
        );
      setOffer(ids);
    }
    setCenters(result?.centers);
  }
  useEffect(() => {
    const subscriptions = [
      listen<UpdateStatus>("update", (e) => setRelease(e.payload)),
      listen<Frame>("match", (e) => setFrame(e.payload)),
      listen<Receipt>("action", (e) => {
        if (!store.current.demo) {
          status(e.payload);
          if (e.payload.error && e.payload.id === store.current.game.id) {
            lastAuto.current = "failed";
            setRetry((x) => x + 1);
          }
        }
      }),
      listen<string>("key", (e) => keyEvent(e.payload)),
      listen<Scan>("scan", (e) => scanEvent(e.payload)),
      listen<string>("notice", (e) => log(e.payload)),
      listen("refresh", () => void load()),
    ];
    async function load() {
      const c = await invoke<DB>("catalog");
      if (c.locale && c.locale !== locale) return;
      setDB(c);
      log(
        c.fallback?.length
          ? translate(locale, "usingLocalSnapshot")
          : translate(locale, "dataReady") + " " + c.patch,
        false,
      );
    }
    async function start() {
      let lastErr: unknown;
      for (let attempt = 0; attempt < 6; attempt++) {
        try {
          const x = await invoke<{
            config: Config;
            appVersion: string;
            frame: Frame;
            ocr: string;
            capture: boolean;
            warnings?: string[];
            offmetaIndex: OffmetaRow[];
          }>("bootstrap");
          setAppVersion(x.appVersion);
          void invoke<UpdateStatus>("update_status")
            .then((cached) => setRelease((prev) => prev ?? cached))
            .catch(() => {});
          setOffmetaIndex(x.offmetaIndex);
          setLocale(x.config.locale);
          setConfig(x.config);
          setFrame(x.frame);
          setShop(x.config.shop_hud);
          setOcr(x.ocr);
          if (x.warnings?.length) {
            log(
              translate(locale, "hotkeysUnavailable") + x.warnings.join(" · "),
            );
          }
          await load();
          return;
        } catch (e) {
          lastErr = e;
          await new Promise((r) => setTimeout(r, 150 * (attempt + 1)));
        }
      }
      setError(String(lastErr));
    }
    void Promise.all(subscriptions)
      .then(() => start())
      .catch((e) => setError(String(e)));
    return () => subscriptions.forEach((p) => void p.then((fn) => fn()));
  }, []);
  useEffect(() => {
    setPinned(false);
    setThreats({});
    failedSync.current = { key: "", count: 0 };
    if (demo) return;
    if (frame.phase === "live" && previousHero.current === frame.id) {
      setPage("work");
      setInspect(0);
      return;
    }
    previousHero.current = frame.id;
    setMatchRules(emptyMatch());
    setPicked([]);
    setOffer([]);
    setCenters(undefined);
    setInteractive(false);
    setInspect(0);
    setLabRules(emptyMatch());
    setLabPicks([]);
    setLabOffer([]);
    setReceipt(undefined);
    lastAuto.current = "";
    suppressed.current = false;
    lastShop.current = null;
    if (frame.id) {
      setLab(frame.id);
      setPage("work");
      setShop(store.current.config?.shop_hud ?? true);
      log(
        frame.phase === "live"
          ? translate(locale, "matchStarted")
          : translate(locale, "draftUpdated"),
        false,
      );
    }
  }, [frame.generation, !!demo]);
  useEffect(() => {
    if (!interactive) return;
    const t = setTimeout(() => setInteractive(false), 5000);
    return () => clearTimeout(t);
  }, [interactive]);
  useEffect(() => {
    if (
      game.phase !== "live" ||
      game.loading ||
      demo ||
      game.mode !== "mayhem" ||
      !config?.watch ||
      (picked.length >= liveLimit &&
        !(
          matchRules.headliner === "Pentakill" &&
          matchRules.pentakill.length < 2
        ))
    )
      return;
    const t = setInterval(() => {
      void invoke("scan", { light: true });
    }, 1500);
    return () => clearInterval(t);
  }, [
    game.phase,
    game.loading,
    !!demo,
    game.mode,
    config?.watch,
    picked.length,
    liveLimit,
    matchRules.headliner,
    matchRules.pentakill.length,
  ]);
  const {
    scope,
    style: selectedStyle,
    team,
  } = styleParams(game, current, activeMode, browsing ? browseChoice : choice);
  useEffect(() => {
    if (!browsing) setBrowseChoice(undefined);
    if (!browsing && !lab)
      setChoice((old) => (old?.scope === scope ? old : undefined));
  }, [scope, browsing, lab]);
  function inspectBuild({ champId, style }: OffmetaRow) {
    setBrowseChoice({ scope: styleParams(game, champId, mode).scope, style });
    setInspect(champId);
  }
  function selectStyle(style: StyleChoice) {
    (browsing ? setBrowseChoice : setChoice)({ scope, style });
  }
  function applyToMatch() {
    if (
      !browsing ||
      game.phase === "idle" ||
      current !== game.id ||
      activeMode !== game.mode ||
      evaluated !== signature ||
      analysis.syncAllowed === false
    )
      return;
    setChoice({ scope, style: selectedStyle });
    setInspect(0);
    setPage("work");
    if (!config?.auto_sync) void act("shop");
  }
  function recordPick(id: number) {
    if (isUpgrade(id)) {
      setRules((m) => upgrade(m, id, level));
      return;
    }
    if (!ordinary(id) || picks.length >= pickLimit || picks.includes(id))
      return;
    setPicks((x) => choose(x.slice(0, pickLimit), id, pickLimit));
    setRules((m) =>
      options.includes(id)
        ? finishOffer(m, options, options.indexOf(id))
        : finishOffer(m, [id], 0),
    );
    setOptions([]);
    if (linked) dismiss();
  }
  function rerollSlot(i: number) {
    if (!options[i] || rules.rerolled_slots.includes(i)) return;
    setRules((m) => replaceSlot(m, options, i));
    setOptions((a) => a.map((v, j) => (i === j ? 0 : v)));
  }
  const params = {
    ...(activeMode === "mayhem" && !browsing ? rules : {}),
    match_timer: live && !demo,
    locale: config?.locale,
    offmeta_policy: config?.offmeta_policy ?? "balanced",
    custom_style: config?.custom_styles?.[activeMode + ":" + current],
    style: selectedStyle,
    team,
    id: current,
    mode: activeMode,
    picked: picks,
    offer: options,
    generation: game.generation,
    enemies: live ? game.enemies : undefined,
    enemyThreats: live && activeMode === "mayhem" ? enemyThreats : undefined,
    owned: live ? game.owned : [],
    live: live && !demo && !lab && !game.loading,
    gold: live && (game.owned?.length ?? 0) >= 6 ? game.gold : undefined,
    level: activeMode === "mayhem" ? level : game.level,
    haste: live ? game.haste : undefined,
    ap: live ? game.ap : 0,
    crit: live ? game.crit : 0,
    speed: live ? game.speed : 0,
  };
  const signature = JSON.stringify([params, browsing]);
  useEffect(() => {
    setDetail(undefined);
    setAnalysis(empty);
    setEvaluated("");
    if (!current || (demo?.loading && !lab && !browsing)) return;
    let valid = true;
    void invoke<Detail>("detail", { id: current })
      .then((d) => {
        if (valid) setDetail(d);
      })
      .catch((e) => log(String(e)));
    return () => {
      valid = false;
    };
  }, [current, db, !!demo, demo?.loading && !lab && !browsing]);
  useEffect(() => {
    let valid = true;
    if (!current || detail?.id !== current) return;
    void invoke<Analysis>("evaluate", { p: params })
      .then((a) => {
        if (valid) {
          setAnalysis(a);
          setEvaluated(signature);
        }
      })
      .catch((e) => log(String(e)));
    return () => {
      valid = false;
    };
  }, [signature, detail]);
  const base = detail?.id === current ? detail?.[activeMode] : undefined;
  const b = base ? projectedBuild(base, analysis) : undefined;
  const steps =
    db && b
      ? buildSteps(
          db,
          b,
          analysis,
          live ? game.owned : [],
          live ? game.gold : 0,
        )
      : [];
  const data = useMemo(
    () =>
      db &&
      analysis.cards.length &&
      analysis.cards.length === options.length &&
      analysis.cards.every((c, i) => !c || c.id === options[i])
        ? offerData(db, analysis, centers)
        : null,
    [db, analysis, centers, options.join()],
  );
  const state = shopState(
    demo ? "smart" : (config?.overlay_mode ?? "smart"),
    game,
    pinned,
  );
  const decisionCallout = shopDecision(teamPlan);
  const shopPayload: ReturnType<typeof shopData> | null =
    live &&
    !game.loading &&
    evaluated === signature &&
    db &&
    (steps.length || (game.owned?.length ?? 0) >= 6)
      ? {
          ...shopData(
            db,
            game,
            steps,
            analysis,
            state === "pill",
            config?.hud_key,
            decisionCallout,
          ),
          updateVersion: updateAlert?.latest,
          hasOffer: offer.some(Boolean),
        }
      : null;
  const inventory = JSON.stringify(game.owned ?? []);
  if (shopPayload) {
    lastShop.current = { inventory, payload: shopPayload };
  } else if (game.phase !== "live" || (live && evaluated === signature)) {
    lastShop.current = null;
  }
  const visible = game.phase === "live" && !game.loading && (!demo || preview);
  const hudCards =
    visible &&
    live &&
    offer.length &&
    data &&
    data.cards.length === offer.length &&
    data.cards.every((x, i) => !x || x.stat.id === offer[i])
      ? { ...data, interactive }
      : null;
  // An outstanding evaluation must not leave an old purchase in the HUD.
  const cached =
    lastShop.current?.inventory === inventory ? lastShop.current.payload : null;
  const hudShop =
    visible && shop && state !== "hidden" && cached
      ? {
          ...cached,
          minimap: game.timers && {
            flipLeft: game.timers.flipLeft,
            minimapScale: game.timers.minimapScale,
          },
          // A cached build must never keep an expired decision alive.
          decisionCallout,
          updateVersion: updateAlert?.latest,
          hasOffer: offer.some(Boolean),
          collapsed: state === "pill",
          dead: !!game.dead,
          opening: (game.time ?? 0) < 45,
          gold: game.gold ?? cached.gold,
          keyHint: config?.hud_key,
        }
      : null;
  const hudLoading =
    game.phase === "live" &&
    game.loading &&
    config?.loading_hud &&
    teamPlan?.matchup &&
    (!demo || preview)
      ? loadingData(game.mode, teamPlan, config.locale ?? locale)
      : null;
  useHud("overlay-loading", hudLoading, config, false, log);
  useHud("overlay-augment", hudCards, config, interactive, log);
  useHud("overlay-shop", hudShop, config, false, log);
  const timers = game.timers;
  const hudMap =
    visible &&
    config?.minimap_timers &&
    timers &&
    [...timers.inhibs, ...timers.relics].some((t) => t.remaining > 0)
      ? { ...timers, locale: config?.locale ?? locale }
      : null;
  useHud("overlay-minimap", hudMap, config, false, log);
  // The backend owns initial champ-select sync. Resync the build only after the
  // matching evaluation has arrived, never from a different hero or an offline lab.
  const syncKey = JSON.stringify([
    scope,
    selectedStyle,
    analysis.activeStyle?.id,
    analysis.activeStyle?.label,
    db?.locale,
    activeMode === "mayhem" ? (detail?.patch ?? db?.patch) : db?.dd,
    shopFingerprint(b),
    analysis.build.endgame?.replacementId,
    analysis.build.endgame?.consumableId,
  ]);
  const inMatch =
    game.id === current &&
    game.phase !== "idle" &&
    game.mode === activeMode &&
    !browsing &&
    (!lab || linked || game.phase === "select");
  const readyToSync = !!(
    inMatch &&
    !game.loading &&
    !demo &&
    config?.auto_sync &&
    frame.connected &&
    analysis.syncAllowed !== false &&
    evaluated === signature &&
    analysis.build.path.length &&
    !pending
  );
  useEffect(() => {
    if (!readyToSync || lastAuto.current === syncKey) return;
    if (
      !lastAuto.current &&
      selectedStyle === "auto" &&
      !picks.length &&
      !game.owned?.length
    ) {
      lastAuto.current = syncKey;
      return;
    }
    const attempts =
      failedSync.current.key === syncKey ? failedSync.current.count : 0;
    const t = setTimeout(
      () => {
        void act(game.phase === "select" ? "shop" : "pivot").then((ok) => {
          if (store.current.game.generation !== game.generation) return;
          if (ok) {
            lastAuto.current = syncKey;
            failedSync.current = { key: "", count: 0 };
          } else {
            failedSync.current = { key: syncKey, count: attempts + 1 };
            setRetry((x) => x + 1);
          }
        });
      },
      attempts ? Math.min(30000, 1000 * 2 ** Math.min(5, attempts - 1)) : 250,
    );
    return () => clearTimeout(t);
  }, [readyToSync, syncKey, retry]);
  async function enter(
    type: "select" | "live" | "loading" | "exit",
    count = 3,
    m: Mode = "mayhem",
  ) {
    await invoke("demo", { on: type !== "exit" });
    previousHero.current = 0;
    setPage("work");
    setInspect(0);
    setToast("");
    setPreview(type === "loading");
    setInteractive(false);
    setShop(true);
    setPinned(false);
    setCenters(undefined);
    setLabRules(emptyMatch());
    setLabPicks([]);
    setLabOffer([]);
    setMatchRules(emptyMatch());
    setDemo(
      type === "exit"
        ? undefined
        : type === "select"
          ? { ...selectDemo, mode: m }
          : type === "loading"
            ? { ...loadingDemo, mode: m }
            : liveDemo,
    );
    setPicked(type === "live" ? [1071] : []);
    setOffer(type === "live" ? [1047, 1081, 1225, 1002].slice(0, count) : []);
    setReceipt(type === "select" ? mockReceipt(222) : undefined);
    log(
      type === "exit"
        ? translate(locale, "backToLiveMode")
        : translate(locale, "demoNoChangesToYourGameLabel"),
      false,
    );
  }
  function toggleDemoLife() {
    if (demo?.phase !== "live") return;
    setShop(true);
    setPinned(false);
    setDemo({ ...demo, dead: !demo.dead });
  }
  function mockReceipt(id: number): Receipt {
    return {
      id,
      method: "DEMO",
      tab: config?.auto_switch_shop_tab ? "ok" : undefined,
      patch: db?.patch,
      time: new Date().toTimeString().slice(0, 8),
    };
  }
  async function act(cmd: string, id = current) {
    if (pending) return;
    setPending(true);
    try {
      if (demo) {
        if (cmd === "swap") {
          if (demo.phase !== "select" || !demo.bench?.includes(id))
            return false;
          setDemo({
            ...demo,
            id,
            bench: demo.bench?.map((x) => (x === id ? demo.id : x)),
          });
          setPicked([]);
        }
        status(
          ["swap", "shop"].includes(cmd)
            ? mockReceipt(id)
            : { id, [cmd]: "ok" },
        );
      } else {
        const r = await invoke<Receipt>("action", {
          cmd,
          p: { ...params, id },
        });
        status(r);
        return !r.error;
      }
      return true;
    } catch (e) {
      log(String(e));
      return false;
    } finally {
      setPending(false);
    }
  }
  async function update(changes: Partial<Config>) {
    if (!config) return;
    const next = { ...config, ...changes };
    try {
      await invoke("save", { config: next });
      if (changes.locale && changes.locale !== config.locale) {
        const [catalog, info] = await Promise.all([
          invoke<DB>("catalog"),
          invoke<{ config: Config; ocr: string; offmetaIndex: OffmetaRow[] }>(
            "bootstrap",
          ),
        ]);
        if (info.config.locale !== changes.locale) return;
        setLocale(changes.locale);
        lastShop.current = null;
        setAnalysis(empty);
        setEvaluated("");
        setPlanned(undefined);
        setLogs([]);
        setToast("");
        setReceipt(undefined);
        setOcr(info.ocr);
        setDB(catalog);
        setOffmetaIndex(info.offmetaIndex);
      }
      setConfig(next);
      if (changes.overlay_mode !== undefined || changes.shop_hud !== undefined)
        setPinned(false);
      if (changes.shop_hud !== undefined) setShop(changes.shop_hud);
      log(translate(locale, "settingsSaved"), false);
    } catch (e) {
      log(String(e));
    }
  }
  function labFor(id: number) {
    if (id !== labId) {
      setLabPicks([]);
      setLabOffer([]);
    }
    setLab(id);
    setPage("lab");
  }
  return {
    db,
    config,
    appVersion,
    release,
    updateAlert,
    checking,
    checkUpdates,
    snoozeUpdate: () => setSnoozed(release?.latest ?? ""),
    openUpdate: () =>
      release?.url &&
      void invoke("open_release_url", { url: release.url }).catch((e) =>
        log(String(e)),
      ),
    enemyThreats,
    toggleThreat,
    ocr,
    frame,
    game,
    demo,
    enter,
    toggleDemoLife,
    preview,
    setPreview,
    page,
    setPage,
    mode,
    setMode,
    activeMode,
    teamPlan,
    inspect,
    inspectBuild,
    applyToMatch,
    evaluated: evaluated === signature,
    offmetaIndex,
    setInspect,
    current,
    labFor,
    live,
    analysis,
    selectedStyle,
    selectStyle,
    detail,
    b,
    steps,
    data,
    shopPayload,
    rules,
    setRules,
    level,
    pickLimit,
    recordPick,
    rerollSlot,
    picks,
    options,
    setOptions,
    setPicks,
    confirm,
    dismiss,
    offerSize,
    setSize,
    update,
    receipt,
    act,
    pending,
    toast,
    logs,
    log,
    error,
    shop,
    setShop,
    interactive,
  };
}
