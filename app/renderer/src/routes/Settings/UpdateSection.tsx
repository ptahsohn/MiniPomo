import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import styled from "styled-components/macro";
import { getVersion } from "@tauri-apps/api/app";
import { Toggler } from "components";
import { useAppDispatch, useAppSelector } from "hooks/storeHooks";
import { setAutoCheckUpdates, setIgnoreUpdate } from "store";
import { StyledButtonNormal, StyledButtonPrimary } from "styles";
import { hasEngine } from "timer/engineClient";
import {
  hasNews,
  megabytes,
  percent,
  updates,
  type UpdateStatus,
} from "updates/api";
import SettingSection from "./SettingSection";

const UpdateSection: React.FC = () => {
  const { t } = useTranslation();
  const dispatch = useAppDispatch();
  const update = useAppSelector((s) => s.update);
  const auto = useAppSelector((s) => s.settings.autoCheckUpdates);
  const skipped = useAppSelector((s) => s.settings.ignoreUpdate);
  const [current, setCurrent] = useState("");

  useEffect(() => {
    if (hasEngine()) getVersion().then(setCurrent).catch(console.error);
  }, []);

  const { status, version, size } = update;
  const offered = hasNews(update, skipped);
  const done = percent(update);

  const notes: Partial<Record<UpdateStatus, string>> = {
    checking: t("updates.checking"),
    upToDate: t("updates.upToDate"),
    checkFailed: t("updates.checkFailed"),
    available: offered
      ? t("updates.available", { version })
      : t("updates.skipped", { version }),
    downloading:
      t("updates.downloading", { version }) +
      (done === null ? "" : ` · ${done}%`),
    ready: t("updates.ready", { version }),
    installing: t("updates.installing", { version }),
    downloadFailed: `${t("updates.downloadFailed")}. ${t(
      "updates.nothingChanged"
    )}`,
    installFailed: `${t("updates.installFailed")}. ${t(
      "updates.nothingChanged"
    )}`,
  };

  return (
    <SettingSection heading={t("updates.title")}>
      <StyledVersion>MiniPomo {current}</StyledVersion>
      <StyledNote role="status">{notes[status] ?? ""}</StyledNote>
      {status === "available" && (
        <StyledNote>
          {size
            ? `${t("updates.size", { size: megabytes(size) })}. `
            : ""}
          {t("updates.keepsRunning")}
        </StyledNote>
      )}
      {(status === "ready" || status === "installing") && (
        <StyledNote>{t("updates.restartNote")}</StyledNote>
      )}

      <StyledButtons>
        {["idle", "checking", "upToDate", "checkFailed"].includes(
          status
        ) && (
          <StyledButtonNormal
            disabled={status === "checking"}
            onClick={updates.check}
          >
            {t("updates.checkNow")}
          </StyledButtonNormal>
        )}
        {(status === "available" || status === "downloadFailed") && (
          <StyledButtonPrimary
            onClick={() => {
              dispatch(setIgnoreUpdate(""));
              updates.download();
            }}
          >
            {status === "available"
              ? t("updates.download")
              : t("updates.tryAgain")}
          </StyledButtonPrimary>
        )}
        {status === "available" && offered && (
          <StyledButtonNormal
            onClick={() => dispatch(setIgnoreUpdate(version ?? ""))}
          >
            {t("updates.skip")}
          </StyledButtonNormal>
        )}
        {status === "downloading" && (
          <StyledButtonNormal onClick={updates.cancel}>
            {t("updates.cancel")}
          </StyledButtonNormal>
        )}
        {(status === "ready" || status === "installFailed") && (
          <StyledButtonPrimary onClick={updates.restart}>
            {status === "ready"
              ? t("updates.restart")
              : t("updates.tryAgain")}
          </StyledButtonPrimary>
        )}
      </StyledButtons>

      <Toggler
        id="auto-check-updates"
        label={t("updates.auto")}
        checked={auto}
        onChange={() => dispatch(setAutoCheckUpdates(!auto))}
      />
    </SettingSection>
  );
};

const StyledVersion = styled.p`
  margin-top: 0.8rem;
  font-size: 1.3rem;
  font-weight: 500;
  color: var(--color-heading-text);
`;

const StyledNote = styled.p`
  font-size: 1.2rem;
  line-height: 1.5;
  color: var(--color-body-text);
`;

const StyledButtons = styled.div`
  display: grid;
  gap: 0.8rem;
  padding: 1rem 0 0.6rem;

  &:empty {
    display: none;
  }
`;

export default UpdateSection;
