import { act, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { ContainerLogPanel } from "@/components/containers/ContainerLogPanel";
import { ThemeModeProvider } from "@/theme/ThemeModeProvider";
import type { ConnectionStateEvent } from "@/types/ipc";

let connectionCb: ((payload: ConnectionStateEvent) => void) | undefined;

vi.mock("@/services/ipc", () => ({
  getSettings: vi.fn().mockResolvedValue({ themeMode: "dark", lastActiveProfileName: null }),
  subscribeContainerLogs: vi.fn().mockResolvedValue(undefined),
  unsubscribeContainerLogs: vi.fn().mockResolvedValue(undefined),
  onContainerLogLine: vi.fn().mockResolvedValue(() => undefined),
  onConnectionState: vi.fn((cb: (payload: ConnectionStateEvent) => void) => {
    connectionCb = cb;
    return Promise.resolve(() => undefined);
  }),
}));

describe("ContainerLogPanel connection state", () => {
  it("shows disconnected indicator on connection-state and clears on connected", async () => {
    render(
      <ThemeModeProvider>
        <ContainerLogPanel containerId="c1" containerName="web" profileName="default" />
      </ThemeModeProvider>,
    );

    expect(screen.queryByText(/disconnected/i)).toBeNull();

    act(() => {
      connectionCb?.({ profile: "default", state: "reconnecting" });
    });
    expect(await screen.findByText(/reconnecting|disconnected/i)).toBeInTheDocument();

    act(() => {
      connectionCb?.({ profile: "default", state: "connected" });
    });
    expect(screen.queryByText(/reconnecting|disconnected/i)).toBeNull();
  });
});
