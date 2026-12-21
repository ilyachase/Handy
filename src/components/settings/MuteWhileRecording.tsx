import React from "react";
import { useTranslation } from "react-i18next";
import { Slider } from "../ui/Slider";
import { useSettings } from "../../hooks/useSettings";

interface MuteWhileRecordingProps {
  descriptionMode?: "inline" | "tooltip";
  grouped?: boolean;
}

export const MuteWhileRecording: React.FC<MuteWhileRecordingProps> = React.memo(
  ({ descriptionMode = "tooltip", grouped = false }) => {
    const { t } = useTranslation();
    const { getSetting, updateSetting } = useSettings();

    const amount =
      getSetting("recording_ducking_percent") ??
      (getSetting("mute_while_recording") ? 100 : 0);

    return (
      <Slider
        value={Math.min(100, amount)}
        min={0}
        max={100}
        step={1}
        formatValue={(value) => String(value) + "%"}
        onChange={(value) => updateSetting("recording_ducking_percent", value)}
        label={t("settings.debug.muteWhileRecording.label")}
        description={t("settings.debug.muteWhileRecording.description")}
        descriptionMode={descriptionMode}
        grouped={grouped}
      />
    );
  },
);
