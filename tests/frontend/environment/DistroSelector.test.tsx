import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { DistroSelector } from "@/components/environment/DistroSelector";
import type { EnvironmentStatus } from "@/types/ipc";

const windowsStatus: EnvironmentStatus = {
  platform: "windows",
  wslInstalled: true,
  distributions: [
    {
      name: "Ubuntu-24.04",
      state: "running",
      wslVersion: 2,
      isDefault: true,
      hasColima: true,
      hasDocker: true,
      kvmAvailable: true,
      supported: true,
    },
    {
      name: "Debian",
      state: "stopped",
      wslVersion: 2,
      isDefault: false,
      hasColima: null,
      hasDocker: null,
      kvmAvailable: null,
      supported: true,
    },
    {
      name: "Legacy",
      state: "stopped",
      wslVersion: 1,
      isDefault: false,
      hasColima: null,
      hasDocker: null,
      kvmAvailable: null,
      supported: false,
    },
  ],
  selectedDistribution: "Ubuntu-24.04",
  savedDistributionMissing: false,
  diagnostics: [],
  ready: true,
};

describe("DistroSelector", () => {
  it("renders nothing on non-Windows platforms", () => {
    const { container } = render(
      <DistroSelector
        status={{
          platform: "macos",
          wslInstalled: null,
          distributions: [],
          selectedDistribution: null,
          savedDistributionMissing: false,
          diagnostics: [],
          ready: true,
        }}
        onSelect={vi.fn()}
      />
    );
    expect(container.firstChild).toBeNull();
  });

  it("lists distros with state and version, disables WSL1, and calls onSelect", () => {
    const onSelect = vi.fn();
    render(<DistroSelector status={windowsStatus} onSelect={onSelect} />);

    const select = screen.getByRole("combobox", { name: /wsl distribution/i });
    fireEvent.mouseDown(select);

    expect(screen.getAllByText(/Ubuntu-24\.04/).length).toBeGreaterThan(0);
    expect(screen.getByText(/Colima unknown/i)).toBeInTheDocument();

    const legacyOption = screen.getByRole("option", { name: /Legacy/ });
    expect(legacyOption).toHaveAttribute("aria-disabled", "true");

    const debianOption = screen.getByRole("option", { name: /Debian/ });
    fireEvent.click(debianOption);
    expect(onSelect).toHaveBeenCalledWith("Debian");
  });

  it("shows a notice when savedDistributionMissing is true", () => {
    render(
      <DistroSelector
        status={{ ...windowsStatus, savedDistributionMissing: true }}
        onSelect={vi.fn()}
      />
    );
    expect(
      screen.getByText(/previously selected distribution.*Ubuntu-24\.04/i)
    ).toBeInTheDocument();
  });
});
