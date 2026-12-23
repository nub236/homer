import { useEffect, useState } from "react";
import { api } from "../api";
import { formatHotkey, styleLabel } from "../lib/format";
import type { Page, PermissionsStatus, PublicConfig } from "../types";
import { Icon, PageHeader, RowIcon } from "../components/ui";
import type { IconName } from "../components/ui";

interface SettingsHubProps {
  config: PublicConfig;
  platform: string;
  historyCount: number;
  onNavigate: (page: Page) => void;
}

export default function SettingsHub({
  config,
  platform,
  historyCount,
  onNavigate,
}: SettingsHubProps) {
  const [permissions, setPermissions] = useState<PermissionsStatus | null>(null);

  useEffect(() => {
    let active = true;
    const refresh = () => {
      api
        .getPermissions()
        .then((next) => {
          if (active) setPermissions(next);
        })
        .catch(() => {});
    };
    refresh();
    window.addEventListener("focus", refresh);
    return () => {
      active = false;
      window.removeEventListener("focus", refresh);
    };
  }, []);

  const permissionsAllowed =
    permissions?.microphone === "granted" && permissions?.accessibility === "granted";

  const rows: Array<{ page: Page; icon: IconName; title: string; meta: string }> = [
    {
      page: "permissions",
      icon: permissionsAllowed ? "keyboard" : "hand",
      title: permissionsAllowed ? "Shortcut" : "Permissions",
      meta: formatHotkey(config.hotkey, platform, false),
    },
    {
      page: "account",
      icon: "wand",
      title: "Model",
      meta: styleLabel(config.style),
    },
    {
      page: "dictionary",
      icon: "book",
      title: "Dictionary",
      meta: `${config.dictionary.length} ${config.dictionary.length === 1 ? "term" : "terms"}`,
    },
    {
      page: "mappings",
      icon: "arrows",
      title: "Mappings",
      meta: `${config.mappings.length} ${config.mappings.length === 1 ? "phrase" : "phrases"}`,
    },
    {
      page: "history",
      icon: "clock",
      title: "History",
      meta:
        historyCount === 0
          ? "No dictations yet"
          : `${historyCount} ${historyCount === 1 ? "dictation" : "dictations"}`,
    },
  ];

  return (
    <div className="subpage">
      <PageHeader title="Homer" />
      <div className="hub-list">
        {rows.map((row) => (
          <button
            key={row.page}
            type="button"
            className="hub-row"
            onClick={() => onNavigate(row.page)}
          >
            <RowIcon name={row.icon} />
            <span className="hub-copy">
              <strong>{row.title}</strong>
              <span>{row.meta}</span>
            </span>
            <Icon name="chevronRight" size={13} className="hub-chevron" />
          </button>
        ))}
      </div>
    </div>
  );
}
