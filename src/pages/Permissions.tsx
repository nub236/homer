import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api, errorText } from "../api";
import { formatHotkey } from "../lib/format";
import type { PermissionsStatus, PublicConfig } from "../types";
import { Button, Icon, Notice, PageHeader, RowIcon, StatusBadge } from "../components/ui";

interface PermissionsProps {
  hotkey: string;
  platform: string;
  setConfig: React.Dispatch<React.SetStateAction<PublicConfig | null>>;
}

type Busy = "mic" | "access" | "hotkey" | null;

const MIC_LABEL: Record<string, string> = {
  granted: "Allowed",
  denied: "Blocked",
  not_determined: "Not set",
  unknown: "Unknown",
};

export default function Permissions({ hotkey, platform, setConfig }: PermissionsProps) {
  const [status, setStatus] = useState<PermissionsStatus | null>(null);
  const [busy, setBusy] = useState<Busy>(null);
  const [recording, setRecording] = useState(false);
  const [hint, setHint] = useState<string | null>(null);
  const [info, setInfo] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [hotkeyError, setHotkeyError] = useState<string | null>(null);

  const currentPlatform = status?.platform ?? platform;

  const refreshPermissions = useCallback(async () => {
    try {
      const next = await api.getPermissions();
      setStatus(next);
      // Clear old "come back here" hints as soon as the permission is on.
      if (next.microphone === "granted") {
        setError((prev) =>
          prev && prev.startsWith("Microphone access is off") ? null : prev,
        );
      }
      if (next.accessibility === "granted") {
        setInfo((prev) =>
          prev === "Turn on Homer in System Settings, then come back here." ? null : prev,
        );
      }
      if (next.microphone === "granted" && next.accessibility === "granted") {
        setHotkeyError(null);
      }
      if (next.accessibility === "granted") {
        try {
          const updated = await api.retryHotkey();
          setConfig(updated);
          setHotkeyError(null);
        } catch (retryError) {
          setHotkeyError(errorText(retryError));
        }
      }
    } catch (refreshError) {
      setError(errorText(refreshError));
    }
  }, [setConfig]);

  useEffect(() => {
    void refreshPermissions();
    const unlistens: Array<Promise<() => void>> = [];
    let disposed = false;

    unlistens.push(
      listen<{ hotkey: string }>("hotkey-recorded", async ({ payload }) => {
        setRecording(false);
        setHint(null);
        setBusy("hotkey");
        try {
          const updated = await api.setHotkey(payload.hotkey);
          if (disposed) return;
          setConfig(updated);
          setHotkeyError(null);
          setError(null);
          setInfo("Shortcut updated.");
        } catch (recordedError) {
          if (!disposed) setError(errorText(recordedError));
        } finally {
          if (!disposed) setBusy(null);
        }
      }),
    );
    unlistens.push(
      listen<string>("hotkey-record-hint", ({ payload }) => {
        if (!disposed) setHint(payload);
      }),
    );
    unlistens.push(
      listen<string>("hotkey-record-error", ({ payload }) => {
        if (disposed) return;
        setRecording(false);
        setBusy(null);
        setHint(null);
        setError(payload);
      }),
    );
    unlistens.push(
      listen("hotkey-record-cancelled", () => {
        if (disposed) return;
        setRecording(false);
        setHint(null);
      }),
    );

    const onFocus = () => {
      void refreshPermissions();
    };
    window.addEventListener("focus", onFocus);
    // Poll while this page is open, so grants made in System Settings show up
    // even when the focus event is missed.
    const poll = window.setInterval(() => {
      void refreshPermissions();
    }, 800);

    return () => {
      disposed = true;
      window.clearInterval(poll);
      window.removeEventListener("focus", onFocus);
      unlistens.forEach((promise) => promise.then((unlisten) => unlisten()).catch(() => {}));
      void api.cancelHotkeyRecording().catch(() => {});
    };
  }, [refreshPermissions]);

  async function allowMicrophone() {
    setInfo(null);
    setError(null);
    setBusy("mic");
    try {
      const result = await api.requestMicrophonePermission();
      await refreshPermissions();
      if (result === "granted") {
        setInfo("Microphone is allowed.");
      } else if (result === "denied") {
        setError("Microphone access is off. Turn it on in System Settings, then come back here.");
      } else {
        setInfo("Microphone access will be checked again when you start dictating.");
      }
    } catch (micError) {
      setError(errorText(micError));
    } finally {
      setBusy(null);
    }
  }

  async function openAccessibility() {
    setInfo(null);
    setError(null);
    setBusy("access");
    try {
      const result = await api.requestAccessibilityPermission();
      await refreshPermissions();
      if (result === "granted") {
        setInfo("Accessibility is allowed.");
      } else {
        setInfo("Turn on Homer in System Settings, then come back here.");
      }
    } catch (accessError) {
      setError(errorText(accessError));
    } finally {
      setBusy(null);
    }
  }

  async function toggleRecording() {
    if (recording) {
      void api.cancelHotkeyRecording().catch(() => {});
      setRecording(false);
      setHint(null);
      return;
    }
    setInfo(null);
    setError(null);
    setHint(null);
    try {
      await api.startHotkeyRecording();
      setRecording(true);
    } catch (recordError) {
      setError(errorText(recordError));
    }
  }

  const micState = status?.microphone ?? "unknown";
  const accessState = status?.accessibility ?? "unknown";
  const isMac = currentPlatform === "macos";

  const micBadgeIcon =
    micState === "granted"
      ? "checkCircle"
      : micState === "denied"
        ? "xCircle"
        : "questionCircle";

  const micButtonTitle =
    busy === "mic"
      ? "Waiting…"
      : micState === "denied"
        ? "Open Settings"
        : micState === "not_determined" && isMac
          ? "Allow"
          : "Check";

  return (
    <div className="page page-scroll">
      <PageHeader title="Permissions" subtitle="Allow access, then set your shortcut." />

      <div className="card perm-card">
        <RowIcon name="mic" />
        <div className="card-copy">
          <div className="card-title">
            Microphone <StatusBadge label={MIC_LABEL[micState] ?? "Unknown"} icon={micBadgeIcon} />
          </div>
          <p className="card-desc">Needed to hear your voice.</p>
        </div>
        {micState !== "granted" && (
          <Button
            small
            kind={micState === "not_determined" ? "primary" : "secondary"}
            disabled={busy !== null}
            onClick={() =>
              micState === "denied"
                ? void api.openMicrophoneSettings()
                : void allowMicrophone()
            }
          >
            {micButtonTitle}
          </Button>
        )}
      </div>

      <div className="card perm-card">
        <RowIcon name="accessibility" />
        <div className="card-copy">
          <div className="card-title">
            {isMac ? "Accessibility" : "Cursor access"}{" "}
            <StatusBadge
              label={isMac ? (accessState === "granted" ? "Allowed" : "Needed") : "Limited"}
              icon={accessState === "granted" ? "checkCircle" : "warning"}
            />
          </div>
          <p className="card-desc">
            {isMac
              ? "Inserts your words into other apps."
              : "Text around the cursor is read on macOS only. Homer pastes with the clipboard here."}
          </p>
        </div>
        {isMac && accessState !== "granted" && (
          <Button
            small
            disabled={busy !== null}
            onClick={() => void openAccessibility()}
          >
            {busy === "access" ? "Waiting…" : "Open Settings"}
          </Button>
        )}
      </div>

      <div className="card perm-card perm-shortcut">
        <RowIcon name="keyboard" />
        <div className="card-copy">
          <div className="card-title">
            Shortcut
            {recording && <StatusBadge label="Recording" icon="waveform" />}
          </div>
          <p className="card-desc">
            {recording ? "Press your new shortcut now." : "Tap to toggle. Hold and release to talk."}
          </p>
        </div>
        <div className="shortcut-side">
          <Button
            small
            kind="secondary"
            disabled={busy === "hotkey"}
            onClick={() => void toggleRecording()}
          >
            {busy === "hotkey" ? "Saving…" : recording ? "Cancel" : "Change"}
          </Button>
          <span className="hotkey-label">
            {recording && <Icon name="waveform" size={10} />}
            {recording ? "Press keys…" : formatHotkey(hotkey, currentPlatform, false)}
          </span>
        </div>
        {(recording || hint) && (
          <p className="hotkey-help">
            {recording
              ? "Hold a shortcut key, or press one modifier alone. Left and right modifiers are separate. Press Esc to cancel."
              : hint}
          </p>
        )}
      </div>

      {info && <Notice kind="info" text={info} />}
      {error && <Notice kind="error" text={error} />}
      {!error && isMac && accessState !== "granted" && (
        <Notice kind="warning" text="Allow Accessibility above to use the shortcut." />
      )}
      {!error && isMac && accessState === "granted" && hotkeyError && (
        <Notice
          kind="warning"
          text={`${hotkeyError} Allow access in System Settings, then come back here. If it still fails, quit and reopen Homer.`}
        />
      )}
    </div>
  );
}
