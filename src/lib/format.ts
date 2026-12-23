import type { Style } from "../types";

const MAC_KEY_LABELS: Record<string, string> = {
  Space: "Space",
  Return: "↩",
  Enter: "↩",
  Tab: "⇥",
  Delete: "⌫",
  ForwardDelete: "⌦",
  LeftArrow: "←",
  RightArrow: "→",
  UpArrow: "↑",
  DownArrow: "↓",
  Minus: "-",
  Equal: "=",
  LeftBracket: "[",
  RightBracket: "]",
  Backslash: "\\",
  Semicolon: ";",
  Quote: "'",
  Comma: ",",
  Period: ".",
  Slash: "/",
  Grave: "`",
  PageUp: "⇞",
  PageDown: "⇟",
  Home: "↖",
  End: "↘",
};

const OTHER_KEY_LABELS: Record<string, string> = {
  Space: "Space",
  Return: "Enter",
  Delete: "Backspace",
  ForwardDelete: "Delete",
  LeftArrow: "←",
  RightArrow: "→",
  UpArrow: "↑",
  DownArrow: "↓",
  LeftBracket: "[",
  RightBracket: "]",
  Minus: "-",
  Equal: "=",
  Backslash: "\\",
  Semicolon: ";",
  Quote: "'",
  Comma: ",",
  Period: ".",
  Slash: "/",
  Grave: "`",
};

const SIDE_TOKENS = new Set([
  "CtrlLeft",
  "CtrlRight",
  "OptLeft",
  "OptRight",
  "ShiftLeft",
  "ShiftRight",
  "CmdLeft",
  "CmdRight",
  "Fn",
]);

const MAC_SIDE_LABELS: Record<string, string> = {
  CtrlLeft: "Left ⌃",
  CtrlRight: "Right ⌃",
  OptLeft: "Left ⌥",
  OptRight: "Right ⌥",
  ShiftLeft: "Left ⇧",
  ShiftRight: "Right ⇧",
  CmdLeft: "Left ⌘",
  CmdRight: "Right ⌘",
  Fn: "Fn",
};

const SIDE_TEXT_LABELS: Record<string, string> = {
  CtrlLeft: "Left Control",
  CtrlRight: "Right Control",
  OptLeft: "Left Option",
  OptRight: "Right Option",
  ShiftLeft: "Left Shift",
  ShiftRight: "Right Shift",
  CmdLeft: "Left Command",
  CmdRight: "Right Command",
  Fn: "Fn",
};

const OTHER_SIDE_LABELS: Record<string, string> = {
  CtrlLeft: "Left Ctrl",
  CtrlRight: "Right Ctrl",
  OptLeft: "Left Alt",
  OptRight: "Right Alt",
  ShiftLeft: "Left Shift",
  ShiftRight: "Right Shift",
  CmdLeft: "Left Win",
  CmdRight: "Right Win",
  Fn: "Fn",
};

/** Formats a handy-keys shortcut string for display. */
export function formatHotkey(hotkey: string, platform: string, pretty = true): string {
  const isMac = platform === "macos";
  const tokens = hotkey.split("+").map((token) => token.trim()).filter(Boolean);
  if (!isMac) {
    return tokens
      .map((token) => {
        if (token === "Cmd") return platform === "windows" ? "Win" : "Super";
        if (token === "Opt") return "Alt";
        return OTHER_SIDE_LABELS[token] ?? OTHER_KEY_LABELS[token] ?? token;
      })
      .join(" + ");
  }
  if (!pretty) {
    return tokens.map((token) => SIDE_TEXT_LABELS[token] ?? token).join(" + ");
  }
  if (tokens.some((token) => SIDE_TOKENS.has(token))) {
    return tokens.map((token) => MAC_SIDE_LABELS[token] ?? MAC_KEY_LABELS[token] ?? token).join(" + ");
  }
  const symbols: Record<string, string> = {
    Ctrl: "⌃",
    Opt: "⌥",
    Shift: "⇧",
    Cmd: "⌘",
  };
  return tokens
    .map((token) => symbols[token] ?? MAC_KEY_LABELS[token] ?? token)
    .join("");
}

export function styleLabel(style: string): string {
  switch (style) {
    case "formal":
      return "Formal";
    case "casual":
      return "Casual";
    case "very_casual":
      return "Very casual";
    default:
      return style;
  }
}

export const STYLE_OPTIONS: Array<{ value: Style; label: string; description: string }> = [
  {
    value: "formal",
    label: "Formal",
    description: "Full punctuation and capitalization. Good for email and documents.",
  },
  {
    value: "casual",
    label: "Casual",
    description: "Lighter punctuation and a relaxed tone. Good for chat.",
  },
  {
    value: "very_casual",
    label: "Very casual",
    description: "Minimal punctuation. Good for quick notes and messages.",
  },
];

export function formatRelative(timestamp: number): string {
  const date = new Date(timestamp);
  const now = new Date();
  const diffSeconds = Math.max(0, Math.floor((now.getTime() - timestamp) / 1000));
  if (diffSeconds < 60) return "Just now";
  const diffMinutes = Math.floor(diffSeconds / 60);
  if (diffMinutes < 60) return `${diffMinutes} min ago`;

  const sameDay =
    date.getFullYear() === now.getFullYear() &&
    date.getMonth() === now.getMonth() &&
    date.getDate() === now.getDate();
  if (sameDay) {
    return date.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
  }

  const yesterday = new Date(now);
  yesterday.setDate(now.getDate() - 1);
  const isYesterday =
    date.getFullYear() === yesterday.getFullYear() &&
    date.getMonth() === yesterday.getMonth() &&
    date.getDate() === yesterday.getDate();
  if (isYesterday) {
    return `Yesterday, ${date.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" })}`;
  }

  return date.toLocaleDateString([], { month: "short", day: "numeric" });
}

export function formatDuration(ms: number): string {
  if (ms < 1000) return "<1s";
  const totalSeconds = Math.round(ms / 1000);
  if (totalSeconds < 60) return `${totalSeconds}s`;
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return `${minutes}m ${seconds.toString().padStart(2, "0")}s`;
}
