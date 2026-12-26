import React, { useContext, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import styled, { keyframes } from "styled-components/macro";
import { getVersion } from "@tauri-apps/api/app";
import { SVG } from "components";
import { CounterContext } from "contexts";
import { useAppSelector } from "hooks/storeHooks";
import { isFirstRun } from "store";
import { TimerStatus } from "store/timer/types";
import { StyledButtonPrimary } from "styles";
import { hasEngine } from "timer/engineClient";
import { formatClock } from "utils";
import { RELEASES_LINK } from "./api";
import {
  lastSeenVersion,
  rememberVersion,
  whatsNew,
  type WhatsNew as Versions,
} from "./whatsNew";
import WhatsNewArt from "./WhatsNewArt";

/** Shows itself once after each update, over the main window. */
const WhatsNew: React.FC = () => {
  const compact = useAppSelector((s) => s.settings.compactMode);
  const [versions, setVersions] = useState<Versions | null>(null);

  useEffect(() => {
    if (!hasEngine()) return;
    getVersion()
      .then((current) => {
        const news = whatsNew(current, lastSeenVersion(), isFirstRun);
        // Until it is closed it counts as not seen, and shows again.
        if (news) setVersions(news);
        else rememberVersion(current);
      })
      .catch(console.error);
  }, []);

  // Compact mode has no room for it; it waits for the full window.
  if (!versions || compact) return null;

  return (
    <WhatsNewOverlay
      versions={versions}
      onClose={() => {
        rememberVersion(versions.to);
        setVersions(null);
      }}
    />
  );
};

type OverlayProps = { versions: Versions; onClose: () => void };

export const WhatsNewOverlay: React.FC<OverlayProps> = ({
  versions: { from, to },
  onClose,
}) => {
  const { t } = useTranslation();
  const { count, duration } = useContext(CounterContext);
  const { playing, timerType } = useAppSelector((s) => s.timer);
  const dialog = useRef<HTMLDivElement>(null);
  const done = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    done.current?.focus();
  }, []);

  const onKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Escape") onClose();
    if (e.key !== "Tab" || !dialog.current) return;
    // Keep the keyboard in the overlay while it covers the window.
    const items =
      dialog.current.querySelectorAll<HTMLElement>("a[href], button");
    const [first, last] = [items[0], items[items.length - 1]];
    if (e.shiftKey && document.activeElement === first) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  };

  const focusWaits =
    timerType === TimerStatus.STAY_FOCUS &&
    !playing &&
    count > 0 &&
    count < duration;

  return (
    <StyledOverlay
      ref={dialog}
      role="dialog"
      aria-modal="true"
      aria-labelledby="whats-new-title"
      onKeyDown={onKeyDown}
    >
      <WhatsNewArt />
      <StyledBody>
        <h1 id="whats-new-title">
          {t("updates.youreOn", { version: to })}
        </h1>
        {from && (
          <StyledVersions>
            <span>{from}</span>
            <span role="img" aria-label="→">
              →
            </span>
            <b>{to}</b>
          </StyledVersions>
        )}
        {focusWaits && (
          <p>{t("updates.focusWaits", { time: formatClock(count) })}</p>
        )}
        <StyledActions>
          <a href={RELEASES_LINK} target="_blank" rel="noreferrer">
            {t("updates.whatsNew")}
          </a>
          <StyledButtonPrimary ref={done} onClick={onClose}>
            {t("updates.gotIt")}
          </StyledButtonPrimary>
        </StyledActions>
      </StyledBody>
      <StyledClose aria-label={t("updates.close")} onClick={onClose}>
        <SVG name="close" />
      </StyledClose>
    </StyledOverlay>
  );
};

const enter = keyframes`
  from { opacity: 0; }
`;

const StyledOverlay = styled.div`
  position: fixed;
  top: 0;
  right: 0;
  bottom: 0;
  left: 0;
  z-index: 1000;

  display: flex;
  flex-direction: column;

  background-color: var(--color-bg-primary);
  animation: ${enter} 240ms ease;

  @media (prefers-reduced-motion: reduce) {
    animation: none;
  }
`;

const StyledBody = styled.div`
  flex: 1;
  min-height: 0;
  overflow-y: auto;

  display: flex;
  flex-direction: column;
  padding: 2rem 2.4rem 2.4rem;

  h1 {
    font-family: "Space Grotesk", sans-serif;
    font-size: 2.8rem;
    line-height: 3.4rem;
    font-weight: 500;
    color: var(--color-heading-text);
  }

  p {
    margin-top: 1.4rem;
    font-size: 1.4rem;
    line-height: 2.1rem;
    color: var(--color-body-text);
  }
`;

const StyledVersions = styled.div`
  display: flex;
  gap: 1rem;
  margin-top: 0.8rem;

  font-family: "Space Grotesk", sans-serif;
  font-size: 1.6rem;
  color: var(--color-body-text);

  b {
    font-weight: 500;
    color: var(--color-heading-text);
  }
`;

const StyledActions = styled.div`
  margin-top: auto;
  padding-top: 2rem;

  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1.6rem;

  a {
    padding: 1rem 0;
    font-size: 1.4rem;
    font-weight: 500;
    color: var(--color-heading-text);
    text-decoration: underline;
    text-underline-offset: 0.4rem;
  }

  button {
    width: auto;
    min-width: 10.4rem;
    height: 4.4rem;
    font-size: 1.4rem;
  }

  a:focus-visible {
    outline: 2px solid var(--color-primary);
    outline-offset: 2px;
  }
`;

const StyledClose = styled.button`
  position: absolute;
  top: 0.8rem;
  right: 0.8rem;
  width: 4.4rem;
  height: 4.4rem;

  display: flex;
  align-items: center;
  justify-content: center;

  border: 0;
  background: none;
  color: var(--color-heading-text);
  cursor: pointer;

  svg {
    width: 2rem;
    height: 2rem;
    fill: currentColor;
  }

  &:focus-visible {
    outline: 2px solid var(--color-primary);
    outline-offset: -6px;
  }
`;

export default WhatsNew;
