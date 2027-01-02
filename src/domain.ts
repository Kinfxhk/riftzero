import { t as translate, locale, type Locale, numberLabel } from "./i18n";
import { special, quests } from "../src-tauri/src/advisor/item-groups.json";
export type Mode = "aram" | "mayhem";
export type Page = "work" | "lab" | "tiers" | "settings";
export type IconData = {
  name: string;
  icon?: string;
  fallback?: string;
  rarity?: number;
};
export type Stats = {
  winRate?: number;
  tier?: number;
  pickRate?: number;
  games?: number;
  rank?: number;
  total?: number;
};
export type Champ = IconData & {
  id: number;
  alias: string;
  usesMana?: boolean;
  roles: string[];
  title: string;
  tags: string;
  damage: string;
  adaptiveType?: string;
  damageProfile?: string;
  mayhemBalance?: Record<string, number>;
  mayhemNotes?: string[];
  balance?: Record<string, number>;
  mayhem?: Stats;
  aram?: Stats;
};
export type Aug = IconData & {
  id: number;
  key: string;
  text?: string;
  tier?: number;
  pickRate?: number;
  rarity: number;
  en?: string;
  cn?: string;
  tw?: string;
  ko?: string;
  ja?: string;
  availability?: "observed" | "unobserved" | "upgrade";
  mech?: {
    dv: Record<string, number>;
    curves?: Record<string, number[]>;
    resolved?: Record<string, { values: number[]; percent: boolean }>;
    parameters?: { cooldownTime?: number[]; castRange?: number[] };
    levelData?: unknown;
    enabled?: boolean;
  };
};
export type Item = IconData & {
  id: number;
  price: number;
  from: number[];
  tags: string[];
};
export type DB = {
  locale?: Locale;
  champ: Record<number, Champ>;
  aug: Record<number, Aug>;
  item: Record<number, Item>;
  rune: Record<number, IconData>;
  spell: Record<number, IconData>;
  dd: string;
  patch: string;
  fallback?: string[];
};
export type Build = {
  starter: number[];
  boots: number[];
  core: number[];
  coreWr?: number;
  bootWr?: number;
  single: boolean;
  games?: number;
  late: number[];
  counter: number[];
  skills: string[];
  spells: number[];
  runes: {
    primaryStyleId?: number;
    subStyleId?: number;
    selectedPerkIds: number[];
  };
  source: string;
  spellMode: number;
};
export type Detail = {
  id: number;
  stats: Record<number, Stats>;
  trios: { ids: number[]; games: number }[];
  mayhem: Build;
  aram: Build;
  patch?: string;
  offline?: boolean;
};
export type StyleId =
  | "crit"
  | "onhit"
  | "lethality"
  | "ap_burst"
  | "ap_burn"
  | "tank"
  | "bruiser"
  | "enchanter"
  | "ult_haste";
export const categories = {
  get ad_to_ap() {
    return translate(locale, "adAp");
  },
  get ult_cdr() {
    return translate(locale, "ultHaste");
  },
  get tank_to_ap() {
    return translate(locale, "tankAp");
  },
  get heartsteel_tank() {
    return translate(locale, "heartsteel");
  },
  get ap_to_ad() {
    return translate(locale, "apAd");
  },
  get support_offmeta() {
    return translate(locale, "supportDpsShield");
  },
  get lethality_offmeta() {
    return translate(locale, "lethality");
  },
} as const;
export type OffmetaRow = {
  champId: number;
  style: StyleId;
  title: string;
  category: keyof typeof categories;
  core: number[];
  scalingNote: string;
};
export type StyleChoice = StyleId | "auto";
export type StyleHealth = {
  status: "strong" | "viable" | "weak" | "unobserved" | "invalid";
  label: string;
  summary: string;
  freshness: "live" | "snapshot" | "stale";
  patch: string;
  queue: 450 | 2400;
  autoEligible: boolean;
  syncAllowed: boolean;
  deltaBest: number | null;
  deltaBaseline: number | null;
  estimatedWr: number | null;
  effectiveGames: number;
};
export type Playstyle = {
  health?: StyleHealth;
  recommendationScore?: number | null;
  conversion?: boolean;
  id: StyleId;
  label: string;
  category?: OffmetaRow["category"];
  offmeta?: boolean;
  curated?: boolean;
  starter?: number[];
  skills?: string[];
  runes?: Build["runes"];
  scalingNote?: string;
  keyAugments?: number[];
  core: number[];
  late: number[];
  boots: number[];
  share: number;
  winRate: number | null;
};
export type Route = {
  styleId: StyleId;
  styleLabel: string;
  switched: boolean;
  core: number[];
  summary: string;
  nextTargets: number[];
};
export type Card = {
  upgrade?: boolean;
  gold?: number;
  sticker?: string;
  canReroll?: boolean;
  route?: Route;
  id: number;
  score: number;
  tier: string;
  notes: string[];
  conflict?: string;
  trio?: number[];
  games?: number;
  rank?: number;
  total?: number;
};
export type EnemyThreats = Partial<
  Record<"giant" | "heal" | "shield" | "resist", boolean>
