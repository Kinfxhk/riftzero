import { t as translate, locale } from "./i18n";
import { createRoot } from "react-dom/client";
import {
  FlaskConical,
  MonitorPlay,
  Moon,
  Settings2,
  Sun,
  Swords,
  Trophy,
  X,
} from "lucide-react";
import "@fontsource/cinzel/latin-700.css";
import "@fontsource/barlow-condensed/latin-700.css";
import "@fontsource/jetbrains-mono/latin-500.css";
import "./style.css";
import { useRift, type Ready } from "./useRift";
import { UpdateBanner } from "./updates";
import { Overlay } from "./visuals";
import { Work, ModeToggle } from "./work";
import { Lab, Tiers, Settings, LanguageSelect } from "./pages";
const navigation = () =>
  [
    ["work", translate(locale, "match"), Swords],
    ["lab", translate(locale, "augments"), FlaskConical],
    ["tiers", translate(locale, "tiers"), Trophy],
    ["settings", translate(locale, "settings"), Settings2],
  ] as const;
function Desktop() {
  const app = useRift();
  if (!app.db || !app.config)
    return (
      <div className="loading">
        <b className="display">RIFTZERO</b>
        {app.error || translate(locale, "loadingLocalData")}
      </div>
    );
  return <DesktopView u={app as Ready} />;
}
export function DesktopView({ u }: { u: Ready }) {
  return (
    <div className={"desktop " + (u.config.light ? "paper" : "")}>
      <header>
        <div className="content row spread">
          <div className="brand">
            <img src="/mark.svg" alt="" />
            <b className="display">
              RIFT<span>ZERO</span>
            </b>
            <sup>V{u.appVersion}</sup>
          </div>
          <nav>
            {navigation().map(([key, label, Glyph]) => (
              <button
                key={key}
                onClick={() => {
                  u.setPage(key);
                  if (key === "tiers") u.setInspect(0);
                  document.querySelector("main")?.scrollTo(0, 0);
                }}
                className={u.page === key ? "active" : ""}
              >
                <Glyph />
                {label}
              </button>
            ))}
          </nav>
          <div className="row">
            <div className="account">
              <span className="row">
                <i className={"dot " + (u.frame.connected ? "online" : "")} />
                {u.frame.tag || translate(locale, "offline")}
              </span>
              <small>PATCH {u.db.patch}</small>
            </div>
            <LanguageSelect u={u} compact />
            <button
              onClick={() => void u.enter(u.demo ? "exit" : "select")}
              className={u.demo ? "selected" : ""}
            >
              {u.demo ? <X /> : <MonitorPlay />}
              {u.demo
                ? translate(locale, "endDemo")
                : translate(locale, "demo")}
            </button>
            <button
              title={translate(locale, "switchTheme")}
              onClick={() => void u.update({ light: !u.config.light })}
            >
              {u.config.light ? <Moon /> : <Sun />}
            </button>
          </div>
        </div>
      </header>
      <UpdateBanner u={u} />
      <main>
        <div className="content stack">
          {u.demo && (
            <div className="demo row spread">
              <div className="row">
                <span className="dot" />
                {translate(locale, "demoNoChangesToYourGame")}
              </div>
              <div className="row">
                {(u.game.phase === "select" || u.game.loading) && (
                  <ModeToggle
                    value={u.game.mode}
                    change={(m) =>
                      void u.enter(u.game.loading ? "loading" : "select", 3, m)
                    }
                  />
                )}
                <button
                  className={u.game.phase === "select" ? "selected" : ""}
                  onClick={() => void u.enter("select")}
                >
                  {translate(locale, "draft")}
                </button>
                <button
                  className={u.game.loading ? "selected" : ""}
                  onClick={() => void u.enter("loading", 3, u.game.mode)}
                >
                  {translate(locale, "loadingDemo")}
                </button>
                <button
                  className={
                    u.game.phase === "live" && !u.game.loading ? "selected" : ""
                  }
                  onClick={() => void u.enter("live")}
                >
                  {translate(locale, "augmentsLabel")}
                </button>
              </div>
            </div>
          )}
          {u.page === "work" ? (
            <Work u={u} />
          ) : u.page === "lab" ? (
            <Lab u={u} />
          ) : u.page === "tiers" ? (
            <Tiers u={u} />
          ) : (
            <Settings u={u} />
          )}
        </div>
      </main>
      <footer>
        <div className="content row spread">
          <span className="row">
            <i className={"dot " + (u.frame.connected ? "online" : "")} />
            {u.frame.connected
              ? translate(locale, "lcuConnected")
              : translate(locale, "waitingForClient")}{" "}
            {u.db.fallback?.length
              ? " " + translate(locale, "localSnapshot")
              : ""}
          </span>
          <span>
            PATCH {u.db.patch} / ARAMGG + OP.GG + DDRAGON {u.db.dd} + CDRAGON +
            LEAGUE WIKI
          </span>
        </div>
      </footer>
      {u.toast && <div className="toast">{u.toast}</div>}
    </div>
  );
}
const container =
  typeof document !== "undefined" && document.getElementById("root");
if (container)
  createRoot(container).render(
    location.hash.startsWith("#overlay-") ? <Overlay /> : <Desktop />,
  );
