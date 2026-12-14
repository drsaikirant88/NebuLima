import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { KvmConfirmDialog } from "@/components/environment/KvmConfirmDialog";

describe("KvmConfirmDialog", () => {
  it("explains virtualization and calls onConfirm or onCancel", () => {
    const onConfirm = vi.fn();
    const onCancel = vi.fn();
    render(<KvmConfirmDialog open={true} onConfirm={onConfirm} onCancel={onCancel} />);

    expect(screen.getByText(/nested virtualization/i)).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: /continue anyway/i }));
    expect(onConfirm).toHaveBeenCalledTimes(1);

    fireEvent.click(screen.getByRole("button", { name: /cancel/i }));
    expect(onCancel).toHaveBeenCalledTimes(1);
  });
});
