import type { ReactNode } from "react";

export type IconName =
  | "mic"
  | "accessibility"
  | "keyboard"
  | "key"
  | "wand"
  | "book"
  | "arrows"
  | "clock"
  | "chevronRight"
  | "chevronLeft"
  | "checkCircle"
  | "xCircle"
  | "questionCircle"
  | "warning"
  | "info"
  | "error"
  | "waveform"
  | "copy"
  | "check"
  | "eye"
  | "eyeOff"
  | "circle"
  | "trash"
  | "hand";

const PATHS: Record<IconName, ReactNode> = {
  mic: (
    <>
      <rect x="9" y="2" width="6" height="11" rx="3" />
      <path d="M5 10a7 7 0 0 0 14 0" />
      <path d="M12 17v5M8 22h8" />
    </>
  ),
  accessibility: (
    <>
      <circle cx="12" cy="4" r="2" />
      <path d="M12 8v7" />
      <path d="M6 9h12" />
      <path d="m9 21 3-6 3 6" />
    </>
  ),
  keyboard: (
    <>
      <rect x="2" y="6" width="20" height="12" rx="2" />
      <path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M8 14h8" />
    </>
  ),
  key: (
    <>
      <path d="m15.5 7.5 2.3 2.3a1 1 0 0 0 1.4 0l2.1-2.1a1 1 0 0 0 0-1.4L19 4" />
      <path d="m21 2-9.6 9.6" />
      <circle cx="7.5" cy="15.5" r="5.5" />
    </>
  ),
  wand: (
    <>
      <path d="m21.64 3.64-1.28-1.28a1.21 1.21 0 0 0-1.72 0L2.36 18.64a1.21 1.21 0 0 0 0 1.72l1.28 1.28a1.2 1.2 0 0 0 1.72 0L21.64 5.36a1.2 1.2 0 0 0 0-1.72Z" />
      <path d="m14 7 3 3" />
      <path d="M5 6v4" />
      <path d="M19 14v4" />
      <path d="M10 2v2" />
      <path d="M7 8H3" />
      <path d="M21 16h-4" />
      <path d="M11 3H9" />
    </>
  ),
  book: (
    <>
      <path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20" />
      <path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z" />
    </>
  ),
  arrows: (
    <>
      <path d="M7 7h13M17 4l3 3-3 3" />
      <path d="M17 17H4M7 14l-3 3 3 3" />
    </>
  ),
  clock: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 7v5l3 2" />
    </>
  ),
  chevronRight: <path d="m9 6 6 6-6 6" />,
  chevronLeft: <path d="m15 6-6 6 6 6" />,
  checkCircle: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="m8.5 12.5 2.5 2.5 4.5-5" />
    </>
  ),
  xCircle: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="m9 9 6 6M15 9l-6 6" />
    </>
  ),
  questionCircle: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M9.5 9a2.5 2.5 0 1 1 3.5 2.3c-.7.4-1 1-1 1.7" />
      <path d="M12 17h.01" />
    </>
  ),
  warning: (
    <>
      <path d="M10.3 4 2 18a2 2 0 0 0 1.7 3h16.6a2 2 0 0 0 1.7-3L13.7 4a2 2 0 0 0-3.4 0z" />
      <path d="M12 9v4M12 17h.01" />
    </>
  ),
  info: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 11v5M12 8h.01" />
    </>
  ),
  error: (
    <>
      <path d="M8 2h8l6 6v8l-6 6H8l-6-6V8z" />
      <path d="m9 9 6 6M15 9l-6 6" />
    </>
  ),
  waveform: <path d="M4 10v4M8 7v10M12 4v16M16 8v8M20 10v4" />,
  copy: (
    <>
      <rect x="9" y="9" width="11" height="11" rx="2" />
      <path d="M5 15V6a2 2 0 0 1 2-2h9" />
    </>
  ),
  check: <path d="m5 12 5 5 9-10" />,
  eye: (
    <>
      <path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z" />
      <circle cx="12" cy="12" r="3" />
    </>
  ),
  eyeOff: (
    <>
      <path d="M3 3l18 18" />
      <path d="M10.6 5.1A10.7 10.7 0 0 1 12 5c6 0 10 7 10 7a17 17 0 0 1-3.2 4M6.5 6.5A17 17 0 0 0 2 12s4 7 10 7a10 10 0 0 0 4-.8" />
      <path d="M9.9 9.9a3 3 0 0 0 4.2 4.2" />
    </>
  ),
  circle: <circle cx="12" cy="12" r="9" />,
  trash: (
    <>
      <path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13" />
      <path d="M10 11v6M14 11v6" />
    </>
  ),
  hand: (
    <>
      <path d="M8 13V5a1.5 1.5 0 0 1 3 0v6" />
      <path d="M11 11V4a1.5 1.5 0 0 1 3 0v7" />
      <path d="M14 11V6a1.5 1.5 0 0 1 3 0v7" />
      <path d="M17 10a1.5 1.5 0 0 1 3 0v5a7 7 0 0 1-7 7h-1a7 7 0 0 1-6-3L4 15a1.5 1.5 0 0 1 2.4-1.8L8 15" />
    </>
  ),
};

