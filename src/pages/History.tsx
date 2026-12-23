import { useEffect, useRef, useState } from "react";
import { api, errorText } from "../api";
import { formatDuration, formatRelative, styleLabel } from "../lib/format";
import type { HistoryEntry } from "../types";
import {
  Button,
  EmptyCard,
  Icon,
  InlineButton,
  PageHeader,
} from "../components/ui";

interface HistoryProps {
  entries: HistoryEntry[];
  onDelete: (ids: string[]) => Promise<void>;
  onDone: () => void;
  onNotice: (message: string) => void;
}

export default function History({ entries, onDelete, onDone, onNotice }: HistoryProps) {
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const [selecting, setSelecting] = useState(false);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [busy, setBusy] = useState(false);
  const timer = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (timer.current) window.clearTimeout(timer.current);
    };
  }, []);

  const entryIds = new Set(entries.map((entry) => entry.id));
  const visibleSelected = new Set([...selected].filter((id) => entryIds.has(id)));
  const allSelected = entries.length > 0 && visibleSelected.size === entries.length;

  async function copyEntry(entry: HistoryEntry) {
    try {
      await api.copyText(entry.text);
      setCopiedId(entry.id);
      if (timer.current) window.clearTimeout(timer.current);
      timer.current = window.setTimeout(() => setCopiedId(null), 1600);
    } catch (error) {
      onNotice(errorText(error));
    }
  }

  function toggleSelection(id: string) {
    setSelected((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  }

  function endSelecting() {
    setSelecting(false);
    setSelected(new Set());
  }

  async function deleteSelected() {
    const ids = [...visibleSelected];
    if (ids.length === 0) return;
    setBusy(true);
    try {
      await onDelete(ids);
      if (entries.length === ids.length) {
        endSelecting();
      } else {
        setSelected((current) => new Set([...current].filter((id) => !ids.includes(id))));
      }
    } catch (error) {
      onNotice(errorText(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="subpage">
      <PageHeader
        title="History"
        subtitle={
          entries.length === 0
            ? "Nothing here yet."
            : `${entries.length} ${entries.length === 1 ? "dictation" : "dictations"} on this computer.`
        }
      />

      {entries.length === 0 ? (
        <EmptyCard
          icon="clock"
          text="Your finished dictations will show up here so you can copy them again."
        />
      ) : (
        <div className="list-card history-card">
          <ul className="item-list">
            {entries.map((entry) => (
              <li key={entry.id} className="history-item">
                {selecting ? (
                  <button
                    type="button"
                    className="history-select-row"
                    onClick={() => toggleSelection(entry.id)}
                  >
                    <span className="history-check">
                      <Icon
                        name={selected.has(entry.id) ? "checkCircle" : "circle"}
                        size={18}
                      />
                    </span>
                    {rowContent(entry, copiedId, () => void copyEntry(entry), false)}
                  </button>
                ) : (
                  rowContent(entry, copiedId, () => void copyEntry(entry), true)
                )}
              </li>
            ))}
          </ul>
        </div>
      )}

      <div className="footer-row">
        {selecting && (
          <InlineButton
            onClick={() => {
              if (allSelected) setSelected(new Set());
              else setSelected(new Set(entries.map((entry) => entry.id)));
            }}
          >
            {allSelected ? "Deselect All" : "Select All"}
          </InlineButton>
        )}
        <span className="footer-spacer" />
        {selecting ? (
          <>
            <Button
              small
              kind="destructive"
              icon="trash"
              disabled={visibleSelected.size === 0 || busy}
              onClick={() => void deleteSelected()}
            >
              {visibleSelected.size === 0 ? "Delete" : `Delete (${visibleSelected.size})`}
            </Button>
            <Button small kind="secondary" onClick={endSelecting}>
              Done
            </Button>
          </>
        ) : (
          <>
            {entries.length > 0 && (
              <Button
                small
                kind="secondary"
                icon="checkCircle"
                onClick={() => {
                  setSelected(new Set());
                  setSelecting(true);
                }}
              >
                Select
              </Button>
            )}
            <Button small onClick={onDone}>
              Done
            </Button>
          </>
        )}
      </div>
    </div>
  );
}

function rowContent(
  entry: HistoryEntry,
  copiedId: string | null,
  onCopy: () => void,
  showCopy: boolean,
) {
  return (
    <div className="history-copy">
      <div className="history-meta">
        <Icon name="clock" size={10} />
        <span>{formatRelative(entry.createdAt)}</span>
        {entry.appName && <span>in {entry.appName}</span>}
      </div>
      <p className="history-text">{entry.text}</p>
      <div className="history-foot">
        <span className="history-detail">
          {styleLabel(entry.style)} · {formatDuration(entry.durationMs)}
          {!entry.inserted ? " · copied to clipboard" : ""}
        </span>
        {showCopy && (
          <button type="button" className="inline-btn history-copy-btn" onClick={onCopy}>
            <Icon name={copiedId === entry.id ? "check" : "copy"} size={12} />
            {copiedId === entry.id ? "Copied" : "Copy"}
          </button>
        )}
      </div>
    </div>
  );
}