>;
export type UpdateStatus = {
  available: boolean;
  latest?: string;
  headline?: string;
  checkedAt?: number;
  error?: boolean;
  url?: string;
};
export type Decision = {
  kind: "breakpoint" | "bias" | "queue" | "antiheal";
  title: string;
  rule: string;
};
export type Endgame = {
  action: "swap" | "keep" | "save";
  bootId: number | null;
  replacementId: number | null;
  requiredGold: number;
  passiveMsDelta: number;
  combatMsDelta: number | null;
  impactSummary: string;
  reasons: string[];
  consumableId: number;
  anvilId: number | null;
};
export type Analysis = {
  headliner?: string;
  capacity?: number;
  pentakill?: number[];
  hackedReroll?: boolean;
  fury?: { minCrit: number; maxCrit: number; adaptiveAtFull: number };
  pickedCount?: number;
  enemyAnalysis?: {
    apPct: number | null;
    tankCount: number;
    largeCount?: number;
    smallCount?: number;
    hpStackers: number;
    armorStackers: number;
    mrStackers: number;
    healCount: number;
    shieldCount: number;
    recommendations: {
      kind: string;
      label: string;
      items: number[];
      reason: string;
    }[];
  };
  syncAllowed?: boolean;
  playstyles?: Playstyle[];
  activeStyle?: Pick<Playstyle, "id" | "label"> &
    Partial<Playstyle> & {
      mode: "auto" | "manual";
      reason: string;
    };
  rarity?: number | null;
  threshold?: number;
  best?: number;
  tie: boolean;
  reroll: boolean;
  cards: (Card | null)[];
  build: Partial<
    Pick<Build, "starter" | "core" | "late" | "skills" | "runes">
  > & {
    decisions?: Decision[];
    path: number[];
    purchaseSteps?: number[];
    finalSlots?: number[];
    bootTiming?: {
      itemId: number;
      afterLegendary: number;
      reason: string;
    } | null;
    endgame?: Endgame;
    boots?: number[];
    counter?: number[];
    notes: string[];
    crit: number;
    capped: boolean;
  };
};
export type AllyState = {
  id: number;
  owned: number[];
  kills?: number;
  deaths?: number;
  assists?: number;
  level?: number;
};
export type Enemy = AllyState;
type Objective = { key: string; u: number; v: number; remaining: number };
export type MapTimers = {
  minimapScale: number;
  flipLeft: boolean;
  inhibs: (Objective & { state: "alive" | "respawning" })[];
  relics: (Objective & {
    slot:
      | "blue_base"
      | "red_base"
      | "blue_inner"
      | "blue_outer"
      | "red_outer"
      | "red_inner";
    state: "initial" | "ready" | "respawning";
  })[];
};
export function countdown(seconds: number) {
  const t = Math.max(0, Math.ceil(seconds));
  return Math.floor(t / 60) + ":" + String(t % 60).padStart(2, "0");
}
export type Frame = {
  timers?: MapTimers;
  tag?: string;
  phase: "idle" | "live" | "select";
  mode: Mode;
  id: number;
  connected: boolean;
  generation: number;
  loading?: boolean;
  matchScope?: number;
  team?: number[];
  bench?: number[];
  enemies?: Enemy[];
  allies?: AllyState[];
  owned?: number[];
  gold?: number;
  level?: number;
  time?: number;
  speed?: number;
  haste?: number;
  crit?: number;
  ap?: number;
  dead?: boolean;
};
export type ComboStep = {
  at: string;
  ccTypes?: string[];
  transientAirborneS?: number;
  timestampKind?: "cast" | "impact" | "setup" | "cue";
  champId: number;
  skill: string;
  note: string;
};
export type Combo = {
  family: string;
  headline: string;
  steps: ComboStep[];
  timing: string;
  breakerAt?: number;
  totalCcS: number;
  gainS: number;
  coveragePct: number | null;
  reliability: number;
  weight: number;
};
export type ComboWarning = {
  family: string;
  ids: [number, number];
  note: string;
  penalty: number;
};
export type Grade = "S" | "A" | "B" | "C" | "D";
export type CompFactor = {
  kind: "bonus" | "penalty";
  label: string;
  deltaPp: number;
};
export type TeamComp = {
  estimatedWr: number;
  baseWr?: number;
  naiveAvgWr: number;
  compDeltaPp: number;
  grade: Grade;
  damageSplit: { adPct: number; apPct: number };
  capabilities: Record<
    | "frontline"
    | "hardEngage"
    | "sustainedDps"
    | "marksman"
    | "assassin"
    | "waveclear"
    | "sustainPeel"
    | "poke"
    | "tankShred"
    | "antiAdTank"
    | "antiApTank"
    | "pureTankSupport",
    number
  >;
  factors: CompFactor[];
};
export type Matchup = {
  interactionPp?: number;
  allyWinPct: number;
  enemyWinPct: number;
  allyComp: TeamComp;
  enemyComp: TeamComp;
  matchupFactors: CompFactor[];
  gameplan: string;
};
export type BenchRanking = {
  projectedTeamWr: number;
  teamWrDeltaPp: number;
  individualWr: number;
  projectedGrade: Grade;
  id: number;
  totalScore: number;
  deltaVsCurrent: number;
  breakdown: { base: number; comp: number; combo: number; anti: number };
  reasons: string[];
  combos: Combo[];
  warnings: ComboWarning[];
};
export type DecisionOption = {
  key: string;
  champId: number | null;
  label: string;
  grade: string;
  score: number;
  recommended: boolean;
  avoid: boolean;
  ready: boolean | null;
  reason: string;
  comboHeadline: string | null;
  comboTiming: string | null;
};
export type MatchDecision = {
  kind:
    | "kalista_oath"
    | "sylas_spear"
    | "ornn_upgrade"
    | "kayn_form"
    | "yuumi_best_friend"
    | "khazix_evolve";
  title: string;
  subtitle: string;
  lockBadge: string;
  urgent: boolean;
  hudCallout: string | null;
  options: DecisionOption[];
  warning: string | null;
};
export type TeamPlan = {
  decisions?: MatchDecision[];
  teamComp: TeamComp | null;
  matchup: Matchup | null;
  timeline: Combo | null;
  activeCombos: Combo[];
  antiWarnings: ComboWarning[];
  benchRanking: BenchRanking[];
  bestId: number;
  shouldSwap: boolean;
};

