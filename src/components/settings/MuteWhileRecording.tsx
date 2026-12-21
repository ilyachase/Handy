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
    const { t, i18n } = useTranslation();
    const milliseconds = React.useMemo(
      () =>
        new Intl.NumberFormat(i18n.language, {
          style: "unit",
          unit: "millisecond",
          unitDisplay: "narrow",
        }),
      [i18n.language],
    );
    const { getSetting, updateSetting } = useSettings();

    const amount =
      getSetting("recording_ducking_percent") ??
      (getSetting("mute_while_recording") ? 100 : 0);

    return (
      <>
        <Slider
          value={Math.min(100, amount)}
          min={0}
          max={100}
          step={1}
          formatValue={(value) => String(value) + "%"}
          onChange={(value) =>
            updateSetting("recording_ducking_percent", value)
          }
          label={t("settings.debug.muteWhileRecording.label")}
          description={t("settings.debug.muteWhileRecording.description")}
          descriptionMode={descriptionMode}
          grouped={grouped}
        />
        <Slider
          value={Math.min(300, getSetting("recording_fade_ms") ?? 150)}
          min={0}
          max={300}
          step={10}
          formatValue={(value) => milliseconds.format(value)}
          onChange={(value) => updateSetting("recording_fade_ms", value)}
          label={t("settings.debug.muteWhileRecording.fadeLabel")}
          description={t("settings.debug.muteWhileRecording.fadeDescription")}
          disabled={amount === 0}
          descriptionMode={descriptionMode}
          grouped={grouped}
        />
      </>
    );
  },
);
