import {
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogContentText,
  DialogTitle,
} from "@mui/material";
import type React from "react";

interface KvmConfirmDialogProps {
  open: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export const KvmConfirmDialog: React.FC<KvmConfirmDialogProps> = ({
  open,
  onConfirm,
  onCancel,
}) => (
  <Dialog open={open} onClose={onCancel} maxWidth="sm" fullWidth>
    <DialogTitle>Hardware virtualization (KVM) unavailable</DialogTitle>
    <DialogContent>
      <DialogContentText>
        <code>/dev/kvm</code> is not accessible in this WSL2 distribution. Starting or creating a
        Colima profile requires host virtualization (BIOS/UEFI) and WSL nested virtualization (
        <code>nestedVirtualization=true</code> in <code>.wslconfig</code>) to be enabled, or the VM
        may fail to boot.
      </DialogContentText>
    </DialogContent>
    <DialogActions>
      <Button onClick={onCancel}>Cancel</Button>
      <Button variant="contained" color="warning" onClick={onConfirm}>
        Continue anyway
      </Button>
    </DialogActions>
  </Dialog>
);