export function teamRequest(game: Frame, mode: Mode) {
  if (!game.id || game.phase === "idle") return "";
  // Use the lower bound of the current decision window. Timers advance
  // independently of gold and never trigger a request on every frame.
  const active =
    game.phase === "live" &&
    !game.loading &&
    [429, 517, 516, 141, 350, 121].includes(game.id);
  const time = game.time;
  return JSON.stringify({
    mode,
    phase: game.loading ? "loading" : game.phase,
    ...(active && {
      time:
        time == null
          ? undefined
          : [600, 180, 120, 45, 0].find((t) => time >= t),
      level: game.level,
      owned: game.owned ?? [],
      allies: [...(game.allies ?? [])].sort((a, b) => a.id - b.id),
    }),
    myId: game.id,
    team: [...(game.team ?? [])].sort((a, b) => a - b),
    enemies: (game.enemies ?? []).map((e) => e.id).sort((a, b) => a - b),
    bench: game.phase === "select" ? (game.bench ?? []) : [],
  });
}
export function comboMetric(c: Combo) {
  if (c.coveragePct != null)
    return (
      translate(locale, "coverage") + " " + Math.round(c.coveragePct) + "%"
    );
  if (!c.totalCcS) return "";
  return (
    (c.gainS > 0
      ? translate(locale, "chainCc") + " "
      : translate(locale, "cc") + " ") +
    c.totalCcS.toFixed(2) +
    "s" +
    (c.gainS > 0 ? " (+" + c.gainS.toFixed(2) + "s)" : "")
  );
}
export const signed = (n: number) => (n > 0 ? "+" : "") + n.toFixed(2);

