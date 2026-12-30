import { afterEach, describe, expect, it, vi } from "vitest";
import {
  DEFAULT_PREFERENCES,
  applyPreferences,
  loadPreferences,
  savePreferences,
} from "./preferences";

function mockStorage() {
  const data = new Map<string, string>();
  const attrs = new Map<string, string>();
  vi.stubGlobal("window", {
    localStorage: {
      getItem: (k: string) => data.get(k) ?? null,
      setItem: (k: string, v: string) => {
        data.set(k, v);
      },
    },
  });
  vi.stubGlobal("document", {
    documentElement: {
      setAttribute: (k: string, v: string) => {
        attrs.set(k, v);
      },
    },
  });
  return { data, attrs };
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("UI preferences (T6-04)", () => {
  it("falls back to defaults when storage is empty or invalid", () => {
    const { data } = mockStorage();
    expect(loadPreferences()).toEqual(DEFAULT_PREFERENCES);

    data.set("rpb.ui.preferences.v1", "{bad-json");
    expect(loadPreferences()).toEqual(DEFAULT_PREFERENCES);

    data.set(
      "rpb.ui.preferences.v1",
      JSON.stringify({ theme: "unknown", density: "huge" })
    );
    expect(loadPreferences()).toEqual(DEFAULT_PREFERENCES);
  });

  it("persists and applies valid theme and density preferences", () => {
    const { attrs } = mockStorage();
    const prefs = { theme: "slate-contrast" as const, density: "compact" as const };
    savePreferences(prefs);
    expect(loadPreferences()).toEqual(prefs);

    applyPreferences(prefs);
    expect(attrs.get("data-theme")).toBe("slate-contrast");
    expect(attrs.get("data-density")).toBe("compact");
  });
});
