import { useState } from "react";
import { errorText } from "../api";
import { Button, EmptyCard, InlineButton, PageHeader } from "../components/ui";

interface DictionaryProps {
  terms: string[];
  onSave: (terms: string[]) => Promise<void>;
}

const LIMIT = 200;
const MAX_CHARS = 80;

export default function Dictionary({ terms, onSave }: DictionaryProps) {
  const [value, setValue] = useState("");
  const [message, setMessage] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function addTerm() {
    const term = value.trim();
    if (!term) return;
    if (terms.some((existing) => existing.toLowerCase() === term.toLowerCase())) {
      setMessage("That term is already in your dictionary.");
      return;
    }
    if (term.length > MAX_CHARS) {
      setMessage(`Keep each term to ${MAX_CHARS} characters or fewer.`);
      return;
    }
    if (terms.length >= LIMIT) {
      setMessage(`The dictionary can hold up to ${LIMIT} terms.`);
      return;
    }
    setBusy(true);
    setMessage(null);
    try {
      await onSave([...terms, term]);
      setValue("");
    } catch (error) {
      setMessage(errorText(error));
    } finally {
      setBusy(false);
    }
  }

  async function removeTerm(term: string) {
    if (busy) return;
    setBusy(true);
    setMessage(null);
    try {
      await onSave(terms.filter((existing) => existing !== term));
    } catch (error) {
      setMessage(errorText(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="page page-fill">
      <PageHeader
        title="Dictionary"
        subtitle="Names and terms Homer should spell exactly as you write them."
      />

      <div className="add-row">
        <input
          className="input"
          value={value}
          onChange={(event) => setValue(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              void addTerm();
            }
          }}
          placeholder="Add a name or term"
          maxLength={MAX_CHARS + 20}
          disabled={busy || terms.length >= LIMIT}
          aria-label="New dictionary term"
        />
        <Button
          disabled={busy || !value.trim() || terms.length >= LIMIT}
          onClick={() => void addTerm()}
        >
          Add
        </Button>
      </div>

      {message && <p className="inline-message">{message}</p>}

      {terms.length === 0 ? (
        <EmptyCard
          icon="book"
          text={`No terms yet. Add names, products, or jargon. Up to ${LIMIT} terms.`}
        />
      ) : (
        <div className="list-card">
          <ul className="item-list">
            {terms.map((term) => (
              <li key={term} className="list-item">
                <span className="item-text">{term}</span>
                <InlineButton
                  destructive
                  disabled={busy}
                  onClick={() => void removeTerm(term)}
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
