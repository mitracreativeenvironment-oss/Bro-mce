import { useEffect, useState } from "react";
import { Command, Search, X } from "lucide-react";

export interface CommandItem {
  id: string;
  label: string;
  category: string;
  shortcut?: string;
  action: () => void;
}

interface CommandCenterProps {
  open: boolean;
  onClose: () => void;
  commands: CommandItem[];
}

export function CommandCenter({ open, onClose, commands }: CommandCenterProps) {
  const [query, setQuery] = useState("");

  useEffect(() => {
    if (!open) setQuery("");
  }, [open]);

  if (!open) return null;

  const filtered = commands.filter(
    (c) =>
      c.label.toLowerCase().includes(query.toLowerCase()) ||
      c.category.toLowerCase().includes(query.toLowerCase())
  );

  return (
    <div
      className="fixed inset-0 z-50 flex items-start justify-center bg-black/70 pt-20"
      role="dialog"
      aria-modal="true"
      aria-label="Universal Command Center"
      onClick={onClose}
    >
      <div
        className="w-full max-w-xl overflow-hidden rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center gap-2 border-b border-[var(--rpb-border)] px-3 py-2.5">
          <Search className="h-4 w-4 text-[var(--rpb-fg-muted)]" />
          <input
            autoFocus
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Type a command or search..."
            className="flex-1 bg-transparent text-sm text-[var(--rpb-fg)] outline-none placeholder:text-[var(--rpb-fg-muted)]"
          />
          <button
            type="button"
            onClick={onClose}
            aria-label="Close Command Center"
            className="rounded p-1 text-[var(--rpb-fg-muted)] hover:bg-[var(--rpb-surface-elevated)] hover:text-[var(--rpb-fg)]"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <ul className="max-h-72 overflow-y-auto p-2">
          {filtered.length === 0 ? (
            <li className="px-3 py-6 text-center text-xs text-[var(--rpb-fg-muted)]">
              No matching commands found.
            </li>
          ) : (
            filtered.map((cmd) => (
              <li key={cmd.id}>
                <button
                  type="button"
                  onClick={() => {
                    cmd.action();
                    onClose();
                  }}
                  className="flex w-full items-center justify-between rounded-[var(--rpb-radius-sm)] px-3 py-2 text-left text-xs hover:bg-[var(--rpb-surface-elevated)]"
                >
                  <span className="flex items-center gap-2">
                    <Command className="h-3.5 w-3.5 text-[var(--rpb-accent)]" />
                    <span className="font-medium text-[var(--rpb-fg)]">
                      {cmd.label}
                    </span>
                    <span className="text-[var(--rpb-fg-muted)]">
                      · {cmd.category}
                    </span>
                  </span>
                  {cmd.shortcut && (
                    <kbd className="rounded bg-[var(--rpb-bg)] px-1.5 py-0.5 font-mono text-[10px] text-[var(--rpb-fg-muted)]">
                      {cmd.shortcut}
                    </kbd>
                  )}
                </button>
              </li>
            ))
          )}
        </ul>
      </div>
    </div>
  );
}

