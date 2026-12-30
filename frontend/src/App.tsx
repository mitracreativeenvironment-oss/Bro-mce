import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  ArrowLeft,
  ArrowRight,
  Bookmark,
  Command,
  Compass,
  Download,
  Globe,
  History,
  Home,
  Lock,
  PanelLeftClose,
  PanelLeftOpen,
  Plus,
  RotateCw,
  Settings,
  Shield,
  Sparkles,
  StickyNote,
  User,
  Wifi,
  WifiOff,
  X,
} from "lucide-react";
import { AiPanel } from "./components/AiPanel";
import { CommandCenter, type CommandItem } from "./components/CommandCenter";
import { SecurityPanel } from "./components/SecurityPanel";
import { StateView } from "./components/StateView";
import { WorkspacePanel } from "./components/WorkspacePanel";
import {
  KEYBOARD_SHORTCUTS,
  THEME_OPTIONS,
  applyPreferences,
  loadPreferences,
  savePreferences,
  type DensityMode,
  type ThemeId,
  type UiPreferences,
} from "./lib/preferences";
import {
  sendIpc,
  sendIpcRequest,
  type BookmarkRecord,
  type BrowserProfile,
  type BrowserTab,
  type DownloadItem,
  type HistoryRecord,
  type RuntimeInfo,
} from "./types/ipc";

type Section =
  | "dashboard"
  | "workspace"
  | "bookmarks"
  | "history"
  | "downloads"
  | "security"
  | "ai"
  | "settings";

const PROFILES: BrowserProfile[] = [
  { id: "default", name: "Default" },
  { id: "work", name: "Work" },
  { id: "private", name: "Private Session", isPrivate: true },
];

const QUICK_ACCESS = [
  { title: "Example", url: "https://example.com" },
  { title: "Rust Lang", url: "https://www.rust-lang.org" },
  { title: "MDN Web Docs", url: "https://developer.mozilla.org" },
  { title: "OWASP", url: "https://owasp.org" },
];

