import { t as translate, locale } from "./i18n";
import { Download, RefreshCw } from "lucide-react";
import type { Ready } from "./useRift";

export function UpdateBanner({ u }: { u: Ready }) {
  const r = u.updateAlert;
  if (!r) return null;
  return (
    <aside className="update-banner" role="status">
      <div className="content row">
        <strong>
          {translate(locale, "updateAvailableV")}
          {r.latest}
        </strong>
        <small>
          {translate(locale, "currentV")}
          {u.appVersion}
        </small>
        <span>{r.headline}</span>
        <button className="primary" onClick={u.openUpdate}>
          <Download />
          {translate(locale, "downloadUpdate")}
        </button>
        <button onClick={u.snoozeUpdate}>{translate(locale, "later")}</button>
        <button
          className="link"
          onClick={() => void u.update({ dismissed_version: r.latest })}
        >
          {translate(locale, "skipVersion")}
        </button>
      </div>
    </aside>
  );
}

export function UpdateSettings({ u }: { u: Ready }) {
  const r = u.release;
  const status = u.checking
    ? translate(locale, "checking")
    : r?.error
      ? translate(locale, "checkUnavailable")
      : r?.available
        ? translate(locale, "updateVLabel", [r.latest ?? "—"])
        : r?.checkedAt
          ? translate(locale, "upToDate")
          : translate(locale, "notChecked");
  const auto = u.config.check_updates;
  return (
    <section className="stack">
      <div className="row spread wrap">
        <h2>
          <RefreshCw />
          {translate(locale, "updates")}
        </h2>
        <strong>
          v{u.appVersion} · {status}
        </strong>
        <small>
          {translate(locale, "lastChecked") + " "}
          {r?.checkedAt
            ? new Date(r.checkedAt * 1000).toLocaleString(locale)
            : "—"}
        </small>
        <button disabled={u.checking} onClick={() => void u.checkUpdates()}>
          {translate(locale, "checkNow")}
        </button>
        {r?.available && (
          <button className="primary" onClick={u.openUpdate}>
            {translate(locale, "downloadUpdate")}
          </button>
        )}
        {u.config.dismissed_version && (
          <button onClick={() => void u.update({ dismissed_version: "" })}>
            {translate(locale, "restoreSkippedVersion")}
          </button>
        )}
      </div>
      <div className="row spread">
        <span>
          {translate(locale, "checkOnStartup")}
          <small>{translate(locale, "checksPublicGithubReleasesAtMost")}</small>
        </span>
        <button
          role="switch"
          aria-label={translate(locale, "automaticChecks")}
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
