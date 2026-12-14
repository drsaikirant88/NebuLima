export interface DiagnosticCopy {
  title: string;
  description: string;
  instructions?: string;
}

export const DIAGNOSTIC_MESSAGES: Record<string, DiagnosticCopy> = {
  "env.diagnostic.wslNotInstalled": {
    title: "WSL2 is not installed",
    description:
      "NebuLima runs Colima inside a WSL2 Linux distribution on Windows. Install WSL2 to continue.",
    instructions: "Run `wsl --install` in an elevated PowerShell window, then restart Windows.",
  },
  "env.diagnostic.noDistributions": {
    title: "No WSL2 distributions installed",
    description:
      "Install a supported WSL2 Linux distribution (for example Ubuntu) before creating Colima profiles.",
    instructions: "Run `wsl --install -d Ubuntu` in PowerShell.",
  },
  "env.diagnostic.distroWsl1": {
    title: "Selected distribution uses WSL 1",
    description:
      "Colima requires WSL 2. Convert this distribution to WSL 2 or select a WSL 2 distribution.",
    instructions: "Run `wsl --set-version <distro> 2` in PowerShell.",
  },
  "env.diagnostic.distroStopped": {
    title: "WSL2 distribution is stopped",
    description:
      "Start the selected distribution to manage Colima profiles and containers inside it.",
  },
  "env.diagnostic.colimaMissing": {
    title: "Colima is not installed in this distribution",
    description:
      "Install Colima inside the selected WSL2 distribution or switch to another distribution that has Colima.",
    instructions: "Install Colima inside your WSL2 shell (for example via Homebrew or release binary).",
  },
  "env.diagnostic.dockerCliMissing": {
    title: "Docker CLI is not installed in this distribution",
    description:
      "NebuLima requires the `docker` CLI inside the WSL2 distribution to bridge container operations.",
    instructions: "Install `docker` / `docker-cli` inside your WSL2 distribution.",
  },
  "env.diagnostic.kvmUnavailable": {
    title: "KVM hardware virtualization is unavailable",
    description:
      "/dev/kvm is not accessible. Profiles may fail to start unless host virtualization and WSL nested virtualization are enabled.",
    instructions:
      "Enable virtualization in BIOS/UEFI and add `nestedVirtualization=true` under `[wsl2]` in `%UserProfile%\\.wslconfig`.",
  },
  "env.diagnostic.clusterUnreachable": {
    title: "Kubernetes API server is unreachable",
    description:
      "The embedded Kubernetes cluster could not be reached from Windows.",
  },
  "env.diagnostic.bridgeFailed": {
    title: "Docker bridge connection failed",
    description:
      "Could not connect to the Docker engine inside the WSL2 distribution.",
  },
};
