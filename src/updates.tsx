import { Download, RefreshCw } from "lucide-react";
import type { Ready } from "./useRift";

export function UpdateBanner({ u }: { u: Ready }) {
  const r = u.updateAlert;
  if (!r) return null;
  return (
    <aside className="update-banner" role="status">
      <div className="content row">
        <strong>新版本可用 · v{r.latest}</strong>
        <small>目前 v{u.appVersion}</small>
        <span>{r.headline}</span>
        <button className="primary" onClick={u.openUpdate}>
          <Download />
          前往下載更新
        </button>
        <button onClick={u.snoozeUpdate}>稍後提醒</button>
        <button
          className="link"
          onClick={() => void u.update({ dismissed_version: r.latest })}
        >
          略過此版
        </button>
      </div>
    </aside>
  );
}

export function UpdateSettings({ u }: { u: Ready }) {
  const r = u.release;
  const status = u.checking
    ? "檢查中…"
    : r?.error
      ? "暫時無法檢查"
      : r?.available
        ? `有新版 v${r.latest}`
        : r?.checkedAt
          ? "已是最新"
          : "尚未檢查";
  const auto = u.config.check_updates;
  return (
    <section className="stack">
      <div className="row spread wrap">
        <h2>
          <RefreshCw />
          版本與更新
        </h2>
        <strong>
          v{u.appVersion} · {status}
        </strong>
        <small>
          上次檢查　
          {r?.checkedAt
            ? new Date(r.checkedAt * 1000).toLocaleString("zh-TW")
            : "—"}
        </small>
        <button disabled={u.checking} onClick={() => void u.checkUpdates()}>
          立即檢查更新
        </button>
        {r?.available && (
          <button className="primary" onClick={u.openUpdate}>
            前往下載更新
          </button>
        )}
        {u.config.dismissed_version && (
          <button onClick={() => void u.update({ dismissed_version: "" })}>
            恢復已略過版本
          </button>
        )}
      </div>
      <div className="row spread">
        <span>
          啟動時自動檢查更新　
          <small>每 24 小時最多檢查一次，僅查詢 GitHub 公開版本</small>
        </span>
        <button
          role="switch"
          aria-label="自動檢查更新"
          aria-checked={!!auto}
          className={"toggle " + (auto ? "on" : "")}
          onClick={() => void u.update({ check_updates: !auto })}
        >
          <span />
        </button>
      </div>
    </section>
  );
}
