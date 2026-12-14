import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { QuitDialog } from "@/components/environment/QuitDialog";

describe("QuitDialog", () => {
  it("offers Keep running and Stop profiles with Remember checkbox and cancel", () => {
    const onResolve = vi.fn();
    const onCancel = vi.fn();
    render(
      <QuitDialog
        open={true}
        runningProfiles={["default", "work"]}
        progress={null}
        incomplete={null}
        onResolve={onResolve}
        onCancel={onCancel}
      />,
    );

    expect(screen.getByText(/default, work/)).toBeInTheDocument();
    const remember = screen.getByRole("checkbox", { name: /remember my choice/i });
    fireEvent.click(remember);

    fireEvent.click(screen.getByRole("button", { name: /cancel/i }));
    expect(onCancel).toHaveBeenCalledTimes(1);

    fireEvent.click(screen.getByRole("button", { name: /keep running/i }));
    expect(onResolve).toHaveBeenCalledWith({ action: "keep", remember: true });

    fireEvent.click(screen.getByRole("button", { name: /stop profiles and quit/i }));
    expect(onResolve).toHaveBeenCalledWith({ action: "stop", remember: true });
  });

  it("shows Quit anyway and Keep window open when stopping is incomplete", () => {
    const onResolve = vi.fn();
    const onCancel = vi.fn();
    render(
      <QuitDialog
        open={true}
        runningProfiles={["default"]}
        progress={null}
        incomplete={{ stillRunning: ["default"] }}
        onResolve={onResolve}
        onCancel={onCancel}
      />,
    );

    expect(screen.getByText(/still running.*default/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /quit anyway/i }));
    expect(onResolve).toHaveBeenCalledWith({ action: "keep", remember: false });

    fireEvent.click(screen.getByRole("button", { name: /keep window open/i }));
    expect(onCancel).toHaveBeenCalledTimes(1);
  });
});
