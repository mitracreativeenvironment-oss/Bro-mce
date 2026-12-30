import { afterEach, describe, expect, it, vi } from "vitest";
import { sendIpc, sendIpcRequest, type IpcResponse } from "./ipc";

function installMockWindow() {
  const posted: string[] = [];
  const win: {
    ipc?: { postMessage: (message: string) => void };
    __rpbOnIpcResponse?: (resp: IpcResponse) => void;
  } = {
    ipc: {
      postMessage: (msg: string) => {
        posted.push(msg);
      },
    },
  };
  vi.stubGlobal("window", win);
  return { win, posted };
}

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe("IPC client helpers", () => {
  it("sendIpc wraps command with request_id and posts JSON", () => {
    const { posted } = installMockWindow();
    const reqId = sendIpc({
      command: "browser.navigate",
      payload: { tab_id: 1, url: "https://example.com", profile_id: "work" },
    });

    expect(reqId).toMatch(/^req-/);
    expect(posted).toHaveLength(1);
    const parsed = JSON.parse(posted[0]);
    expect(parsed.request_id).toBe(reqId);
    expect(parsed.command).toBe("browser.navigate");
    expect(parsed.payload.profile_id).toBe("work");
  });

  it("sendIpcRequest returns null when desktop IPC is unavailable", async () => {
    vi.stubGlobal("window", {});
    const resp = await sendIpcRequest({ command: "system.ping" });
    expect(resp).toBeNull();
  });

  it("sendIpcRequest resolves correlated response by request_id", async () => {
    const { win, posted } = installMockWindow();
    const promise = sendIpcRequest<{ tab_id: number }>({
      command: "browser.new_tab",
      payload: { url: "https://example.com", profile_id: "default" },
    });

    expect(posted).toHaveLength(1);
    const sent = JSON.parse(posted[0]);

    win.__rpbOnIpcResponse?.({
      request_id: "unrelated-req",
      status: "error",
      error: "wrong",
    });
    win.__rpbOnIpcResponse?.({
      request_id: sent.request_id,
      status: "ok",
      data: { tab_id: 7 },
    });

    const resp = await promise;
    expect(resp?.status).toBe("ok");
    expect(resp?.data?.tab_id).toBe(7);
  });

  it("sendIpcRequest times out cleanly when no response arrives", async () => {
    vi.useFakeTimers();
    installMockWindow();
    const promise = sendIpcRequest({ command: "system.ping" }, 100);
    vi.advanceTimersByTime(100);
    const resp = await promise;
    expect(resp?.status).toBe("error");
    expect(resp?.error).toBe("IPC timeout");
  });
});
