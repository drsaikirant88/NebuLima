import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { TitleBar } from "@/components/shell/TitleBar";
import * as ipc from "@/services/ipc";
import { ThemeModeProvider } from "@/theme/ThemeModeProvider";

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize: vi.fn(),
    toggleMaximize: vi.fn(),
    close: vi.fn(),
    startDragging: vi.fn(),
  }),
}));

vi.mock("@/services/ipc", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/services/ipc")>();
  return {
    ...actual,
    getSettings: vi.fn().mockResolvedValue({
      themeMode: "dark",
      lastActiveProfileName: null,
      quitBehavior: "ask",
    }),
    updateSettings: vi.fn().mockResolvedValue({
      themeMode: "dark",
      lastActiveProfileName: null,
      quitBehavior: "stop",
    }),
  };
});

describe("TitleBar quit behavior setting", () => {
  it("allows changing When quitting with running profiles", async () => {
    render(
      <ThemeModeProvider>
        <TitleBar />
      </ThemeModeProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: /^settings$/i }));
    const select = await screen.findByRole("combobox", {
      name: /when quitting with running profiles/i,
    });
    fireEvent.mouseDown(select);
    fireEvent.click(screen.getByRole("option", { name: /stop profiles/i }));

    expect(ipc.updateSettings).toHaveBeenCalledWith({ quitBehavior: "stop" });
  });
});