export function Icon({
  name,
  size = 16,
  className,
}: {
  name: IconName;
  size?: number;
  className?: string;
}) {
  return (
    <svg
      className={className}
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {PATHS[name]}
    </svg>
  );
}

export function PageHeader({ title, subtitle }: { title: string; subtitle?: string }) {
  return (
    <header className="page-head">
      <h1>{title}</h1>
      {subtitle && <p className="sub">{subtitle}</p>}
    </header>
  );
}

export function RowIcon({ name }: { name: IconName }) {
  return (
    <span className="row-icon">
      <Icon name={name} size={16} />
    </span>
  );
}

export function StatusBadge({ label, icon }: { label: string; icon?: IconName }) {
  if (!label) return null;
  return (
    <span className="badge">
      {icon && <Icon name={icon} size={10} />}
      {label}
    </span>
  );
}

export function Notice({
  text,
  kind,
}: {
  text: string;
  kind: "info" | "warning" | "error" | "success";
}) {
  const icon: IconName =
    kind === "warning"
      ? "warning"
      : kind === "error"
        ? "error"
        : kind === "success"
          ? "checkCircle"
          : "info";
  return (
    <div className="notice">
      <Icon name={icon} size={13} className="notice-icon" />
      <span>{text}</span>
    </div>
  );
}

export function EmptyCard({ icon, text }: { icon: IconName; text: string }) {
  return (
    <div className="empty-card">
      <Icon name={icon} size={26} className="empty-icon" />
      <p>{text}</p>
    </div>
  );
}

export function Button({
  children,
  onClick,
  kind = "primary",
  small = false,
  disabled = false,
  type = "button",
  icon,
  className = "",
}: {
  children: ReactNode;
  onClick?: () => void;
  kind?: "primary" | "secondary" | "destructive";
  small?: boolean;
  disabled?: boolean;
  type?: "button" | "submit";
  icon?: IconName;
  className?: string;
}) {
  return (
    <button
      type={type}
      className={`btn btn-${kind} ${small ? "btn-small" : ""} ${className}`}
      onClick={onClick}
      disabled={disabled}
    >
      {icon && <Icon name={icon} size={small ? 12 : 14} />}
      {children}
    </button>
  );
}

export function InlineButton({
  children,
  onClick,
  destructive = false,
  disabled = false,
}: {
  children: ReactNode;
  onClick?: () => void;
  destructive?: boolean;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      className={`inline-btn ${destructive ? "is-destructive" : ""}`}
      onClick={onClick}
      disabled={disabled}
    >
      {children}
    </button>
  );
}
