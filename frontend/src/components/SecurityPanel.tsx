import { useEffect, useState } from "react";
import { KeyRound, Lock, Shield, ShieldAlert, Unlock } from "lucide-react";
import {
  sendIpcRequest,
  type PassiveScanResponse,
  type VaultEntryMeta,
  type VaultStatus,
} from "../types/ipc";

interface SecurityPanelProps {
  currentUrl: string;
}

export function SecurityPanel({ currentUrl }: SecurityPanelProps) {
  const [scanUrl, setScanUrl] = useState(
    currentUrl.startsWith("http") ? currentUrl : "https://example.com"
  );
  const [scanResult, setScanResult] = useState<PassiveScanResponse | null>(null);
  const [scanError, setScanError] = useState<string | null>(null);

  const [vaultStatus, setVaultStatus] = useState<VaultStatus>({
    exists: false,
    unlocked: false,
    entry_count: 0,
  });
  const [entries, setEntries] = useState<VaultEntryMeta[]>([]);
  const [masterPassword, setMasterPassword] = useState("");
  const [entryId, setEntryId] = useState("");
  const [entryLabel, setEntryLabel] = useState("");
  const [entryUser, setEntryUser] = useState("");
  const [entrySecret, setEntrySecret] = useState("");
  const [vaultMsg, setVaultMsg] = useState<string | null>(null);

  const refreshVault = async () => {
    const statusResp = await sendIpcRequest<VaultStatus>({
      command: "security.vault_status",
    });
    if (statusResp?.status === "ok" && statusResp.data) {
      setVaultStatus(statusResp.data);
      if (statusResp.data.unlocked) {
        const listResp = await sendIpcRequest<VaultEntryMeta[]>({
          command: "security.vault_list",
        });
        if (listResp?.status === "ok" && Array.isArray(listResp.data)) {
          setEntries(listResp.data);
        }
      } else {
        setEntries([]);
      }
    }
  };

  useEffect(() => {
    void refreshVault();
  }, []);

  const runScan = async (e: React.FormEvent) => {
    e.preventDefault();
    setScanError(null);
    const resp = await sendIpcRequest<PassiveScanResponse>({
      command: "security.scan_passive",
      payload: { url: scanUrl.trim() },
    });
    if (!resp) {
      setScanError("Desktop IPC not available in browser preview.");
      return;
    }
    if (resp.status === "ok" && resp.data) {
      setScanResult(resp.data);
    } else {
      setScanError(resp.error ?? "Passive scan failed.");
    }
  };

  const handleUnlock = async (e: React.FormEvent) => {
    e.preventDefault();
    setVaultMsg(null);
    const resp = await sendIpcRequest<VaultStatus>({
      command: "security.vault_unlock",
      payload: { master_password: masterPassword },
    });
    if (!resp) {
      setVaultMsg("Desktop IPC not available in browser preview.");
      return;
    }
    if (resp.status === "ok" && resp.data) {
      setVaultStatus(resp.data);
      setVaultMsg("Vault unlocked in memory.");
      await refreshVault();
    } else {
      setVaultMsg(resp.error ?? "Failed to unlock vault.");
    }
  };

  const handleLock = async () => {
    await sendIpcRequest({ command: "security.vault_lock" });
    setVaultStatus((prev) => ({ ...prev, unlocked: false }));
    setEntries([]);
    setEntrySecret("");
    setMasterPassword("");
    setVaultMsg("Vault locked and cleared from memory.");
  };

  const handleAddEntry = async (e: React.FormEvent) => {
    e.preventDefault();
    setVaultMsg(null);
    const resp = await sendIpcRequest<VaultStatus>({
      command: "security.vault_add",
      payload: {
        id: entryId.trim(),
        label: entryLabel.trim(),
        username: entryUser.trim() || undefined,
        secret: entrySecret,
        master_password: masterPassword,
      },
    });
    if (resp?.status === "ok" && resp.data) {
      setVaultStatus(resp.data);
      setEntryId("");
      setEntryLabel("");
      setEntryUser("");
      setEntrySecret("");
      setVaultMsg("Encrypted entry saved to vault.rpbvault.");
      await refreshVault();
    } else {
      setVaultMsg(resp?.error ?? "Failed to save entry.");
    }
  };

  return (
    <div className="mx-auto max-w-4xl space-y-6">
      <div>
        <h2 className="flex items-center gap-2 text-lg font-semibold">
          <Shield className="h-5 w-5 text-[var(--rpb-safe)]" />
          Security Center
        </h2>
        <p className="mt-1 text-xs text-[var(--rpb-fg-muted)]">
          Passive scanner (RB-07), Portable Vault (vault.rpbvault), and VPN
          status (RB-06). Active testing remains locked by ScopeGuard.
        </p>
      </div>

      {/* Passive Website Scanner */}
      <section className="rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] p-4">
        <h3 className="text-xs font-semibold uppercase tracking-wider text-[var(--rpb-fg-muted)]">
          Passive Website Check (Non-invasive)
        </h3>
        <form onSubmit={(e) => void runScan(e)} className="mt-3 flex gap-2">
          <input
            type="text"
            value={scanUrl}
            onChange={(e) => setScanUrl(e.target.value)}
            placeholder="https://example.com"
            className="flex-1 rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-3 py-1.5 text-xs outline-none"
          />
          <button
            type="submit"
            className="rounded-[var(--rpb-radius-sm)] bg-[var(--rpb-accent)] px-3 py-1.5 text-xs font-medium text-white hover:bg-[var(--rpb-accent-hover)]"
          >
            Run Check
          </button>
        </form>
        {scanError && (
          <p className="mt-2 text-xs text-[var(--rpb-danger)]">{scanError}</p>
        )}
        {scanResult && (
          <div className="mt-4 space-y-2 text-xs">
            <div className="flex flex-wrap items-center gap-3">
              <span className="font-mono text-[var(--rpb-fg-muted)]">
                Host: {scanResult.host}
              </span>
              <span
                className={`rounded px-2 py-0.5 text-[10px] font-semibold ${
                  scanResult.report.status === "SafeNoKnownThreats"
                    ? "bg-[var(--rpb-safe)]/20 text-[var(--rpb-safe)]"
                    : scanResult.report.status === "Suspicious" ||
                        scanResult.report.status === "Unknown"
                      ? "bg-[var(--rpb-warn)]/20 text-[var(--rpb-warn)]"
                      : "bg-[var(--rpb-danger)]/20 text-[var(--rpb-danger)]"
                }`}
              >
                {scanResult.report.status}
              </span>
              {scanResult.is_tracker && (
                <span className="rounded bg-[var(--rpb-danger)]/20 px-2 py-0.5 text-[10px] font-semibold text-[var(--rpb-danger)]">
                  Known Tracker Domain
                </span>
              )}
            </div>
            <p className="text-[11px] text-[var(--rpb-fg-muted)]">
              {scanResult.note}
            </p>
            {scanResult.report.findings.length > 0 && (
              <ul className="space-y-1.5 pt-1">
                {scanResult.report.findings.map((f, i) => (
                  <li
                    key={`${f.module_id}-${i}`}
                    className="rounded border border-[var(--rpb-border)] bg-[var(--rpb-bg)] p-2.5"
                  >
                    <div className="flex items-center justify-between font-medium">
                      <span>
                        {f.module_id}: {f.title}
                      </span>
                      <span className="text-[10px] text-[var(--rpb-warn)]">
                        {f.severity} · {f.confidence}
                      </span>
                    </div>
                    <div className="mt-1 text-[11px] text-[var(--rpb-fg-muted)]">
                      {f.remediation}
                    </div>
                  </li>
                ))}
              </ul>
            )}
          </div>
        )}
      </section>

      {/* Portable Password Vault */}
      <section className="rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] p-4">
        <div className="flex items-center justify-between">
          <h3 className="flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-[var(--rpb-fg-muted)]">
            <KeyRound className="h-3.5 w-3.5" />
            Portable Vault (Argon2id + XChaCha20-Poly1305)
          </h3>
          <span className="flex items-center gap-1 text-[11px]">
            {vaultStatus.unlocked ? (
              <>
                <Unlock className="h-3 w-3 text-[var(--rpb-safe)]" />
                <span className="text-[var(--rpb-safe)]">
                  Unlocked ({vaultStatus.entry_count})
                </span>
              </>
            ) : (
              <>
                <Lock className="h-3 w-3 text-[var(--rpb-warn)]" />
                <span className="text-[var(--rpb-warn)]">Locked</span>
              </>
            )}
          </span>
        </div>

        <form onSubmit={(e) => void handleUnlock(e)} className="mt-3 flex gap-2">
          <input
            type="password"
            value={masterPassword}
            onChange={(e) => setMasterPassword(e.target.value)}
            placeholder="Master Password"
            className="flex-1 rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-3 py-1.5 text-xs outline-none"
          />
          {!vaultStatus.unlocked ? (
            <button
              type="submit"
              className="rounded-[var(--rpb-radius-sm)] bg-[var(--rpb-accent)] px-3 py-1.5 text-xs font-medium text-white hover:bg-[var(--rpb-accent-hover)]"
            >
              {vaultStatus.exists ? "Unlock Vault" : "Initialize Vault"}
            </button>
          ) : (
            <button
              type="button"
              onClick={() => void handleLock()}
              className="rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface-elevated)] px-3 py-1.5 text-xs"
            >
              Lock
            </button>
          )}
        </form>

        {vaultMsg && (
          <p className="mt-2 text-xs text-[var(--rpb-fg-muted)]">{vaultMsg}</p>
        )}

        {vaultStatus.unlocked && (
          <div className="mt-4 space-y-4">
            <form
              onSubmit={(e) => void handleAddEntry(e)}
              className="grid grid-cols-1 gap-2 sm:grid-cols-2"
            >
              <input
                type="text"
                value={entryId}
                onChange={(e) => setEntryId(e.target.value)}
                placeholder="ID (e.g. openai)"
                className="rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-3 py-1.5 text-xs outline-none"
              />
              <input
                type="text"
                value={entryLabel}
                onChange={(e) => setEntryLabel(e.target.value)}
                placeholder="Label (e.g. OpenAI API)"
                className="rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-3 py-1.5 text-xs outline-none"
              />
              <input
                type="text"
                value={entryUser}
                onChange={(e) => setEntryUser(e.target.value)}
                placeholder="Username (optional)"
                className="rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-3 py-1.5 text-xs outline-none"
              />
              <input
                type="password"
                value={entrySecret}
                onChange={(e) => setEntrySecret(e.target.value)}
                placeholder="Secret / API key"
                className="rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-3 py-1.5 text-xs outline-none"
              />
              <button
                type="submit"
                className="rounded-[var(--rpb-radius-sm)] bg-[var(--rpb-accent)] px-3 py-1.5 text-xs font-medium text-white hover:bg-[var(--rpb-accent-hover)] sm:col-span-2"
              >
                Encrypt &amp; Save Entry
              </button>
            </form>

            {entries.length > 0 && (
              <div className="space-y-1.5">
                <div className="text-[11px] font-medium text-[var(--rpb-fg-muted)]">
                  Stored Entries (secrets never exposed in list IPC)
                </div>
                {entries.map((entry) => (
                  <div
                    key={entry.id}
                    className="flex items-center justify-between rounded border border-[var(--rpb-border)] bg-[var(--rpb-bg)] px-3 py-2 text-xs"
                  >
                    <span className="font-medium">{entry.label}</span>
                    <span className="font-mono text-[10px] text-[var(--rpb-fg-muted)]">
                      {entry.id}
                      {entry.username ? ` · ${entry.username}` : ""}
                    </span>
                  </div>
                ))}
              </div>
            )}
          </div>
        )}
      </section>

      {/* Browser-Only VPN Status */}
      <section className="rounded-[var(--rpb-radius-md)] border border-[var(--rpb-warn)]/40 bg-[var(--rpb-surface)] p-4 text-xs">
        <div className="flex items-center gap-2 font-medium text-[var(--rpb-warn)]">
          <ShieldAlert className="h-4 w-4" />
          Browser-Only VPN — Pending PoC-07 (Fail-Closed State Machine Ready)
        </div>
        <p className="mt-1 text-[var(--rpb-fg-muted)]">
          Live encrypted tunnel routing and DNS/WebRTC/IPv6/QUIC leak checks
          require PoC-07 validation before activation. Browser-Only VPN is never
          represented as system-wide OS VPN protection.
        </p>
      </section>
    </div>
  );
}
