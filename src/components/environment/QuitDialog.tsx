import {
  Button,
  Checkbox,
  Dialog,
  DialogActions,
  DialogContent,
  DialogContentText,
  DialogTitle,
  FormControlLabel,
  LinearProgress,
  Stack,
  Typography,
} from "@mui/material";
import type React from "react";
import { useState } from "react";
import type { QuitDecision, QuitIncompleteEvent, QuitProgressEvent } from "@/types/ipc";

interface QuitDialogProps {
  open: boolean;
  runningProfiles: string[];
  progress: QuitProgressEvent | null;
  incomplete: QuitIncompleteEvent | null;
  onResolve: (decision: QuitDecision) => void;
  onCancel: () => void;
}

export const QuitDialog: React.FC<QuitDialogProps> = ({
  open,
  runningProfiles,
  progress,
  incomplete,
  onResolve,
  onCancel,
}) => {
  const [remember, setRemember] = useState(false);
  const [stopping, setStopping] = useState(false);

  if (incomplete) {
    return (
      <Dialog open={open} onClose={onCancel} maxWidth="sm" fullWidth>
        <DialogTitle>Some profiles are still running</DialogTitle>
        <DialogContent>
          <DialogContentText>
            Timed out after 60 seconds waiting for profiles to stop. Still running:{" "}
            {incomplete.stillRunning.join(", ")}.
          </DialogContentText>
        </DialogContent>
        <DialogActions>
          <Button onClick={onCancel}>Keep window open</Button>
          <Button
            variant="contained"
            color="warning"
            onClick={() => onResolve({ action: "keep", remember: false })}
          >
            Quit anyway
          </Button>
        </DialogActions>
      </Dialog>
    );
  }

  return (
    <Dialog open={open} onClose={onCancel} maxWidth="sm" fullWidth>
      <DialogTitle>Running Colima profiles</DialogTitle>
      <DialogContent>
        <Stack spacing={1.5}>
          <DialogContentText>
            The following profiles are still running: {runningProfiles.join(", ")}.
          </DialogContentText>
          {stopping && (
            <Stack spacing={0.5}>
              <LinearProgress />
              {progress && (
                <Typography variant="caption" color="text.secondary">
                  {progress.state === "stopping" ? "Stopping" : "Stopped"} {progress.profile}…
                </Typography>
              )}
            </Stack>
          )}
          <FormControlLabel
            control={
              <Checkbox
                checked={remember}
                disabled={stopping}
                onChange={(e) => setRemember(e.target.checked)}
              />
            }
            label="Remember my choice"
          />
        </Stack>
      </DialogContent>
      <DialogActions>
        <Button onClick={onCancel} disabled={stopping}>
          Cancel
        </Button>
        <Button
          disabled={stopping}
          onClick={() => onResolve({ action: "keep", remember })}
        >
          Keep running (may stop when WSL idles)
        </Button>
        <Button
          variant="contained"
          disabled={stopping}
          onClick={() => {
            setStopping(true);
            onResolve({ action: "stop", remember });
          }}
        >
          Stop profiles and quit
        </Button>
      </DialogActions>
    </Dialog>
  );
};
