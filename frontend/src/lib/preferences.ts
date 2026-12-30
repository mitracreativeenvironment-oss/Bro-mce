export type ThemeId = "midnight" | "slate-contrast" | "paper-light";
export type DensityMode = "comfortable" | "compact";

export interface UiPreferences {
  theme: ThemeId;
  density: DensityMode;
}

export const DEFAULT_PREFERENCES: UiPreferences = {
  theme: "midnight",
  density: "comfortable",
};

export const THEME_OPTIONS: ReadonlyArray<{ id: ThemeId; label: string }> = [
  { id: "midnight", label: "Midnight Dark" },
  { id: "slate-contrast", label: "High Contrast Slate" },
  { id: "paper-light", label: "Paper Light" },
];

export const KEYBOARD_SHORTCUTS: ReadonlyArray<{
  keys: string;
  action: string;
  scope: string;
}> = [
  { keys: "Ctrl+K", action: "Toggle Universal Command Center", scope: "Global" },
  { keys: "Ctrl+T", action: "Open New Tab (active profile)", scope: "Tabs" },
  { keys: "Ctrl+W", action: "Close Active Tab", scope: "Tabs" },
  { keys: "Ctrl+L", action: "Focus Address Bar (Omnibox)", scope: "Navigation" },
  { keys: "Ctrl+Shift+P", action: "Open Isolated Private Tab", scope: "Privacy" },
  { keys: "Escape", action: "Close Overlay / Command Center", scope: "Global" },
];

const STORAGE_KEY = "rpb.ui.preferences.v1";

function isThemeId(value: unknown): value is ThemeId {
  return (
    value === "midnight" ||
    value === "slate-contrast" ||
    value === "paper-light"
  );
}

function isDensityMode(value: unknown): value is DensityMode {
  return value === "comfortable" || value === "compact";
}

export function loadPreferences(): UiPreferences {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return DEFAULT_PREFERENCES;
    const parsed = JSON.parse(raw) as Partial<UiPreferences>;
    return {
      theme: isThemeId(parsed.theme) ? parsed.theme : DEFAULT_PREFERENCES.theme,
      density: isDensityMode(parsed.density)
        ? parsed.density
        : DEFAULT_PREFERENCES.density,
    };
  } catch {
    return DEFAULT_PREFERENCES;
  }
}

export function savePreferences(prefs: UiPreferences): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(prefs));
  } catch {
    // Ignore storage quota or restricted-origin failures.
  }
}

export function applyPreferences(prefs: UiPreferences): void {
  const root = document.documentElement;
  root.setAttribute("data-theme", prefs.theme);
  root.setAttribute("data-density", prefs.density);
}
