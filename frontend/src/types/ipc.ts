export type IpcCommand =
  | { command: "browser.navigate"; payload: { tab_id: number; url: string } }
  | { command: "browser.new_tab"; payload: { url?: string } }
  | { command: "browser.close_tab"; payload: { tab_id: number } }
  | { command: "browser.reload"; payload: { tab_id: number } }
  | { command: "browser.switch_tab"; payload: { tab_id: number } }
  | { command: "ui.set_overlay"; payload: { open: boolean } }
  | {
      command: "storage.add_bookmark";
      payload: { profile_id: string; title: string; url: string };
    }
  | { command: "storage.list_bookmarks"; payload: { profile_id: string } }
  | { command: "system.ping" };

export interface BrowserTab {
  id: number;
  title: string;
  url: string;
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
  }
}

export function sendIpc(cmd: IpcCommand): string {
  const requestId = `req-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
  const envelope = JSON.stringify({ request_id: requestId, ...cmd });
  if (window.ipc?.postMessage) {
    window.ipc.postMessage(envelope);
  }
  return requestId;
}

