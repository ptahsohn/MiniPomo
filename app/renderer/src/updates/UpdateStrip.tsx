import React from "react";
import { useTranslation } from "react-i18next";
import { useAppSelector } from "hooks/storeHooks";
import { hasNews, megabytes, percent, updates } from "./api";

/** The line in the menu bar panel about a new version. */
const UpdateStrip: React.FC = () => {
  const { t } = useTranslation();
  const update = useAppSelector((s) => s.update);
  const skipped = useAppSelector((s) => s.settings.ignoreUpdate);

  if (!hasNews(update, skipped)) return null;

  const { status, version, size, received } = update;
  const done = percent(update);

  const view: Record<
    string,
    { title: string; note: string; label?: string; run?: () => void }
  > = {
    available: {
      title: t("updates.available", { version }),
      note: size
        ? t("updates.size", { size: megabytes(size) })
        : t("updates.keepsRunning"),
      label: t("updates.download"),
      run: updates.download,
    },
    downloading: {
      title: t("updates.downloading", { version }),
      note: size
        ? t("updates.progress", {
            done: megabytes(received),
            size: megabytes(size),
          })
        : `${megabytes(received)} MB`,
      label: t("updates.cancel"),
      run: updates.cancel,
    },
    ready: {
      title: t("updates.ready", { version }),
      note: t("updates.restartNote"),
      label: t("updates.restart"),
      run: updates.restart,
    },
    installing: {
      title: t("updates.installing", { version }),
      note: t("updates.restartNote"),
    },
    downloadFailed: {
      title: t("updates.downloadFailed"),
      note: t("updates.nothingChanged"),
      label: t("updates.tryAgain"),
      run: updates.download,
    },
    installFailed: {
      title: t("updates.installFailed"),
      note: t("updates.nothingChanged"),
      label: t("updates.tryAgain"),
      run: updates.restart,
    },
  };
  const shown = view[status];
  if (!shown) return null;

  return (
    <section
      className="pl-card pl-update"
      aria-label={t("updates.title")}
    >
      <div className="pl-row-between">
        <div className="pl-update-text">
          <div className="pl-update-title" role="status">
            {shown.title}
          </div>
          <div className="pl-muted pl-small">{shown.note}</div>
        </div>
        {shown.run && (
          <button
            className={`pl-button${
              status === "ready" ? " primary" : ""
            }`}
            onClick={shown.run}
          >
            {shown.label}
          </button>
        )}
      </div>
      {status === "downloading" && done !== null && (
        <div
          className="pl-progress"
          role="progressbar"
          aria-label={shown.title}
          aria-valuenow={done}
          aria-valuemin={0}
          aria-valuemax={100}
        >
          <div
            className="pl-progress-fill pl-update-fill"
            style={{ width: `${done}%` }}
          />
        </div>
      )}
    </section>
  );
};

export default UpdateStrip;