export type Config = {
  locale?: Locale;
  check_updates: boolean;
  dismissed_version: string;
  offmeta_policy: "balanced" | "explore" | "strict";
  custom_styles: Record<string, StyleId>;
  folder: string;
  flash: string;
  auto_sync: boolean;
  auto_switch_shop_tab: boolean;
  auto_runes: boolean;
  auto_spells: boolean;
  auto_accept: boolean;
  watch: boolean;
  shop_hud: boolean;
  loading_hud: boolean;
  minimap_timers: boolean;
  map_profile?: "abyss" | "bridge" | "koeshin";
  minimap_flip: "auto" | "left" | "right";
  minimap_scale_override: number;
  overlay_mode: "smart" | "dead_only" | "pill" | "expanded";
  overlay_anchor:
    "top_left" | "top_right" | "mid_left" | "bottom_left" | "bottom_hud";
  overlay_scale: 0.85 | 1 | 1.15;
  overlay_opacity: 0.75 | 0.88 | 1;
  tray: boolean;
  auto_start: boolean;
  start_minimized: boolean;
  light: boolean;
  scan_key: string;
  hud_key: string;
  guide_key: string;
  interact_key: string;
};
export function shopState(
  mode: Config["overlay_mode"],
  game: Pick<Frame, "dead" | "time">,
  pinned = false,
): "pill" | "expanded" | "hidden" {
  if (mode === "pill" || mode === "expanded") return mode;
  if (pinned || game.dead || (game.time ?? 0) < 45) return "expanded";
  return mode === "dead_only" ? "hidden" : "pill";
}

export type Receipt = {
  id: number;
  error?: string;
  time?: string;
  method?: string;
  patch?: string;
  tab?: string;
  runes?: string;
  spells?: string;
  swap?: boolean;
};
export const modeName = (mode: Mode) =>
  mode === "mayhem"
    ? translate(locale, "aramMayhem")
    : translate(locale, "aram");
export const modes: Mode[] = ["mayhem", "aram"];
export const roleNames: Record<string, string> = {
  get marksman() {
    return translate(locale, "marksman");
  },
  get tank() {
    return translate(locale, "tank");
  },
  get mage() {
    return translate(locale, "mage");
  },
  get assassin() {
    return translate(locale, "assassin");
  },
  get fighter() {
    return translate(locale, "fighter");
  },
  get support() {
    return translate(locale, "support");
  },
};
export const pct = (v?: number) =>
  v == null || !Number.isFinite(v) ? "—" : (100 * v).toFixed(1) + "%";
export const num = (v?: number) => (v == null ? "—" : numberLabel(v));
export const tier = (v?: number) =>
  ["—", "S+", "S", "A", "B", "C"][v ?? 0] ?? "—";