export function App() {
  const [tabs, setTabs] = useState<BrowserTab[]>([
    {
      id: 1,
      title: "Smart Dashboard",
      url: "rpb://dashboard",
      profileId: "default",
      pinned: true,
    },
  ]);
  const [activeTabId, setActiveTabId] = useState<number>(1);
  const [omnibox, setOmnibox] = useState("rpb://dashboard");
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const [section, setSection] = useState<Section>("dashboard");
  const [profileId, setProfileId] = useState("default");
  const [commandOpen, setCommandOpen] = useState(false);
  const [offline, setOffline] = useState(!navigator.onLine);
  const [bookmarks, setBookmarks] = useState<BookmarkRecord[]>([]);
  const [history, setHistory] = useState<HistoryRecord[]>([]);
  const [downloads, setDownloads] = useState<DownloadItem[]>([]);
  const [dlUrl, setDlUrl] = useState("");
  const [dlName, setDlName] = useState("");
  const [dlError, setDlError] = useState<string | null>(null);
  const [runtimeInfo, setRuntimeInfo] = useState<RuntimeInfo | null>(null);
  const [prefs, setPrefs] = useState<UiPreferences>(() => loadPreferences());
  const omniboxRef = useRef<HTMLInputElement | null>(null);
  const localTabCounter = useRef(2);

  useEffect(() => {
    applyPreferences(prefs);
    savePreferences(prefs);
  }, [prefs]);

  const activeProfile =
    PROFILES.find((p) => p.id === profileId) ?? PROFILES[0];

  const loadBookmarks = useCallback(async (pid: string) => {
    const resp = await sendIpcRequest<BookmarkRecord[]>({
      command: "storage.list_bookmarks",
      payload: { profile_id: pid },
    });
    if (resp?.status === "ok" && Array.isArray(resp.data)) {
      setBookmarks(resp.data);
    }
  }, []);

  const loadHistory = useCallback(async (pid: string) => {
    if (pid === "private") {
      setHistory([]);
      return;
    }
    const resp = await sendIpcRequest<HistoryRecord[]>({
      command: "storage.list_history",
      payload: { profile_id: pid },
    });
    if (resp?.status === "ok" && Array.isArray(resp.data)) {
      setHistory(resp.data);
    }
  }, []);

  const loadDownloads = useCallback(async () => {
    const resp = await sendIpcRequest<DownloadItem[]>({
      command: "downloads.list",
    });
    if (resp?.status === "ok" && Array.isArray(resp.data)) {
      setDownloads(resp.data);
    }
  }, []);

  useEffect(() => {
    if (section === "bookmarks") {
      void loadBookmarks(profileId);
    } else if (section === "history") {
      void loadHistory(profileId);
    } else if (section === "downloads") {
      void loadDownloads();
    } else if (section === "settings") {
      void sendIpcRequest<RuntimeInfo>({ command: "system.runtime_info" }).then(
        (resp) => {
          if (resp?.status === "ok" && resp.data) {
            setRuntimeInfo(resp.data);
          }
        }
      );
    }
  }, [section, profileId, loadBookmarks, loadHistory, loadDownloads]);

  // Sync overlay state with Rust host so WebView2 content never occludes Ctrl+K or internal panels.
  const showingInternalPanel = section !== "dashboard";
  useEffect(() => {
    sendIpc({
      command: "ui.set_overlay",
      payload: { open: commandOpen || showingInternalPanel },
    });
  }, [commandOpen, showingInternalPanel]);

  useEffect(() => {
    const onOnline = () => setOffline(false);
    const onOffline = () => setOffline(true);
    window.addEventListener("online", onOnline);
    window.addEventListener("offline", onOffline);
    return () => {
      window.removeEventListener("online", onOnline);
      window.removeEventListener("offline", onOffline);
    };
  }, []);

  const openNewTab = useCallback(
    async (
      url = "rpb://dashboard",
      title = "Smart Dashboard",
      targetProfileId = profileId
    ) => {
      const resp = await sendIpcRequest<{
        tab_id: number;
        profile_id: string;
        url: string;
      }>({
        command: "browser.new_tab",
        payload: { url, profile_id: targetProfileId },
      });

      const id =
        resp?.status === "ok" && resp.data?.tab_id
          ? resp.data.tab_id
          : localTabCounter.current++;
      const resolvedProfile = resp?.data?.profile_id ?? targetProfileId;

      setTabs((prev) => [
        ...prev,
        { id, title, url, profileId: resolvedProfile },
      ]);
      setActiveTabId(id);
      setProfileId(resolvedProfile);
      setOmnibox(url);
      setSection("dashboard");
    },
    [profileId]
  );

  const closeTab = useCallback(
    (id: number) => {
      setTabs((prev) => {
        if (prev.length <= 1) return prev;
        const next = prev.filter((t) => t.id !== id);
        if (activeTabId === id) {
          const last = next[next.length - 1];
          setActiveTabId(last.id);
          setProfileId(last.profileId);
          setOmnibox(last.url);
        }
        sendIpc({ command: "browser.close_tab", payload: { tab_id: id } });
        return next;
      });
    },
    [activeTabId]
  );

  const navigateActive = useCallback(
    (rawUrl: string) => {
      const trimmed = rawUrl.trim();
      if (!trimmed) return;
      const url =
        trimmed.startsWith("http://") ||
        trimmed.startsWith("https://") ||
        trimmed.startsWith("rpb://")
          ? trimmed
          : `https://${trimmed}`;

      setOmnibox(url);
      setTabs((prev) =>
        prev.map((t) =>
          t.id === activeTabId
            ? {
                ...t,
                url,
                profileId,
                title:
                  url === "rpb://dashboard"
                    ? "Smart Dashboard"
                    : url.replace(/^https?:\/\//, ""),
              }
            : t
        )
      );
      setSection("dashboard");
      sendIpc({
        command: "browser.navigate",
        payload: { tab_id: activeTabId, url, profile_id: profileId },
      });
    },
    [activeTabId, profileId]
  );

  const commands = useMemo<CommandItem[]>(
    () => [
      {
        id: "new-tab",
        label: "Open New Tab",
        category: "Browser",
        shortcut: "Ctrl+T",
        action: () => void openNewTab(),
      },
      {
        id: "go-dashboard",
        label: "Go to Smart Dashboard",
        category: "Workspace",
        action: () => navigateActive("rpb://dashboard"),
      },
      {
        id: "go-workspace",
        label: "Open Workspace (Notes & Tasks)",
        category: "Workspace",
        action: () => setSection("workspace"),
      },
      {
        id: "go-security",
        label: "Open Security Center & Vault",
        category: "Security",
        action: () => setSection("security"),
      },
      {
        id: "go-ai",
        label: "Open AI Assistant",
        category: "AI",
        action: () => setSection("ai"),
      },
      {
        id: "go-downloads",
        label: "Open Downloads",
        category: "Browser",
        action: () => setSection("downloads"),
      },
      {
        id: "go-settings",
        label: "Open Settings",
        category: "System",
        action: () => setSection("settings"),
      },
      {
        id: "toggle-offline",
        label: offline ? "Switch to Online Mode" : "Switch to Offline Mode",
        category: "Network",
        action: () => setOffline((v) => !v),
      },
      {
        id: "switch-private",
        label: "Open Private Tab",
        category: "Privacy",
        action: () => void openNewTab("rpb://dashboard", "Private Tab", "private"),
      },
    ],
    [offline, openNewTab, navigateActive]
  );

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const key = e.key.toLowerCase();
      if (e.ctrlKey && e.shiftKey && key === "p") {
        e.preventDefault();
        void openNewTab("rpb://dashboard", "Private Tab", "private");
      } else if (e.ctrlKey && key === "k") {
        e.preventDefault();
        setCommandOpen((v) => !v);
      } else if (e.ctrlKey && key === "t") {
        e.preventDefault();
        void openNewTab();
      } else if (e.ctrlKey && key === "w") {
        e.preventDefault();
        closeTab(activeTabId);
      } else if (e.ctrlKey && key === "l") {
        e.preventDefault();
        omniboxRef.current?.focus();
        omniboxRef.current?.select();
      } else if (e.key === "Escape") {
        setCommandOpen(false);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [openNewTab, closeTab, activeTabId]);

  return (
    <div className="flex h-screen flex-col bg-[var(--rpb-bg)] text-[var(--rpb-fg)]">
      {/* Tab Strip */}
      <header className="flex h-10 items-center gap-1.5 border-b border-[var(--rpb-border)] bg-[var(--rpb-chrome-bar-bg)] px-2 pt-1">
        {tabs.map((tab) => {
          const active = tab.id === activeTabId;
          return (
            <div
              key={tab.id}
              onClick={() => {
                setActiveTabId(tab.id);
                setProfileId(tab.profileId);
                setOmnibox(tab.url);
                if (tab.url === "rpb://dashboard") {
                  setSection("dashboard");
                }
                sendIpc({
                  command: "browser.switch_tab",
                  payload: { tab_id: tab.id },
                });
              }}
              className={`group flex max-w-[200px] cursor-pointer items-center gap-2 rounded-t-md px-3 py-1.5 text-xs ${
                active
                  ? "border border-b-0 border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] text-[var(--rpb-fg)]"
                  : "bg-[var(--rpb-surface-elevated)]/60 text-[var(--rpb-fg-muted)] hover:bg-[var(--rpb-surface-elevated)]"
              }`}
            >
              <Globe className="h-3.5 w-3.5 shrink-0" />
              <span className="truncate">{tab.title}</span>
              {tab.profileId === "private" && (
                <span className="shrink-0 rounded bg-[var(--rpb-warn)]/20 px-1 text-[9px] font-semibold uppercase text-[var(--rpb-warn)]">
                  Priv
                </span>
              )}
              {tabs.length > 1 && (
                <button
                  type="button"
                  aria-label={`Close ${tab.title}`}
                  onClick={(e) => {
                    e.stopPropagation();
                    closeTab(tab.id);
                  }}
                  className="ml-auto rounded p-0.5 hover:bg-white/10"
                >
                  <X className="h-3 w-3" />
                </button>
              )}
            </div>
          );
        })}
        <button
          type="button"
          aria-label="New Tab"
          onClick={() => openNewTab()}
          className="ml-1 rounded p-1 text-[var(--rpb-fg-muted)] hover:bg-[var(--rpb-surface-elevated)] hover:text-[var(--rpb-fg)]"
        >
          <Plus className="h-4 w-4" />
        </button>
      </header>

      {/* Navigation Toolbar & Omnibox */}
      <div className="flex h-12 items-center gap-2 border-b border-[var(--rpb-border)] bg-[var(--rpb-surface)] px-3">
        <button
          type="button"
          aria-label="Toggle Sidebar"
          onClick={() => setSidebarOpen((v) => !v)}
          className="rounded p-1.5 text-[var(--rpb-fg-muted)] hover:bg-[var(--rpb-surface-elevated)]"
        >
          {sidebarOpen ? (
            <PanelLeftClose className="h-4 w-4" />
          ) : (
            <PanelLeftOpen className="h-4 w-4" />
          )}
        </button>
        <button
          type="button"
          aria-label="Back"
          onClick={() =>
            sendIpc({
              command: "browser.go_back",
              payload: { tab_id: activeTabId },
            })
          }
          className="rounded p-1.5 text-[var(--rpb-fg-muted)] hover:bg-[var(--rpb-surface-elevated)]"
        >
          <ArrowLeft className="h-4 w-4" />
        </button>
        <button
          type="button"
          aria-label="Forward"
          onClick={() =>
            sendIpc({
              command: "browser.go_forward",
              payload: { tab_id: activeTabId },
            })
          }
          className="rounded p-1.5 text-[var(--rpb-fg-muted)] hover:bg-[var(--rpb-surface-elevated)]"
        >
          <ArrowRight className="h-4 w-4" />
        </button>
        <button
          type="button"
          aria-label="Reload"
          onClick={() =>
            sendIpc({
              command: "browser.reload",
              payload: { tab_id: activeTabId },
            })
          }
          className="rounded p-1.5 text-[var(--rpb-fg-muted)] hover:bg-[var(--rpb-surface-elevated)]"
        >
          <RotateCw className="h-4 w-4" />
        </button>
        <button
          type="button"
          aria-label="Home"
          onClick={() => navigateActive("rpb://dashboard")}
          className="rounded p-1.5 text-[var(--rpb-fg-muted)] hover:bg-[var(--rpb-surface-elevated)]"
        >
          <Home className="h-4 w-4" />
        </button>

        {/* Omnibox */}
        <form
          onSubmit={(e) => {
            e.preventDefault();
            navigateActive(omnibox);
          }}
          className="flex flex-1 items-center gap-2 rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-3 py-1.5"
        >
          <Lock className="h-3.5 w-3.5 shrink-0 text-[var(--rpb-safe)]" />
          <input
            ref={omniboxRef}
            aria-label="Address bar"
            type="text"
            value={omnibox}
            onChange={(e) => setOmnibox(e.target.value)}
            placeholder="Enter URL or search..."
            className="w-full bg-transparent text-xs text-[var(--rpb-fg)] outline-none placeholder:text-[var(--rpb-fg-muted)]"
          />
          <button
            type="button"
            aria-label="Bookmark current page"
            onClick={() => {
              if (!omnibox.startsWith("rpb://") && !activeProfile.isPrivate) {
                void sendIpcRequest<BookmarkRecord[]>({
                  command: "storage.add_bookmark",
                  payload: {
                    profile_id: profileId,
                    title: omnibox.replace(/^https?:\/\//, ""),
                    url: omnibox,
                  },
                }).then((resp) => {
                  if (resp?.status === "ok" && Array.isArray(resp.data)) {
                    setBookmarks(resp.data);
                  }
                });
              }
            }}
            className="rounded p-0.5 text-[var(--rpb-fg-muted)] hover:text-[var(--rpb-accent)]"
          >
            <Bookmark className="h-3.5 w-3.5" />
          </button>
        </form>

        {/* Command Center */}
        <button
          type="button"
          onClick={() => setCommandOpen(true)}
          className="flex items-center gap-1.5 rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface-elevated)] px-2.5 py-1.5 text-xs hover:bg-[#334155]"
        >
          <Command className="h-3.5 w-3.5" />
          <span className="hidden sm:inline">Ctrl+K</span>
        </button>

        {/* Profile Switcher */}
        <select
          aria-label="Active profile"
          value={profileId}
          onChange={(e) => setProfileId(e.target.value)}
          className="rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface-elevated)] px-2 py-1.5 text-xs text-[var(--rpb-fg)]"
        >
          {PROFILES.map((p) => (
            <option key={p.id} value={p.id}>
              {p.name}
            </option>
          ))}
        </select>

        <button
          type="button"
          aria-label="Security Center"
          onClick={() => setSection("security")}
          className={`rounded p-1.5 hover:bg-[var(--rpb-surface-elevated)] ${
            section === "security"
              ? "bg-[var(--rpb-surface-elevated)] text-[var(--rpb-safe)]"
              : "text-[var(--rpb-safe)]"
          }`}
        >
          <Shield className="h-4 w-4" />
        </button>
        <button
          type="button"
          aria-label="AI Assistant"
          onClick={() => setSection("ai")}
          className={`rounded p-1.5 hover:bg-[var(--rpb-surface-elevated)] ${
            section === "ai"
              ? "bg-[var(--rpb-surface-elevated)] text-[var(--rpb-accent)]"
              : "text-[var(--rpb-fg-muted)]"
          }`}
        >
          <Sparkles className="h-4 w-4" />
        </button>
      </div>

      {/* Main Body */}
      <div className="flex flex-1 overflow-hidden">
        {sidebarOpen && (
          <aside className="flex w-52 flex-col border-r border-[var(--rpb-border)] bg-[var(--rpb-surface)] p-2 text-xs">
            <div className="mb-1 px-2 text-[10px] font-semibold uppercase tracking-wider text-[var(--rpb-fg-muted)]">
              Browser
            </div>
            {(
              [
                ["dashboard", "Smart Dashboard", Compass],
                ["workspace", "Workspace", StickyNote],
                ["bookmarks", "Bookmarks", Bookmark],
                ["history", "History", History],
                ["downloads", "Downloads", Download],
                ["security", "Security Center", Shield],
                ["ai", "AI Assistant", Sparkles],
                ["settings", "Settings", Settings],
              ] as const
            ).map(([key, label, Icon]) => (
              <button
                key={key}
                type="button"
                onClick={() => setSection(key)}
                className={`mb-0.5 flex items-center gap-2 rounded-[var(--rpb-radius-sm)] px-2.5 py-2 text-left ${
                  section === key
                    ? "bg-[var(--rpb-accent)]/20 font-medium text-[var(--rpb-fg)]"
                    : "text-[var(--rpb-fg-muted)] hover:bg-[var(--rpb-surface-elevated)] hover:text-[var(--rpb-fg)]"
                }`}
              >
                <Icon className="h-3.5 w-3.5" />
                {label}
              </button>
            ))}

            <div className="mt-auto rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] p-2.5">
              <div className="flex items-center gap-2 text-[11px] font-medium">
                <User className="h-3.5 w-3.5 text-[var(--rpb-accent)]" />
                <span>{activeProfile.name}</span>
              </div>
              {activeProfile.isPrivate && (
                <p className="mt-1 text-[10px] text-[var(--rpb-warn)]">
                  Isolated session (fail-closed VPN pending Stage 2).
                </p>
              )}
            </div>
          </aside>
        )}

        {/* Content Workspace */}
        <main className="flex-1 overflow-y-auto p-6">
          {section === "dashboard" && (
            <div className="mx-auto max-w-4xl space-y-6">
              <div>
                <h1 className="text-xl font-semibold">
                  Rust Portable Browser — Smart Dashboard
                </h1>
                <p className="mt-1 text-xs text-[var(--rpb-fg-muted)]">
                  Personal Intelligent Browser &amp; Digital Operations Platform
                  (Stage 1 Foundation)
                </p>
              </div>

              {offline && (
                <StateView
                  state="offline"
                  title="Offline Mode Active"
                  description="Local bookmarks, history, workspace data, and backups remain available. Online services are paused."
                  actionLabel="Try Reconnecting"
                  onAction={() => setOffline(false)}
                />
              )}

              <section>
                <h2 className="mb-3 text-xs font-semibold uppercase tracking-wider text-[var(--rpb-fg-muted)]">
                  Quick Access
                </h2>
                <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
                  {QUICK_ACCESS.map((item) => (
                    <button
                      key={item.url}
                      type="button"
                      onClick={() => openNewTab(item.url, item.title)}
                      className="rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] p-4 text-left hover:border-[var(--rpb-accent)]"
                    >
                      <Globe className="mb-2 h-4 w-4 text-[var(--rpb-accent)]" />
                      <div className="text-xs font-medium">{item.title}</div>
                      <div className="truncate font-mono text-[10px] text-[var(--rpb-fg-muted)]">
                        {item.url}
                      </div>
                    </button>
                  ))}
                </div>
              </section>
            </div>
          )}

          {section === "bookmarks" && (
            <div className="mx-auto max-w-3xl space-y-3">
              <h2 className="text-lg font-semibold">Bookmarks</h2>
              {bookmarks.length === 0 ? (
                <StateView
                  state="empty"
                  title="No Bookmarks Yet"
                  description="Click the bookmark icon in the Omnibox to save pages locally in SQLite (browser.db)."
                  actionLabel="Back to Dashboard"
                  onAction={() => setSection("dashboard")}
                />
              ) : (
                <div className="space-y-2">
                  {bookmarks.map((b) => (
                    <button
                      key={b.id}
                      type="button"
                      onClick={() => openNewTab(b.url, b.title)}
                      className="flex w-full items-center justify-between rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] px-4 py-2.5 text-left text-xs hover:border-[var(--rpb-accent)]"
                    >
                      <span className="font-medium">{b.title}</span>
                      <span className="truncate font-mono text-[10px] text-[var(--rpb-fg-muted)]">
                        {b.url}
                      </span>
                    </button>
                  ))}
                </div>
              )}
            </div>
          )}

          {section === "history" && (
            <div className="mx-auto max-w-3xl space-y-3">
              <h2 className="text-lg font-semibold">History</h2>
              {activeProfile.isPrivate ? (
                <StateView
                  state="empty"
                  title="Private Session History Disabled"
                  description="Private sessions never write browsing history to browser.db."
                />
              ) : history.length === 0 ? (
                <StateView
                  state="empty"
                  title="No Browsing History"
                  description="Visited sites for this profile will appear here."
                />
              ) : (
                <div className="space-y-2">
                  {history.map((h) => (
                    <button
                      key={h.id}
                      type="button"
                      onClick={() => openNewTab(h.url, h.title)}
                      className="flex w-full items-center justify-between rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] px-4 py-2.5 text-left text-xs hover:border-[var(--rpb-accent)]"
                    >
                      <span className="truncate font-medium">{h.url}</span>
                      <span className="ml-4 shrink-0 font-mono text-[10px] text-[var(--rpb-fg-muted)]">
                        {h.visit_count}x
                      </span>
                    </button>
                  ))}
                </div>
              )}
            </div>
          )}

          {section === "workspace" && (
            <WorkspacePanel
              profileId={profileId}
              isPrivate={Boolean(activeProfile.isPrivate)}
            />
          )}

          {section === "security" && <SecurityPanel currentUrl={omnibox} />}

          {section === "ai" && (
            <AiPanel
              offline={offline}
              isPrivateSession={Boolean(activeProfile.isPrivate)}
            />
          )}

          {section === "downloads" && (
            <div className="mx-auto max-w-3xl space-y-4">
              <h2 className="text-lg font-semibold">Downloads</h2>
              <form
                onSubmit={(e) => {
                  e.preventDefault();
                  setDlError(null);
                  void sendIpcRequest<{ id: number; items: DownloadItem[] }>({
                    command: "downloads.enqueue",
                    payload: { url: dlUrl.trim(), filename: dlName.trim() },
                  }).then((resp) => {
                    if (resp?.status === "ok" && resp.data?.items) {
                      setDownloads(resp.data.items);
                      setDlUrl("");
                      setDlName("");
                    } else if (resp?.status === "error") {
                      setDlError(resp.error ?? "Failed to queue download.");
                    }
                  });
                }}
                className="flex flex-wrap gap-2 rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] p-3 text-xs"
              >
                <input
                  type="text"
                  value={dlUrl}
                  onChange={(e) => setDlUrl(e.target.value)}
                  placeholder="https://example.com/file.zip"
                  className="min-w-[200px] flex-1 rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-3 py-1.5 outline-none"
                />
                <input
                  type="text"
                  value={dlName}
                  onChange={(e) => setDlName(e.target.value)}
                  placeholder="file.zip"
                  className="w-40 rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-3 py-1.5 outline-none"
                />
                <button
                  type="submit"
                  className="rounded-[var(--rpb-radius-sm)] bg-[var(--rpb-accent)] px-3 py-1.5 font-medium text-white hover:bg-[var(--rpb-accent-hover)]"
                >
                  Queue Download
                </button>
              </form>
              {dlError && (
                <p className="text-xs text-[var(--rpb-danger)]">{dlError}</p>
              )}
              {downloads.length === 0 ? (
                <StateView
                  state="empty"
                  title="No Downloads"
                  description="Downloads are queued into data/downloads/ in Portable Mode and never executed automatically."
                />
              ) : (
                <div className="space-y-2">
                  {downloads.map((d) => (
                    <div
                      key={d.id}
                      className="flex items-center justify-between rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] px-4 py-2.5 text-xs"
                    >
                      <div className="min-w-0">
                        <div className="truncate font-medium">{d.url}</div>
                        <div className="truncate font-mono text-[10px] text-[var(--rpb-fg-muted)]">
                          {d.destination}
                        </div>
                      </div>
                      <span className="ml-4 shrink-0 rounded bg-[var(--rpb-surface-elevated)] px-2 py-0.5 text-[10px]">
                        {typeof d.status === "string"
                          ? d.status
                          : `Failed: ${d.status.Failed}`}
                      </span>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}

          {section === "settings" && (
            <div className="mx-auto max-w-2xl space-y-4">
              <h2 className="text-lg font-semibold">Settings</h2>
              <div className="rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] p-4 text-xs">
                <div className="flex items-center justify-between">
                  <div>
                    <div className="font-medium">Offline Mode</div>
                    <div className="text-[var(--rpb-fg-muted)]">
                      Simulate or force local-only workspace operation.
                    </div>
                  </div>
                  <button
                    type="button"
                    onClick={() => setOffline((v) => !v)}
                    className="rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface-elevated)] px-3 py-1.5"
                  >
                    {offline ? "Disable Offline" : "Enable Offline"}
                  </button>
                </div>
              </div>

              <div className="rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] p-4 text-xs">
                <h3 className="mb-3 text-xs font-semibold uppercase tracking-wider text-[var(--rpb-fg-muted)]">
                  Appearance &amp; Accessibility
                </h3>
                <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                  <label className="space-y-1">
                    <span className="text-[var(--rpb-fg-muted)]">Theme</span>
                    <select
                      aria-label="Theme"
                      value={prefs.theme}
                      onChange={(e) =>
                        setPrefs((p) => ({
                          ...p,
                          theme: e.target.value as ThemeId,
                        }))
                      }
                      className="block w-full rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-2.5 py-1.5"
                    >
                      {THEME_OPTIONS.map((t) => (
                        <option key={t.id} value={t.id}>
                          {t.label}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label className="space-y-1">
                    <span className="text-[var(--rpb-fg-muted)]">
                      UI Density
                    </span>
                    <select
                      aria-label="UI Density"
                      value={prefs.density}
                      onChange={(e) =>
                        setPrefs((p) => ({
                          ...p,
                          density: e.target.value as DensityMode,
                        }))
                      }
                      className="block w-full rounded-[var(--rpb-radius-sm)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-bg)] px-2.5 py-1.5"
                    >
                      <option value="comfortable">Comfortable</option>
                      <option value="compact">Compact</option>
                    </select>
                  </label>
                </div>
              </div>

              <div className="rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] p-4 text-xs">
                <h3 className="mb-2 text-xs font-semibold uppercase tracking-wider text-[var(--rpb-fg-muted)]">
                  Keyboard Shortcuts
                </h3>
                <div className="space-y-1.5">
                  {KEYBOARD_SHORTCUTS.map((s) => (
                    <div
                      key={s.keys}
                      className="flex items-center justify-between border-b border-[var(--rpb-border)] pb-1.5 last:border-b-0 last:pb-0"
                    >
                      <span>{s.action}</span>
                      <span className="flex items-center gap-2">
                        <span className="text-[10px] text-[var(--rpb-fg-muted)]">
                          {s.scope}
                        </span>
                        <kbd className="rounded bg-[var(--rpb-bg)] px-1.5 py-0.5 font-mono text-[10px]">
                          {s.keys}
                        </kbd>
                      </span>
                    </div>
                  ))}
                </div>
              </div>

              <div className="rounded-[var(--rpb-radius-md)] border border-[var(--rpb-border-strong)] bg-[var(--rpb-surface)] p-4 text-xs">
                <h3 className="mb-2 text-xs font-semibold uppercase tracking-wider text-[var(--rpb-fg-muted)]">
                  About &amp; Diagnostics
                </h3>
                {runtimeInfo ? (
                  <dl className="grid grid-cols-2 gap-y-1.5 font-mono text-[11px]">
                    <dt className="text-[var(--rpb-fg-muted)]">Version</dt>
                    <dd>{runtimeInfo.app_version}</dd>
                    <dt className="text-[var(--rpb-fg-muted)]">Storage Mode</dt>
                    <dd>{runtimeInfo.storage_mode}</dd>
                    <dt className="text-[var(--rpb-fg-muted)]">WebView2 Runtime</dt>
                    <dd>{runtimeInfo.webview2_runtime}</dd>
                    <dt className="text-[var(--rpb-fg-muted)]">Engine</dt>
                    <dd>{runtimeInfo.engine}</dd>
                    <dt className="text-[var(--rpb-fg-muted)]">Data Directory</dt>
                    <dd className="break-all">{runtimeInfo.data_dir}</dd>
                  </dl>
                ) : (
                  <p className="text-[var(--rpb-fg-muted)]">
                    Desktop diagnostics available when running inside rpb-app
                    (RPB v0.1.0).
                  </p>
                )}
              </div>
            </div>
          )}
        </main>
      </div>

      {/* Status Bar */}
      <footer className="flex h-6 items-center justify-between border-t border-[var(--rpb-border)] bg-[var(--rpb-chrome-bar-bg)] px-3 text-[11px] text-[var(--rpb-fg-muted)]">
        <span className="flex items-center gap-1.5">
          {offline ? (
            <>
              <WifiOff className="h-3 w-3 text-[var(--rpb-warn)]" />
              <span className="text-[var(--rpb-warn)]">Offline</span>
            </>
          ) : (
            <>
              <Wifi className="h-3 w-3 text-[var(--rpb-safe)]" />
              <span>Online</span>
            </>
          )}
        </span>
        <span className="font-mono">
          Profile: {activeProfile.id} · RPB v0.1.0 (Portable)
        </span>
      </footer>

      <CommandCenter
        open={commandOpen}
        onClose={() => setCommandOpen(false)}
        commands={commands}
      />
    </div>
  );
}
export default App;

