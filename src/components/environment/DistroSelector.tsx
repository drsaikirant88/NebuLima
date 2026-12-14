import { Alert, Box, FormControl, InputLabel, MenuItem, Select, Typography } from "@mui/material";
import type React from "react";
import type { EnvironmentStatus, WslDistribution } from "@/types/ipc";

interface DistroSelectorProps {
  status: EnvironmentStatus;
  disabled?: boolean;
  onSelect: (name: string) => void;
}

function colimaLabel(distro: WslDistribution): string {
  if (distro.hasColima === true) return "Colima ready";
  if (distro.hasColima === false) return "No Colima";
  return "Colima unknown";
}

export const DistroSelector: React.FC<DistroSelectorProps> = ({ status, disabled, onSelect }) => {
  if (status.platform !== "windows") {
    return null;
  }

  return (
    <Box sx={{ display: "flex", flexDirection: "column", gap: 1 }}>
      {status.savedDistributionMissing && status.selectedDistribution && (
        <Alert severity="info" variant="outlined">
          Previously selected distribution is no longer available; using {status.selectedDistribution} instead.
        </Alert>
      )}
      <FormControl size="small" sx={{ minWidth: 260 }} disabled={disabled}>
        <InputLabel id="wsl-distro-selector-label">WSL distribution</InputLabel>
        <Select
          labelId="wsl-distro-selector-label"
          label="WSL distribution"
          value={status.selectedDistribution ?? ""}
          onChange={(e) => {
            const val = e.target.value;
            if (typeof val === "string" && val.length > 0) {
              onSelect(val);
            }
          }}
        >
          {status.distributions.map((distro) => (
            <MenuItem
              key={distro.name}
              value={distro.name}
              disabled={!distro.supported}
            >
              <Box sx={{ display: "flex", flexDirection: "column" }}>
                <Typography variant="body2" component="span">
                  {distro.name} ({distro.state}, WSL {distro.wslVersion})
                </Typography>
                <Typography variant="caption" color="text.secondary" component="span">
                  {distro.supported
                    ? colimaLabel(distro)
                    : "WSL 1 is not supported — upgrade to WSL 2"}
                </Typography>
              </Box>
            </MenuItem>
          ))}
        </Select>
      </FormControl>
    </Box>
  );
};