// CommunityDragon retains some calculation identifiers as lowercase FNV-1a keys.
function calculationKey(name: string) {
  let h = 0x811c9dc5;
  for (const c of name) h = Math.imul(h ^ c.charCodeAt(0), 0x01000193);
  return "{" + (h >>> 0).toString(16).padStart(8, "0") + "}";
}
function variable(a: Aug, name: string) {
  const [raw, multiplier = "1"] = name.split("*");
  const key = raw.toLowerCase(),
    scale = Number(multiplier);
  const mech = a.mech;
  const field = Object.keys(mech?.dv ?? {}).find(
    (k) => k.toLowerCase() === key,
  );
  const calc =
    mech?.resolved?.[calculationKey(key)] ??
    Object.entries(mech?.resolved ?? {}).find(
      ([k]) => k.toLowerCase() === key,
    )?.[1];
  const values =
    calc?.values ??
    (field
      ? (mech?.curves?.[field] ?? [mech!.dv[field]])
      : key === "cooldown"
        ? mech?.parameters?.cooldownTime
        : key === "castrange"
          ? mech?.parameters?.castRange
          : undefined);
  if (
    !values?.length ||
    !values.every(Number.isFinite) ||
    !Number.isFinite(scale)
  )
    return translate(locale, "variesInGame");
  const numbers = values.map((v) => Number((v * scale).toFixed(3)));
  return (
    [...new Set([Math.min(...numbers), Math.max(...numbers)])].join("–") +
    (calc?.percent ? "%" : "")
  );
}
export const text = (a: Aug) =>
  (a.text || "")
    .replace(/<br\s*\/?>/gi, " ")
    .replace(/<[^>]+>/g, "")
    .replace(/@([^@]*)@/g, (_, v) => variable(a, v))
    .replaceAll("@", "")
    .replace(/%i:[a-z0-9_]+[%％]/gi, "")
    .replace(/%[%％]/g, "%")
    .replace(/\{\{\s*Item_Keyword_OnHit\s*\}\}/gi, translate(locale, "onHit"))
    .replace(
      /\{\{SpellName\}\}/gi,
      ({ 1103: "Q", 1150: "W", 1151: "E" } as Record<number, string>)[a.id] ??
        a.key.match(/PentakillAug_([QWER])$/)?.[1] ??
        translate(locale, "variesInGame"),
    )
    .replace(/\{\{Kiwi_GoH_PentakillAug_Generic_Tooltip\}\}/gi, "+20 AH · +10%")
    .replace(/\{\{.*?\}\}/g, translate(locale, "variesInGame"))
    .trim();
export const queue = (m: Mode) => (m === "mayhem" ? 2400 : 450);
const keys: Record<string, string> = {
  get dmg_dealt() {
    return translate(locale, "damageDealt");
  },
  get dmg_taken() {
    return translate(locale, "damageTaken");
  },
  get ability_haste() {
    return translate(locale, "abilityHaste");
  },
  get healing() {
    return translate(locale, "healing");
  },
  get shielding() {
    return translate(locale, "shielding");
  },
  get tenacity() {
    return translate(locale, "tenacity");
  },
  get energyregen_mod() {
    return translate(locale, "energyRegen");
  },
  get energy_regen() {
    return translate(locale, "energyRegen");
  },
  get as_scaling() {
    return translate(locale, "asGrowth");
  },
  get total_as() {
    return translate(locale, "as");
  },
};
export function modifiers(c: Champ, mode: Mode = "aram") {
  return Object.entries((mode === "mayhem" ? c.mayhemBalance : c.balance) ?? {})
    .map(([key, value]) => {
      const flat = key === "ability_haste";
      const val = flat ? value : Math.round((value - 1) * 1000) / 10;
      return {
        label: (val > 0 ? "+" : "") + val + (flat ? "" : "%") + " " + keys[key],
        change: key === "dmg_taken" ? -val : val,
      };
    })
    .filter((x) => x.change !== 0);
}
export const axes = () => [
  translate(locale, "magic"),
  translate(locale, "physical"),
  translate(locale, "front"),
  translate(locale, "engage"),
  translate(locale, "poke"),
  translate(locale, "sustain"),
];
export function traits(c: Champ) {
  const tags = c.tags || "";
  const ap =
    (c.damageProfile ?? c.damage) === "Magic" ||
    (!c.damage && c.roles[0] === "mage");
  return [
    ap,
    !ap && (c.damageProfile ?? c.damage) !== "Mixed",
    c.roles.includes("tank") || /Juggernaut|Warden|Vanguard/.test(tags),
    /Initiator|Vanguard|Diver/.test(tags),
    /Long Range|Artillery|Poke/.test(tags) ||
      [22, 81, 51, 110, 126].includes(c.id),
    /Enchanter|Ally Healing/.test(tags) ||
      [16, 37, 267, 350, 40, 235, 44, 902].includes(c.id),
  ];
}
export function composition(team: Champ[]) {
  return axes().map((_, i) => team.filter((c) => traits(c)[i]).length);
}
export function rankBench(db: DB, game: Frame, plan?: TeamPlan) {
  if (plan)
    return plan.benchRanking.flatMap((ranking) => {
      const c = db.champ[ranking.id];
      return c
        ? [{ c, score: ranking.totalScore, reasons: ranking.reasons, ranking }]
        : [];
    });
  // Keep roster order while waiting for the single native projection.
  return [...new Set([game.id, ...(game.bench ?? [])])]
    .map((id) => db.champ[id])
    .filter(Boolean)
    .map((c) => ({ c, score: 0, reasons: [] as string[], ranking: undefined }));
}
export function visibleGuards(enemies: Enemy[]) {
  return [
    ...new Set(
      enemies
        .flatMap((e) => e.owned)
        .filter((id) => [3157, 3026, 3102, 3814, 3156].includes(id)),
    ),
  ];
}
export function choose(picked: number[], id: number, limit = 4) {
  return id > 0 && picked.length < Math.min(5, limit) && !picked.includes(id)
    ? [...picked, id]
    : picked;
}
export function aligned(i: number, count: number, centers?: number[]) {
  return (
    Math.min(0.88, Math.max(0.12, centers?.[i] ?? (i + 0.5) / count)) * 100
  );
}
export function matchChampion(c: Champ, query: string) {
  return (c.name + " " + c.alias)
    .toLowerCase()
    .includes(query.trim().toLowerCase());
}
export function spellOrder(raw: number[], key: string) {
  const other = raw.find((i) => [1, 3, 6, 7, 13, 14, 21, 32].includes(i)) ?? 32;
  return key === "D" ? [4, other] : [other, 4];
}
export function order(core: number[], late: number[], pivot?: number[]) {
  return [...new Set(pivot?.length ? pivot : [...core, ...late])].filter(
    Boolean,
  );
}
export function styleParams(
  game: Frame,
  id: number,
  mode: Mode,
  choice?: { scope: string; style: StyleChoice },
) {
  const scope = [game.matchScope ?? game.generation, game.id, id, mode].join(
    "/",
  );
  const style: StyleChoice = choice?.scope === scope ? choice.style : "auto";
  const team = game.id === id && game.mode === mode ? (game.team ?? []) : [];
  return { scope, style, team };
}

