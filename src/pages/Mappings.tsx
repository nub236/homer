import { useState } from "react";
import { errorText } from "../api";
import type { Mapping } from "../types";
import { Button, EmptyCard, InlineButton, PageHeader } from "../components/ui";

interface MappingsProps {
  mappings: Mapping[];
  onSave: (mappings: Mapping[]) => Promise<void>;
}

const LIMIT = 100;
const MAX_PHRASE = 300;

export default function Mappings({ mappings, onSave }: MappingsProps) {
  const [phrase, setPhrase] = useState("");
  const [replacement, setReplacement] = useState("");
  const [message, setMessage] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function addMapping() {
    const cleanPhrase = phrase.trim();
    const cleanReplacement = replacement.trim();
    if (!cleanPhrase || !cleanReplacement) {
      setMessage("Fill in both fields.");
      return;
    }
    if (cleanPhrase.length > MAX_PHRASE) {
      setMessage(`Keep the spoken phrase to ${MAX_PHRASE} characters or fewer.`);
      return;
    }
    const existingIndex = mappings.findIndex(
      (item) => item.phrase.toLowerCase() === cleanPhrase.toLowerCase(),
    );
    if (existingIndex === -1 && mappings.length >= LIMIT) {
      setMessage(`Mappings can hold up to ${LIMIT} phrases.`);
      return;
    }

    const next =
      existingIndex === -1
        ? [...mappings, { phrase: cleanPhrase, mapping: cleanReplacement }]
        : mappings.map((item, index) =>
            index === existingIndex ? { ...item, mapping: cleanReplacement } : item,
          );

    setBusy(true);
    setMessage(null);
    try {
      await onSave(next);
      setPhrase("");
      setReplacement("");
      if (existingIndex !== -1) setMessage("Updated the existing phrase.");
    } catch (error) {
      setMessage(errorText(error));
    } finally {
      setBusy(false);
    }
  }

  async function removeMapping(index: number) {
    if (busy) return;
    setBusy(true);
    setMessage(null);
    try {
      await onSave(mappings.filter((_, itemIndex) => itemIndex !== index));
    } catch (error) {
      setMessage(errorText(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="page page-fill">
      <PageHeader title="Mappings" subtitle="Say a phrase. Homer writes the text you set." />

      <div className="mapping-form">
        <div className="mapping-fields">
          <label className="field-label" htmlFor="mapping-phrase">
            When I say
          </label>
          <input
            id="mapping-phrase"
            className="input"
            value={phrase}
            onChange={(event) => setPhrase(event.target.value)}
            placeholder="my work address"
            maxLength={MAX_PHRASE}
            disabled={busy}
          />
          <label className="field-label" htmlFor="mapping-replacement">
            Write instead
          </label>
          <input
            id="mapping-replacement"
            className="input"
            value={replacement}
            onChange={(event) => setReplacement(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                event.preventDefault();
                void addMapping();
              }
            }}
            placeholder="1 Main St, Springfield"
            disabled={busy}
          />
        </div>
        <Button
          className="mapping-add"
          disabled={busy || !phrase.trim() || !replacement.trim()}
          onClick={() => void addMapping()}
        >
          Add
        </Button>
      </div>

      {message && <p className="inline-message">{message}</p>}

      {mappings.length === 0 ? (
        <EmptyCard
          icon="arrows"
          text="No mappings yet. Add a shortcut for an address, signature, or any text you say often."
        />
      ) : (
        <div className="list-card">
          <ul className="item-list">
            {mappings.map((item, index) => (
              <li key={`${item.phrase}-${index}`} className="list-item mapping-item">
                <div className="mapping-copy">
                  <span className="mapping-phrase">{item.phrase} →</span>
                  <span className="mapping-value">{item.mapping}</span>
                </div>
                <InlineButton
                  destructive
                  disabled={busy}
                  onClick={() => void removeMapping(index)}
                >
                  Remove
                </InlineButton>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}
