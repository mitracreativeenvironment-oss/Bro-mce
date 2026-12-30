import { useEffect, useState } from "react";
import { Cpu, ShieldCheck, Sparkles } from "lucide-react";
import {
  sendIpcRequest,
  type AiRoutePreview,
  type AiStatus,
} from "../types/ipc";

interface AiPanelProps {
  offline: boolean;
  isPrivateSession: boolean;
}

export function AiPanel({ offline, isPrivateSession }: AiPanelProps) {
  const [status, setStatus] = useState<AiStatus>({
    enabled: true,
    models: [],
  });
  const [privacy, setPrivacy] = useState<"normal" | "sensitive">("normal");
  const [userConsented, setUserConsented] = useState(false);
  const [preview, setPreview] = useState<AiRoutePreview | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    void sendIpcRequest<AiStatus>({ command: "ai.status" }).then((resp) => {
      if (resp?.status === "ok" && resp.data) {
        setStatus(resp.data);
      }
    });
  }, []);

  const toggleEnabled = async () => {
    const resp = await sendIpcRequest<AiStatus>({
      command: "ai.set_enabled",
      payload: { enabled: !status.enabled },
    });
    if (resp?.status === "ok" && resp.data) {
      setStatus(resp.data);
      setPreview(null);
      setError(null);
    } else {
      setStatus((prev) => ({ ...prev, enabled: !prev.enabled }));
    }
  };

  const runRoutePreview = async () => {
    setError(null);
    setPreview(null);
    const resp = await sendIpcRequest<AiRoutePreview>({
      command: "ai.route_preview",
      payload: {
        privacy,
        offline,
        is_private_session: isPrivateSession,
        user_consented: userConsented,
      },
    });
    if (!resp) {
      setError("Desktop IPC not available in browser preview.");
      return;
    }
    if (resp.status === "ok" && resp.data) {
      setPreview(resp.data);
    } else {
      setError(resp.error ?? "Routing check failed.");
    }
  };

  return (
    <div className="mx-auto max-w-3xl space-y-6">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h2 className="flex items-center gap-2 text-lg font-semibold">
            <Sparkles className="h-5 w-5 text-[var(--rpb-accent)]" />
            AI Assistant &amp; Model Router
          </h2>
          <p className="mt-1 text-xs text-[var(--rpb-fg-muted)]">
            Privacy-first routing (RB-03): sensitive/offline tasks prefer Local
            Ollama; external APIs require explicit consent.
          </p>
        </div>
        <button
          type="button"
          onClick={() => void toggleEnabled()}
          className={`shrink-0 rounded-[var(--rpb-radius-sm)] border px-3 py-1.5 text-xs font-medium ${
            status.enabled
              ? "border-[var(--rpb-safe)]/50 bg-[var(--rpb-safe)]/15 text-[var(--rpb-safe)]"
              : "border-[var(--rpb-border-strong)] bg-[var(--rpb-surface-elevated)] text-[var(--rpb-fg-muted)]"
          }`}
        >
          {status.enabled ? "AI Enabled" : "AI Off Mode"}
        </button>
      </div>

      {/* Registered Models */}
      <section className="rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] p-4">
        <h3 className="flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-[var(--rpb-fg-muted)]">
          <Cpu className="h-3.5 w-3.5" />
          Registered Model Providers
        </h3>
        {status.models.length === 0 ? (
          <p className="mt-2 text-xs text-[var(--rpb-fg-muted)]">
            No live IPC response yet (desktop shell registers Local Ollama +
            External API adapters).
          </p>
        ) : (
          <div className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-2">
            {status.models.map((m) => (
              <div
                key={m.id}
                className="flex items-center justify-between rounded border border-[var(--rpb-border)] bg-[var(--rpb-bg)] px-3 py-2 text-xs"
              >
                <span className="font-mono">{m.id}</span>
                <span
                  className={`rounded px-1.5 py-0.5 text-[10px] font-semibold ${
                    m.locality === "Local"
                      ? "bg-[var(--rpb-safe)]/20 text-[var(--rpb-safe)]"
                      : "bg-[var(--rpb-warn)]/20 text-[var(--rpb-warn)]"
                  }`}
                >
                  {m.locality}
                </span>
              </div>
            ))}
          </div>
        )}
      </section>

      {/* Routing & Consent Guard Preview */}
      <section className="rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] p-4 text-xs">
        <h3 className="flex items-center gap-2 font-semibold uppercase tracking-wider text-[var(--rpb-fg-muted)]">
          <ShieldCheck className="h-3.5 w-3.5" />
          Consent &amp; Routing Guard Check
        </h3>
        <div className="mt-3 flex flex-wrap items-center gap-4">
          <label className="flex items-center gap-2">
            <span className="text-[var(--rpb-fg-muted)]">Task privacy:</span>
            <select
              value={privacy}
              onChange={(e) =>
                setPrivacy(e.target.value as "normal" | "sensitive")
              }
              className="rounded border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-2 py-1"
            >
              <option value="normal">Normal</option>
              <option value="sensitive">Sensitive</option>
            </select>
          </label>
          <label className="flex items-center gap-2">
            <input
              type="checkbox"
              checked={userConsented}
              onChange={(e) => setUserConsented(e.target.checked)}
            />
            <span>Explicit consent for external context</span>
          </label>
          <button
            type="button"
            onClick={() => void runRoutePreview()}
            className="rounded-[var(--rpb-radius-sm)] bg-[var(--rpb-accent)] px-3 py-1.5 font-medium text-white hover:bg-[var(--rpb-accent-hover)]"
          >
            Test Route
          </button>
        </div>

        {error && (
          <p className="mt-3 text-[var(--rpb-danger)]">{error}</p>
        )}
        {preview && (
          <div className="mt-3 rounded border border-[var(--rpb-border)] bg-[var(--rpb-bg)] p-3">
            <div>
              Selected Model:{" "}
              <span className="font-mono font-medium">
                {preview.selected_model.id}
              </span>{" "}
              ({preview.selected_model.locality})
            </div>
            <div
              className={`mt-1 ${
                preview.consent_allowed
                  ? "text-[var(--rpb-safe)]"
                  : "text-[var(--rpb-warn)]"
              }`}
            >
              {preview.consent_allowed
                ? "Consent check passed."
                : preview.consent_reason ?? "Consent required."}
            </div>
          </div>
        )}
      </section>
    </div>
  );
}
