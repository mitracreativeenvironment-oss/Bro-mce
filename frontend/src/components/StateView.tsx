import { AlertTriangle, Inbox, Loader2, WifiOff } from "lucide-react";

export type ModuleViewState = "loading" | "empty" | "error" | "offline";

interface StateViewProps {
  state: ModuleViewState;
  title: string;
  description: string;
  actionLabel?: string;
  onAction?: () => void;
}

/**
 * Mandatory 4-state UI component per RPB-DOC-05 §19 (Loading, Empty, Error, Offline).
 */
export function StateView({
  state,
  title,
  description,
  actionLabel,
  onAction,
}: StateViewProps) {
  const icon =
    state === "loading" ? (
      <Loader2 className="h-6 w-6 animate-spin text-[var(--rpb-accent)]" />
    ) : state === "empty" ? (
      <Inbox className="h-6 w-6 text-[var(--rpb-fg-muted)]" />
    ) : state === "offline" ? (
      <WifiOff className="h-6 w-6 text-[var(--rpb-warn)]" />
    ) : (
      <AlertTriangle className="h-6 w-6 text-[var(--rpb-danger)]" />
    );

  return (
    <div
      role="status"
      className="flex flex-col items-center justify-center rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] p-8 text-center"
    >
      <div className="mb-3 rounded-full bg-[var(--rpb-surface-elevated)] p-3">
        {icon}
      </div>
      <h3 className="text-sm font-semibold text-[var(--rpb-fg)]">{title}</h3>
      <p className="mt-1 max-w-md text-xs text-[var(--rpb-fg-muted)]">
        {description}
      </p>
      {actionLabel && onAction && (
        <button
          type="button"
          onClick={onAction}
          className="mt-4 rounded-[var(--rpb-radius-sm)] bg-[var(--rpb-accent)] px-3 py-1.5 text-xs font-medium text-white hover:bg-[var(--rpb-accent-hover)]"
        >
          {actionLabel}
        </button>
      )}
    </div>
  );
}

