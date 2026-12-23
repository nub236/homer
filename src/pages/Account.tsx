import { STYLE_OPTIONS } from "../lib/format";
import type { Style } from "../types";
import { Button, PageHeader } from "../components/ui";

interface AccountProps {
  style: Style;
  onStyleChange: (style: Style) => void;
  apiKey: string;
  onApiKeyChange: (value: string) => void;
  hasApiKey: boolean;
  keyStorage: string;
  showKey: boolean;
  onToggleShowKey: () => void;
  busy: boolean;
}

export default function Account({
  style,
  onStyleChange,
  apiKey,
  onApiKeyChange,
  hasApiKey,
  keyStorage,
  showKey,
  onToggleShowKey,
  busy,
}: AccountProps) {
  const placeholder = hasApiKey ? "•••••••••••••••• (saved)" : "sk_...";
  const helpText = hasApiKey
    ? "Key saved privately. Leave blank to keep it."
    : "Create a key in the Speechify developer console.";
  const selected = STYLE_OPTIONS.find((option) => option.value === style);
  void keyStorage;

  return (
    <div className="page page-scroll">
      <PageHeader
        title="Model"
        subtitle="Use your own Speechify API key. Pick how Homer should write."
      />

      <div className="label-row">
        <span className="field-label">API key</span>
        <Button
          small
          kind="secondary"
          disabled={busy}
          icon={showKey ? "eyeOff" : "eye"}
          onClick={onToggleShowKey}
        >
          {showKey ? "Hide" : "Show"}
        </Button>
      </div>
      <input
        id="api-key"
        className="input"
        type={showKey ? "text" : "password"}
        value={apiKey}
        onChange={(event) => onApiKeyChange(event.target.value)}
        placeholder={placeholder}
        autoComplete="off"
        autoCapitalize="off"
        autoCorrect="off"
        spellCheck={false}
        aria-label="API key"
        disabled={busy}
      />
      <p className="field-help">{helpText}</p>

      <span className="field-label style-label">Writing style</span>
      <div className="card style-card">
        <div className="style-options" role="radiogroup" aria-label="Writing style">
          {STYLE_OPTIONS.map((option) => (
            <label key={option.value} className="style-option">
              <input
                type="radio"
                name="writing-style"
                value={option.value}
                checked={style === option.value}
                onChange={() => onStyleChange(option.value)}
                disabled={busy}
              />
              <span>{option.label}</span>
            </label>
          ))}
        </div>
        {selected && <p className="style-detail">{selected.description}</p>}
      </div>
    </div>
  );
}
