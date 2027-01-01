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
import { Lab, Tiers, Settings } from "./pages";
const navigation = [
  ["work", "對戰", Swords],
  ["lab", "海克斯選卡", FlaskConical],
  ["tiers", "英雄榜", Trophy],
  ["settings", "設定", Settings2],
] as const;
function Desktop() {
  const app = useRift();
  if (!app.db || !app.config)
    return (
      <div className="loading">
        <b className="display">RIFTZERO</b>
        {app.error || "連接本機資料…"}
      </div>
    );
  const u = app as Ready;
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
            {navigation.map(([key, label, Glyph]) => (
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
                {u.frame.tag || "未連線"}
              </span>
              <small>PATCH {u.db.patch}</small>
            </div>
            <button
              onClick={() => void u.enter(u.demo ? "exit" : "select")}
              className={u.demo ? "selected" : ""}
            >
              {u.demo ? <X /> : <MonitorPlay />}
              {u.demo ? "結束模擬" : "模擬預覽"}
            </button>
            <button
              title="切換主題"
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
                模擬預覽 · 不會寫入遊戲
              </div>
              <div className="row">
                {u.game.phase === "select" && (
                  <ModeToggle
                    value={u.game.mode}
                    change={(m) => void u.enter("select", 3, m)}
                  />
                )}
                <button
                  className={u.game.phase === "select" ? "selected" : ""}
                  onClick={() => void u.enter("select")}
                >
                  選角與換角
                </button>
                <button
                  className={u.game.phase === "live" ? "selected" : ""}
                  onClick={() => void u.enter("live")}
                >
                  局內選卡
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
            {u.frame.connected ? "LCU 已連線" : "等待客戶端"}{" "}
            {u.db.fallback?.length ? " · 本機快照" : ""}
          </span>
          <span>
            PATCH {u.db.patch}　 /　 ARAMGG　 +　 OP.GG　 +　 DDRAGON {u.db.dd}
            　 +　 CDRAGON　 +　 LEAGUE WIKI
          </span>
        </div>
      </footer>
      {u.toast && <div className="toast">{u.toast}</div>}
    </div>
  );
}
createRoot(document.getElementById("root")!).render(
  location.hash.startsWith("#overlay-") ? <Overlay /> : <Desktop />,
);
