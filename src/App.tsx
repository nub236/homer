import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api, errorText } from "./api";
import Account from "./pages/Account";
import Dictionary from "./pages/Dictionary";
import History from "./pages/History";
import Mappings from "./pages/Mappings";
import Permissions from "./pages/Permissions";
import SettingsHub from "./pages/SettingsHub";
import { Icon } from "./components/ui";
import { SETUP_PAGES } from "./types";
import type {
  HistoryEntry,
  Mapping,
  Page,
  PhaseEvent,
  PublicConfig,
  RuntimeInfo,
  Style,
} from "./types";

type Toast = { kind: "error" | "success" | "info"; text: string };

const STEP_TITLES = ["Permissions", "Model", "Dictionary", "Mappings"];

export default function App() {
  const [config, setConfig] = useState<PublicConfig | null>(null);
  const [runtime, setRuntime] = useState<RuntimeInfo | null>(null);
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [page, setPage] = useState<Page>("permissions");
  const [booted, setBooted] = useState(false);

  const [draftKey, setDraftKey] = useState("");
  const [draftStyle, setDraftStyle] = useState<Style>("formal");
  const [showKey, setShowKey] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);
  const [actionBusy, setActionBusy] = useState(false);
  const [toast, setToast] = useState<Toast | null>(null);

  const toastTimer = useRef<number | null>(null);
  const pendingPage = useRef<Page | null>(null);

  const showToast = useCallback((text: string, kind: Toast["kind"] = "error") => {
    setToast({ text, kind });
    if (toastTimer.current) window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(null), 4200);
  }, []);

  // Initial load.
  useEffect(() => {
    let active = true;
    Promise.all([api.getConfig(), api.getRuntime(), api.getHistory(), api.getPermissions()])
      .then(([loadedConfig, loadedRuntime, loadedHistory, permissions]) => {
        if (!active) return;
        setConfig(loadedConfig);
        setRuntime(loadedRuntime);
        setHistory(loadedHistory);
        setDraftStyle(loadedConfig.style);
        const needsPermissions =
          permissions.microphone !== "granted" ||
          (loadedRuntime.platform === "macos" && permissions.accessibility !== "granted");
        setPage(
          pendingPage.current ??
            (!loadedConfig.onboardingComplete || needsPermissions ? "permissions" : "settings"),
        );
        setBooted(true);
      })
      .catch((error) => {
        if (!active) return;
        setBooted(true);
        showToast(errorText(error), "error");
      });
    return () => {
      active = false;
    };
  }, [showToast]);

  useEffect(() => {
    return () => {
      if (toastTimer.current) window.clearTimeout(toastTimer.current);
    };
  }, []);

  useEffect(() => {
    if (config) setDraftStyle(config.style);
  }, [config?.style]);

  // Tray navigation and backend dictation events.
  useEffect(() => {
    const unlistens: Array<Promise<() => void>> = [];
    unlistens.push(
      listen<string>("navigate", ({ payload }) => {
        const next = payload as Page;
        pendingPage.current = next;
        setPage(next);
        setActionError(null);
      }),
    );
    unlistens.push(
      listen<PhaseEvent>("dictation-phase", ({ payload }) => {
        if (payload.phase === "error") {
          showToast(payload.message ?? "Something went wrong. Try again.", "error");
        }
      }),
    );
    unlistens.push(
      listen("history-updated", () => {
        api
          .getHistory()
          .then(setHistory)
          .catch(() => {});
      }),
    );
    return () => {
      unlistens.forEach((promise) => promise.then((unlisten) => unlisten()).catch(() => {}));
    };
  }, [showToast]);

  const handleSaveDictionary = useCallback(async (terms: string[]) => {
    const updated = await api.saveDictionary(terms);
    setConfig(updated);
  }, []);

  const handleSaveMappings = useCallback(async (mappings: Mapping[]) => {
    const updated = await api.saveMappings(mappings);
    setConfig(updated);
  }, []);

  const handleDeleteHistory = useCallback(async (ids: string[]) => {
    const updated = await api.deleteHistory(ids);
    setHistory(updated);
  }, []);

  if (!booted || !config) {
    return (
      <div className="app">
        <div className="loading">Loading…</div>
      </div>
    );
  }

  const isOnboarding = !config.onboardingComplete;
  const platform = runtime?.platform ?? "macos";
  const setupIndex = SETUP_PAGES.indexOf(page);
  const isSetupPage = setupIndex !== -1;

  function go(next: Page) {
    setActionError(null);
    setPage(next);
  }

  async function saveAccountStep() {
    if (!config) return;
    if (!draftKey.trim() && !config.hasApiKey) {
      setActionError("Enter your Speechify API key.");
      return;
    }
    setActionBusy(true);
    setActionError(null);
    try {
      const updated = await api.saveAccount(draftKey.trim() || null, draftStyle);
      setConfig(updated);
      setDraftKey("");
      setShowKey(false);
      if (isOnboarding) {
        go("dictionary");
      } else {
        go("settings");
      }
    } catch (error) {
      setActionError(errorText(error));
    } finally {
      setActionBusy(false);
    }
  }

  async function toggleShowKey() {
    if (!showKey && draftKey === "" && config?.hasApiKey) {
      try {
        const savedKey = await api.getApiKey();
        if (savedKey) setDraftKey(savedKey);
      } catch {
        // Leave the field blank if the key cannot be read.
      }
    }
    setShowKey((visible) => !visible);
  }

  async function finishOnboarding() {
    setActionBusy(true);
    setActionError(null);
    try {
      const updated = await api.finishSetup();
      await api.hideMainWindow();
      setConfig(updated);
      setPage("settings");
    } catch (error) {
      setActionError(errorText(error));
    } finally {
      setActionBusy(false);
    }
  }

  async function handlePrimary() {
    if (actionBusy) return;
    setActionError(null);
    if (page === "account") {
      await saveAccountStep();
      return;
    }
    if (isOnboarding) {
      if (page === "mappings") {
        await finishOnboarding();
      } else if (setupIndex >= 0 && setupIndex < SETUP_PAGES.length - 1) {
        go(SETUP_PAGES[setupIndex + 1]);
      }
    } else {
      go("settings");
    }
  }

  function handleBack() {
    setActionError(null);
    if (isOnboarding && setupIndex > 0) go(SETUP_PAGES[setupIndex - 1]);
  }

  let content: React.ReactNode;

  if (page === "history") {
    content = (
      <History
        entries={history}
        onDelete={handleDeleteHistory}
        onDone={() => go("settings")}
        onNotice={(message) => showToast(message, "error")}
      />
    );
  } else if (page === "settings") {
    content = (
      <SettingsHub
        config={config}
        platform={platform}
        historyCount={history.length}
        onNavigate={go}
      />
    );
  } else if (isSetupPage) {
    let setupContent: React.ReactNode = null;
    if (page === "permissions") {
      setupContent = (
        <Permissions hotkey={config.hotkey} platform={platform} setConfig={setConfig} />
      );
    } else if (page === "account") {
      setupContent = (
        <Account
          style={draftStyle}
          onStyleChange={setDraftStyle}
          apiKey={draftKey}
          onApiKeyChange={setDraftKey}
          hasApiKey={config.hasApiKey}
          keyStorage={config.keyStorage}
          showKey={showKey}
          onToggleShowKey={() => void toggleShowKey()}
          busy={actionBusy}
        />
      );
    } else if (page === "dictionary") {
      setupContent = <Dictionary terms={config.dictionary} onSave={handleSaveDictionary} />;
    } else if (page === "mappings") {
      setupContent = <Mappings mappings={config.mappings} onSave={handleSaveMappings} />;
    }

    const primaryLabel = isOnboarding
      ? page === "mappings"
        ? actionBusy
          ? "Finishing…"
          : "Finish"
        : page === "account" && actionBusy
          ? "Saving…"
          : "Continue"
      : page === "account" && actionBusy
        ? "Saving…"
        : "Done";

    content = (
      <div className="wizard">
        <div className="wizard-body">
          {setupContent}
          {actionError && <p className="wizard-error">{actionError}</p>}
        </div>
        <div className="wizard-foot">
          {isOnboarding ? (
            <div
              className="step-dots"
              role="progressbar"
              aria-valuemin={1}
              aria-valuemax={SETUP_PAGES.length}
              aria-valuenow={setupIndex + 1}
              aria-label={`Step ${setupIndex + 1} of ${SETUP_PAGES.length}`}
            >
              {SETUP_PAGES.map((item, index) => (
                <span
                  key={item}
                  className={`step-dot ${index === setupIndex ? "is-active" : ""}`}
                  title={STEP_TITLES[index]}
                />
              ))}
            </div>
          ) : (
            <span />
          )}
          <div className="wizard-actions">
            {isOnboarding && setupIndex > 0 && (
              <button
                type="button"
                className="btn btn-secondary"
                onClick={handleBack}
                disabled={actionBusy}
              >
                Back
              </button>
            )}
            <button
              type="button"
              className="btn btn-primary"
              onClick={() => void handlePrimary()}
              disabled={actionBusy}
            >
              {primaryLabel}
            </button>
          </div>
        </div>
      </div>
    );
  } else {
    content = null;
  }

  const toastIcon =
    toast?.kind === "error" ? "warning" : toast?.kind === "success" ? "checkCircle" : "info";

  return (
    <div className="app">
      {content}
      {toast && (
        <div className="toast" role="status">
          <Icon name={toastIcon} size={12} />
          <span>
            {toast.kind === "error" && "Error: "}
            {toast.text}
          </span>
        </div>
      )}
    </div>
  );
}