export function projectedBuild(base: Build, a: Analysis): Build {
  if (!a.activeStyle) return base;
  const core = a.build.core ?? a.build.path.slice(0, 3);
  const unchanged =
    !a.activeStyle.curated && base.core.every((id, i) => id === core[i]);
  return {
    ...base,
    core,
    late: a.build.late ?? a.build.path.slice(3),
    starter: a.build.starter ?? base.starter,
    skills: a.build.skills ?? base.skills,
    runes:
      a.build.runes?.selectedPerkIds?.length === 9 ? a.build.runes : base.runes,
    source: a.activeStyle.curated ? "RiftZero · League Wiki" : base.source,
    boots: a.build.boots ?? base.boots,
    counter: a.build.counter ?? base.counter,
    games: unchanged ? base.games : undefined,
    coreWr: unchanged ? base.coreWr : undefined,
  };
}

export type Step = {
  id: number;
  item: Item;
  bootReason?: string;
  quest?: string;
  blocked?: boolean;
  owned: boolean;
  price: number;
  available: boolean;
  left: number;
};
export function shopFingerprint(build?: Build) {
  if (!build) return "";
  const { starter, boots, core, late, counter, skills, single, coreWr, games } =
    build;
  return JSON.stringify([
    starter,
    boots,
    core,
    late,
    counter,
    skills,
    single,
    coreWr,
    games,
    build.bootWr,
  ]);
}
const purchaseIds: Readonly<Record<number, number>> = special;
export function buyId(id: number) {
  return purchaseIds[id] ?? id;
}
export function plan(
  db: DB,
  path: number[],
  owned: number[] = [],
  gold = 0,
  projection?: Analysis["build"],
): Step[] {
  const inventory = owned.map(buyId);
  const targets = [...new Set(path.map(buyId))];
  // Reserve finished targets first, then spend each remaining component at most once.
  const stock = inventory.slice();
  for (const id of targets) {
    const i = stock.indexOf(id);
    if (i >= 0) stock.splice(i, 1);
  }
  let slots = inventory.length;
  const steps: Step[] = [];
  const merges = quests.filter(
    (q) =>
      projection?.finalSlots?.includes(q.reward) &&
      !inventory.includes(q.reward),
  );
  const bought = new Set(inventory);
  for (const id of targets) {
    const before = stock.length;
    const item = db.item[id] ?? {
      id,
      name: String(id),
      price: 0,
      from: [],
      tags: [],
    };
    const have = inventory.includes(id);
    function credit(id: number, depth: number): number {
      const part = db.item[id];
      if (!part || depth > 5) return 0;
      const i = stock.indexOf(id);
      if (i >= 0) {
        stock.splice(i, 1);
        return part.price;
      }
      return part.from.reduce((sum, x) => sum + credit(x, depth + 1), 0);
    }
    const price = have
      ? 0
      : Math.max(
          0,
          item.price - item.from.reduce((sum, x) => sum + credit(x, 0), 0),
        );
    let blocked = false;
    if (!have) {
      const after = slots + 1 - (before - stock.length);
      if (after > 6 && !projection) continue;
      blocked = after > 6;
      if (!blocked) {
        slots = after;
        bought.add(id);
        const merge = merges.find(
          (q) =>
            q.parts.includes(id) && q.parts.every((part) => bought.has(part)),
        );
        if (merge) slots -= merge.parts.length - 1;
      }
    }
    steps.push({
      id,
      item,
      owned: have,
      price,
      ...(blocked && { blocked }),
      ...(projection?.bootTiming?.itemId === id && {
        bootReason: projection.bootTiming.reason,
      }),
      available: !blocked && !have && item.price > 0 && price <= gold,
      left: have ? 0 : price - gold,
    });
  }
  // A quest owns one slot. Show its next constituent at its chronological
  // position, and keep the full exchange visible on hover.
  for (const step of steps) {
    const actual = projection?.finalSlots?.find((id) => buyId(id) === step.id);
    if (step.owned && actual && db.item[actual]) step.item = db.item[actual];
  }
  return steps.filter((step) => {
    const merge = merges.find((q) => q.parts.includes(step.id));
    if (!merge) return true;
    const parts = steps.filter((x) => merge.parts.includes(x.id));
    if (step !== parts.find((x) => !x.owned)) return false;
    step.quest = translate(locale, "questParts", [
      parts.map((x) => x.item.name).join(" + ") +
        " → " +
        db.item[merge.reward].name,
    ]);
    return true;
  });
}
export function buildSteps(
  db: DB,
  build: Build,
  analysis: Analysis,
  owned: number[] = [],
  gold = 0,
) {
  const projection = analysis.build;
  if (projection.purchaseSteps)
    return plan(db, projection.purchaseSteps, owned, gold, projection);
  const path = order(build.core, build.late, projection.path);
  const boot = build.boots?.[0];
  if (boot && !path.includes(boot)) path.splice(1, 0, boot);
  return plan(db, path, owned, gold).slice(0, 6);
}
export const selectDemo: Frame = {
  phase: "select",
  id: 222,
  team: [51, 22, 21, 236],
  bench: [54, 57, 223, 69, 99],
  mode: "mayhem",
  connected: false,
  generation: -1,
};
export const liveDemo: Frame = {
  ...selectDemo,
  phase: "live",
  team: [54, 61, 157, 432],
  bench: [],
  generation: -2,
  owned: [3031, 6676, 3085, 1037, 1053, 3035],
  gold: 1850,
  level: 11,
  time: 662,
  crit: 0.75,
  speed: 2.43,
  ap: 60,
  enemies: [
    { id: 51, owned: [3032, 3031] },
    { id: 22, owned: [3153] },
    { id: 21, owned: [6676, 3072] },
    { id: 5, owned: [6610, 6333] },
    { id: 14, owned: [3084, 3102] },
  ],
};

export const loadingDemo: Frame = {
  ...selectDemo,
  id: 429,
  phase: "live",
  loading: true,
  generation: -3,
  bench: [],
  team: [54, 57, 61, 157],
  enemies: [51, 22, 21, 236, 222].map((id) => ({ id, owned: [] })),
};
