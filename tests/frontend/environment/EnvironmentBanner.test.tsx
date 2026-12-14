import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { EnvironmentBanner } from "@/components/environment/EnvironmentBanner";
import type { EnvironmentStatus } from "@/types/ipc";

function makeStatus(diagnostics: EnvironmentStatus["diagnostics"]): EnvironmentStatus {
  return {
    platform: "windows",
    wslInstalled: true,
    distributions: [
      {
        name: "Ubuntu",
        state: "stopped",
        wslVersion: 2,
        isDefault: true,
        hasColima: false,
        hasDocker: true,
        kvmAvailable: true,
        supported: true,
      },
      {
        name: "Debian",
        state: "running",
        wslVersion: 2,
        isDefault: false,
        hasColima: true,
        hasDocker: true,
        kvmAvailable: true,
        supported: true,
      },
    ],
    selectedDistribution: "Ubuntu",
    savedDistributionMissing: false,
    diagnostics,
    ready: !diagnostics.some((d) => d.severity === "error"),
  };
}

describe("EnvironmentBanner", () => {
  it("renders nothing when diagnostics is empty", () => {
    const { container } = render(
      <EnvironmentBanner
        status={makeStatus([])}
        onStartDistro={vi.fn()}
        onSelectDistro={vi.fn()}
      />,
    );
    expect(container.firstChild).toBeNull();
  });

  it("renders Start distribution button for DISTRO_STOPPED", () => {
    const onStartDistro = vi.fn();
    render(
      <EnvironmentBanner
        status={makeStatus([
          {
            code: "DISTRO_STOPPED",
            severity: "error",
            messageKey: "env.diagnostic.distroStopped",
            detail: "Ubuntu",
            action: { kind: "start_distro", label: "Start distribution" },
          },
        ])}
        onStartDistro={onStartDistro}
        onSelectDistro={vi.fn()}
      />,
    );
    expect(screen.getByText(/distribution is stopped/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /start distribution/i }));
    expect(onStartDistro).toHaveBeenCalledWith("Ubuntu");
  });

  it("offers switching to another distro with Colima when COLIMA_MISSING is active", () => {
    const onSelectDistro = vi.fn();
    render(
      <EnvironmentBanner
        status={makeStatus([
          {
            code: "COLIMA_MISSING",
            severity: "error",
            messageKey: "env.diagnostic.colimaMissing",
            detail: "Ubuntu",
            action: { kind: "switch_distro", label: "Switch distribution" },
          },
        ])}
        onStartDistro={vi.fn()}
        onSelectDistro={onSelectDistro}
      />,
    );
    expect(screen.getByText(/colima is not installed/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /use debian/i }));
    expect(onSelectDistro).toHaveBeenCalledWith("Debian");
  });
});
