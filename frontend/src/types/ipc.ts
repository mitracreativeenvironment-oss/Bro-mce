export type IpcCommand =
  | {
      command: "browser.navigate";
      payload: { tab_id: number; url: string; profile_id: string };
    }
  | {
      command: "browser.new_tab";
      payload: { url?: string; profile_id: string };
    }
  | { command: "browser.close_tab"; payload: { tab_id: number } }
  | { command: "browser.reload"; payload: { tab_id: number } }
  | { command: "browser.go_back"; payload: { tab_id: number } }
  | { command: "browser.go_forward"; payload: { tab_id: number } }
  | { command: "browser.switch_tab"; payload: { tab_id: number } }
  | { command: "ui.set_overlay"; payload: { open: boolean } }
  | {
      command: "storage.add_bookmark";
      payload: { profile_id: string; title: string; url: string };
    }
  | { command: "storage.list_bookmarks"; payload: { profile_id: string } }
  | { command: "storage.list_history"; payload: { profile_id: string } }
  | { command: "security.scan_passive"; payload: { url: string } }
  | { command: "security.vault_status" }
  | {
      command: "security.vault_unlock";
      payload: { master_password: string };
    }
  | { command: "security.vault_lock" }
  | { command: "security.vault_list" }
  | {
      command: "security.vault_add";
      payload: {
        id: string;
        label: string;
        username?: string;
        secret: string;
        master_password: string;
      };
    }
  | { command: "downloads.list" }
  | {
      command: "downloads.enqueue";
      payload: { url: string; filename: string };
    }
  | { command: "workspace.list_notes"; payload: { profile_id: string } }
  | {
      command: "workspace.add_note";
      payload: { profile_id: string; title: string; body: string };
    }
  | {
      command: "workspace.delete_note";
      payload: { profile_id: string; id: number };
    }
  | { command: "workspace.list_tasks"; payload: { profile_id: string } }
  | {
      command: "workspace.add_task";
      payload: { profile_id: string; title: string };
    }
  | {
      command: "workspace.toggle_task";
      payload: { profile_id: string; id: number; completed: boolean };
    }
  | {
      command: "workspace.delete_task";
      payload: { profile_id: string; id: number };
    }
  | { command: "ai.status" }
  | { command: "ai.set_enabled"; payload: { enabled: boolean } }
  | {
      command: "ai.route_preview";
      payload: {
        privacy: "normal" | "sensitive";
        offline: boolean;
        is_private_session: boolean;
        user_consented: boolean;
      };
    }
  | { command: "system.runtime_info" }
  | { command: "system.ping" };

export interface IpcResponse<T = unknown> {
  request_id: string;
  status: "ok" | "error";
  data?: T;
  error?: string;
}

export interface BookmarkRecord {
  id: number;
  profile_id: string;
  title: string;
  url: string;
}

export interface HistoryRecord {
  id: number;
  profile_id: string;
  url: string;
  title: string;
  visit_count: number;
}

export interface NoteRecord {
  id: number;
  profile_id: string;
  title: string;
  body: string;
  updated_at: string;
}

export interface TaskRecord {
  id: number;
  profile_id: string;
  title: string;
  completed: boolean;
  updated_at: string;
}

export interface DownloadItem {
  id: number;
  url: string;
  destination: string;
  status: string | { Failed: string };
}

export interface ScanFinding {
  module_id: string;
  title: string;
  severity: string;
  confidence: string;
  evidence: string;
  remediation: string;
}

export interface PassiveScanResponse {
  host: string;
  is_tracker: boolean;
  note: string;
  report: {
    target: string;
    status: "SafeNoKnownThreats" | "Suspicious" | "Dangerous" | "Unknown";
    findings: ScanFinding[];
  };
}

export interface VaultStatus {
  exists: boolean;
  unlocked: boolean;
  entry_count: number;
}

export interface VaultEntryMeta {
  id: string;
  label: string;
  username?: string | null;
}

export interface AiModelDescriptor {
  id: string;
  provider: string;
  locality: "Local" | "External";
}

export interface AiStatus {
  enabled: boolean;
  models: AiModelDescriptor[];
}

export interface AiRoutePreview {
  selected_model: AiModelDescriptor;
  consent_allowed: boolean;
  consent_reason?: string | null;
}

export interface RuntimeInfo {
  app_version: string;
  storage_mode: string;
  data_dir: string;
  engine: string;
  webview2_runtime: "Evergreen" | "FixedVersion";
  fixed_runtime_path?: string | null;
}

export interface BrowserTab {
  id: number;
  title: string;
  url: string;
  profileId: string;
  pinned?: boolean;
  suspended?: boolean;
  group?: string;
}

export interface BrowserProfile {
  id: string;
  name: string;
  isPrivate?: boolean;
}

declare global {
  interface Window {
    ipc?: {
      postMessage: (message: string) => void;
    };
    __rpbOnIpcResponse?: (resp: IpcResponse) => void;
  }
}

type PendingResolver = {
  resolve: (resp: IpcResponse) => void;
  timer: ReturnType<typeof setTimeout>;
};

const pending = new Map<string, PendingResolver>();

function ensureResponseListener() {
  if (!window.__rpbOnIpcResponse) {
    window.__rpbOnIpcResponse = (resp: IpcResponse) => {
      const entry = pending.get(resp.request_id);
      if (entry) {
        clearTimeout(entry.timer);
        pending.delete(resp.request_id);
        entry.resolve(resp);
      }
    };
  }
}

function nextRequestId(): string {
  return `req-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
}

export function sendIpc(cmd: IpcCommand): string {
  const requestId = nextRequestId();
  const envelope = JSON.stringify({ request_id: requestId, ...cmd });
  if (window.ipc?.postMessage) {
    window.ipc.postMessage(envelope);
  }
  return requestId;
}

export function sendIpcRequest<T = unknown>(
  cmd: IpcCommand,
  timeoutMs = 5000
): Promise<IpcResponse<T> | null> {
  if (!window.ipc?.postMessage) {
    return Promise.resolve(null);
  }
  ensureResponseListener();
  const requestId = nextRequestId();
  const envelope = JSON.stringify({ request_id: requestId, ...cmd });

  return new Promise((resolve) => {
    const timer = setTimeout(() => {
      pending.delete(requestId);
      resolve({ request_id: requestId, status: "error", error: "IPC timeout" });
    }, timeoutMs);
    pending.set(requestId, {
      resolve: (resp) => resolve(resp as IpcResponse<T>),
      timer,
    });
    window.ipc!.postMessage(envelope);
  });
}

