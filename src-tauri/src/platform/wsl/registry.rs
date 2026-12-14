//! OS-independent `ProfileConnection` registry, reconnect policy, and stale-helper
//! sweep predicate (FR-016..FR-020).
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionState {
    Connecting,
    Connected,
    Reconnecting,
    Disconnected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileConnection {
    pub profile_name: String,
    pub pipe_name: String,
    pub state: ConnectionState,
    pub active_channels: usize,
}

#[derive(Debug, Default)]
pub struct BridgeRegistry {
    entries: HashMap<String, ProfileConnection>,
}

impl BridgeRegistry {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, profile: &str) -> Option<&ProfileConnection> {
        self.entries.get(profile)
    }

    pub fn register(&mut self, profile: &str, pipe_name: &str) -> &ProfileConnection {
        self.entries.insert(
            profile.to_string(),
            ProfileConnection {
                profile_name: profile.to_string(),
                pipe_name: pipe_name.to_string(),
                state: ConnectionState::Connecting,
                active_channels: 0,
            },
        );
        &self.entries[profile]
    }

    pub fn set_state(&mut self, profile: &str, state: ConnectionState) {
        if let Some(entry) = self.entries.get_mut(profile) {
            entry.state = state;
        }
    }

    pub fn remove(&mut self, profile: &str) -> Option<ProfileConnection> {
        self.entries.remove(profile)
    }

    pub fn clear_all(&mut self) -> Vec<ProfileConnection> {
        self.entries.drain().map(|(_, v)| v).collect()
    }
}

pub fn should_retry_reconnect(profile_running: bool, distro_running: bool) -> bool {
    profile_running && distro_running
}

/// Returns `true` only if `cmdline` is a leftover NebuLima `wsl.exe` helper
/// (`docker ... system dial-stdio` or `--exec sleep infinity`) belonging to a
/// different PID than `current_pid`.
pub fn is_stale_wsl_helper_command(cmdline: &str, current_pid: u32, candidate_pid: u32) -> bool {
    if candidate_pid == current_pid {
        return false;
    }
    let lower = cmdline.to_ascii_lowercase();
    if !lower.contains("wsl.exe") {
        return false;
    }
    (lower.contains("docker") && lower.contains("system dial-stdio"))
        || lower.contains("--exec sleep infinity")
}

/// OS-independent keep-alive holder set (FR-037).
#[derive(Debug, Default)]
pub struct KeepAliveState {
    distro: Option<String>,
    holders: HashSet<String>,
}

impl KeepAliveState {
    pub fn is_held(&self) -> bool {
        !self.holders.is_empty()
    }

    pub fn holder_count(&self) -> usize {
        self.holders.len()
    }

    /// Adds `profile` to the holder set. Returns `true` if the hold transitioned from
    /// empty to non-empty (caller should spawn the keep-alive process).
    pub fn acquire(&mut self, distro: &str, profile: &str) -> bool {
        let was_empty = self.holders.is_empty();
        self.distro = Some(distro.to_string());
        self.holders.insert(profile.to_string());
        was_empty
    }

    /// Removes `profile` from the holder set. Returns `true` if the set became empty
    /// (caller should terminate the keep-alive process).
    pub fn release(&mut self, profile: &str) -> bool {
        let was_held = !self.holders.is_empty();
        self.holders.remove(profile);
        if self.holders.is_empty() {
            self.distro = None;
            was_held
        } else {
            false
        }
    }

    /// Clears all holders (distro switch or exit). Returns `true` if a hold was active.
    pub fn clear(&mut self) -> bool {
        let was_held = !self.holders.is_empty();
        self.holders.clear();
        self.distro = None;
        was_held
    }
}
