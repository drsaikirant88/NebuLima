import { Box } from "@mui/material";
import type React from "react";
import { useState } from "react";
import { ContainersView } from "@/components/containers/ContainersView";
import { DistroSelector, EnvironmentBanner, QuitDialog } from "@/components/environment";
import { ImagesView } from "@/components/images/ImagesView";
import { ProfilesView } from "@/components/profiles/ProfilesView";
import { Sidebar, type SidebarView } from "@/components/shell/Sidebar";
import { TitleBar } from "@/components/shell/TitleBar";
import { ToastProvider } from "@/components/shell/ToastProvider";
import { VolumesView } from "@/components/volumes/VolumesView";
import { useEnvironment } from "@/hooks/useEnvironment";
import { windowBackdropGradient } from "@/theme/glass";
import { ThemeModeProvider, useThemeMode } from "@/theme/ThemeModeProvider";

const VIEW_LABELS: Record<SidebarView, string> = {
  profiles: "Profiles",
  containers: "Containers",
  images: "Images",
  volumes: "Volumes",
};

const AppShell: React.FC = () => {
  const { mode } = useThemeMode();
  const [activeView, setActiveView] = useState<SidebarView>("profiles");
  const [resourceProfileFilter, setResourceProfileFilter] = useState<string | null>(null);
  const {
    status: envStatus,
    loading: envLoading,
    select: selectDistro,
    startDistro,
    quitRequest,
    quitProgress,
    quitIncomplete,
    resolveQuit,
    cancelQuit,
  } = useEnvironment();
  const distroStopped = envStatus.diagnostics.some((d) => d.code === "DISTRO_STOPPED");
  const kvmUnavailable = envStatus.diagnostics.some((d) => d.code === "KVM_UNAVAILABLE");

  const handleViewResources = (profileName: string) => {
    setResourceProfileFilter(profileName);
    setActiveView("containers");
  };

  return (
    <Box
      sx={{
        height: "100%",
        display: "flex",
        flexDirection: "column",
        borderRadius: "12px",
        overflow: "hidden",
        ...windowBackdropGradient(mode),
      }}
    >
      <TitleBar platform={envStatus.platform} />
      <Box sx={{ flex: 1, display: "flex", gap: 2, p: 2, overflow: "hidden" }}>
        <Sidebar activeView={activeView} onSelectView={setActiveView} />
        <Box
          component="main"
          sx={{ flex: 1, minWidth: 0, overflowX: "hidden", overflowY: "auto", pt: 1.5 }}
          role="region"
          aria-label={VIEW_LABELS[activeView]}
        >
          <DistroSelector status={envStatus} disabled={envLoading} onSelect={selectDistro} />
          <EnvironmentBanner
            status={envStatus}
            busy={envLoading}
            onStartDistro={startDistro}
            onSelectDistro={selectDistro}
          />
          {envStatus.ready && (
            <>
              {activeView === "profiles" && (
                <ProfilesView
                  onViewResources={handleViewResources}
                  distroStopped={distroStopped}
                  kvmUnavailable={kvmUnavailable}
                />
              )}
              {activeView === "containers" && (
                <ContainersView initialProfileFilter={resourceProfileFilter} />
              )}
              {activeView === "images" && (
                <ImagesView initialProfileFilter={resourceProfileFilter} />
              )}
              {activeView === "volumes" && (
                <VolumesView initialProfileFilter={resourceProfileFilter} />
              )}
            </>
          )}
        </Box>
      </Box>
      <QuitDialog
        open={quitRequest !== null}
        runningProfiles={quitRequest?.runningProfiles ?? []}
        progress={quitProgress}
        incomplete={quitIncomplete}
        onResolve={resolveQuit}
        onCancel={cancelQuit}
      />
    </Box>
  );
};

const App: React.FC = () => (
  <ThemeModeProvider>
    <ToastProvider>
      <AppShell />
    </ToastProvider>
  </ThemeModeProvider>
);

export default App;
