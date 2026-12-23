export type Style = "formal" | "casual" | "very_casual";

export type Page =
  | "permissions"
  | "account"
  | "dictionary"
  | "mappings"
  | "history"
  | "settings";

export type Phase = "idle" | "connecting" | "listening" | "finishing" | "done" | "error";

export interface Mapping {
  phrase: string;
  mapping: string;
}

export interface PublicConfig {
  onboardingComplete: boolean;
  style: Style;
  hotkey: string;
  dictionary: string[];
  mappings: Mapping[];
  hasApiKey: boolean;
  keyStorage: "keychain" | "file" | "none" | string;
  defaultHotkey: string;
}

export interface RuntimeInfo {
  phase: Phase;
  active: boolean;
  lastError: string | null;
  lastText: string | null;
  hotkeyRegistered: boolean;
  hotkeyError: string | null;
  platform: string;
  textContext: boolean;
}

export interface PhaseEvent {
  phase: Phase;
  sessionId: number;
  text?: string | null;
  inserted?: boolean | null;
  message?: string | null;
}

export interface PermissionsStatus {
  microphone: "granted" | "denied" | "not_determined" | "unknown" | string;
  accessibility: "granted" | "denied" | string;
  textContext: boolean;
  platform: string;
  microphonePromptAvailable: boolean;
  accessibilityPromptAvailable: boolean;
}

export interface HistoryEntry {
  id: string;
  text: string;
  createdAt: number;
  durationMs: number;
  audioDurationMs: number;
  style: Style | string;
  appName: string | null;
  inserted: boolean;
}

export const SETUP_PAGES: Page[] = ["permissions", "account", "dictionary", "mappings"];

export const DEFAULT_HOTKEY = "OptRight";
