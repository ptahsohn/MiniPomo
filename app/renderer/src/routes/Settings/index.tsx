import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { getFromStorage, saveToStorage } from "utils";
import { StyledSettings } from "styles";
import { Alert } from "components";

import FeatureSection from "./FeatureSection";
import LanguageSection from "./LanguageSection";
import HelpSection from "./HelpSection";
import ShortcutSection from "./ShortcutSection";
import FocusSection from "./FocusSection";
import StickySection from "./StickySection";
import SettingHeader from "./SettingHeader";
import { useAppSelector } from "hooks/storeHooks";
import { hasNews } from "updates/api";
import UpdateSection from "./UpdateSection";

export default function Settings() {
  const { t } = useTranslation();
  const alertState = getFromStorage("alert") || null;

  const [alert, setAlert] = useState(alertState);

  const news = useAppSelector((s) =>
    hasNews(s.update, s.settings.ignoreUpdate)
  );

  return (
    <StyledSettings>
      <SettingHeader />
      {alert === null && (
        <Alert
          heading={t("settings.alertHeading")}
          body={t("settings.alertBody")}
          onClose={() => {
            saveToStorage("alert", "hide");
            setAlert("hide");
          }}
        />
      )}
      {/* A new version comes first, so the dot on the tab leads to it. */}
      {news && <UpdateSection />}
      <LanguageSection />
      <FeatureSection />
      <FocusSection />
      <ShortcutSection />
      {!news && <UpdateSection />}
      <HelpSection />
      <StickySection />
    </StyledSettings>
  );
}
