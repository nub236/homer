import { invoke } from "@tauri-apps/api/core";
import type {
  HistoryEntry,
  Mapping,
  PermissionsStatus,
  PublicConfig,
  RuntimeInfo,
  Style,
} from "./types";

export function errorText(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Something went wrong. Try again.";
}

export const api = {
  getConfig: () => invoke<PublicConfig>("get_config"),
  getRuntime: () => invoke<RuntimeInfo>("get_runtime"),
  saveAccount: (apiKey: string | null, style: Style) =>
    invoke<PublicConfig>("save_account", { apiKey, style }),
  getApiKey: () => invoke<string | null>("get_api_key"),
  saveDictionary: (terms: string[]) => invoke<PublicConfig>("save_dictionary", { terms }),
  saveMappings: (mappings: Mapping[]) => invoke<PublicConfig>("save_mappings", { mappings }),
  finishSetup: () => invoke<PublicConfig>("finish_setup"),
  setHotkey: (hotkey: string) => invoke<PublicConfig>("set_hotkey", { hotkey }),
  retryHotkey: () => invoke<PublicConfig>("retry_hotkey"),
  startHotkeyRecording: () => invoke<void>("start_hotkey_recording"),
  cancelHotkeyRecording: () => invoke<void>("cancel_hotkey_recording"),
  getPermissions: () => invoke<PermissionsStatus>("get_permissions"),
  requestMicrophonePermission: () => invoke<string>("request_microphone_permission"),
  requestAccessibilityPermission: () => invoke<string>("request_accessibility_permission"),
  openMicrophoneSettings: () => invoke<void>("open_microphone_settings"),
  getHistory: () => invoke<HistoryEntry[]>("get_history"),
  clearHistory: () => invoke<void>("clear_history"),
  deleteHistory: (ids: string[]) => invoke<HistoryEntry[]>("delete_history", { ids }),
  copyText: (text: string) => invoke<void>("copy_text", { text }),
  toggleDictation: () => invoke<void>("toggle_dictation"),
  hideMainWindow: () => invoke<void>("hide_main_window"),
};
