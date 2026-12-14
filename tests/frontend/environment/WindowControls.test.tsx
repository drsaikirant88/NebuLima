import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { TitleBar } from "@/components/shell/TitleBar";
import { ThemeModeProvider } from "@/theme/ThemeModeProvider";

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize: vi.fn(),
    toggleMaximize: vi.fn(),
    close: vi.fn(),
    startDragging: vi.fn(),
  }),
}));

describe("TitleBar window controls", () => {
  it("renders macOS traffic lights by default and Windows controls when platform is windows", () => {
    const { rerender } = render(
      <ThemeModeProvider>
        <TitleBar platform="macos" />
      </ThemeModeProvider>,
    );
    expect(screen.getByTestId("macos-window-controls")).toBeInTheDocument();
    expect(screen.queryByTestId("windows-window-controls")).toBeNull();

    rerender(
      <ThemeModeProvider>
        <TitleBar platform="windows" />
      </ThemeModeProvider>,
    );
    expect(screen.getByTestId("windows-window-controls")).toBeInTheDocument();
    expect(screen.queryByTestId("macos-window-controls")).toBeNull();
  });
});
