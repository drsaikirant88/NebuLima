import { Alert, AlertTitle, Box, Button, Stack, Typography } from "@mui/material";
import type React from "react";
import type { EnvironmentStatus } from "@/types/ipc";
import { DIAGNOSTIC_MESSAGES } from "./diagnosticMessages";

interface EnvironmentBannerProps {
  status: EnvironmentStatus;
  busy?: boolean;
  onStartDistro: (name: string) => void;
  onSelectDistro: (name: string) => void;
}

export const EnvironmentBanner: React.FC<EnvironmentBannerProps> = ({
  status,
  busy,
  onStartDistro,
  onSelectDistro,
}) => {
  if (status.platform !== "windows" || status.diagnostics.length === 0) {
    return null;
  }

  const selectedDistro = status.selectedDistribution;
  const colimaDistro = status.distributions.find(
    (d) => d.supported && d.hasColima === true && d.name !== selectedDistro
  );

  return (
    <Stack spacing={1} sx={{ mb: 1.5 }}>
      {status.diagnostics.map((diag) => {
        const copy = DIAGNOSTIC_MESSAGES[diag.messageKey] ?? {
          title: diag.code,
          description: diag.detail ?? diag.messageKey,
        };

        return (
          <Alert
            key={`${diag.code}-${diag.detail ?? ""}`}
            severity={diag.severity}
            variant="outlined"
            action={
              <Box sx={{ display: "flex", gap: 1, alignItems: "center" }}>
                {diag.code === "DISTRO_STOPPED" && selectedDistro && (
                  <Button
                    size="small"
                    variant="contained"
                    disabled={busy}
                    onClick={() => onStartDistro(selectedDistro)}
                  >
                    Start distribution
                  </Button>
                )}
                {diag.code === "COLIMA_MISSING" && colimaDistro && (
                  <Button
                    size="small"
                    variant="outlined"
                    disabled={busy}
                    onClick={() => onSelectDistro(colimaDistro.name)}
                  >
                    Use {colimaDistro.name}
                  </Button>
                )}
              </Box>
            }
          >
            <AlertTitle>{copy.title}</AlertTitle>
            <Typography variant="body2">{copy.description}</Typography>
            {copy.instructions && (
              <Typography
                variant="caption"
                color="text.secondary"
                sx={{ display: "block", mt: 0.5 }}
              >
                {copy.instructions}
              </Typography>
            )}
          </Alert>
        );
      })}
    </Stack>
  );
};
