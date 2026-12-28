use serde::{Deserialize, Serialize};

/// Browser-Only VPN state machine (`RPB-DOC-05 §9.2`, `RPB-DOC-06 §11.3`, `RB-06`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VpnState {
    Disconnected,
    Connecting,
    Verifying,
    Connected,
    Reconnecting,
    Blocked,
    Error,
}

/// Fail-closed controller for Private Session encrypted gateway traffic (`RB-06-009`).
/// Note: Browser-Only VPN MUST never be claimed as system-wide OS VPN protection.
#[derive(Debug, Clone)]
pub struct VpnController {
    state: VpnState,
    gateway_id: Option<String>,
    private_session_active: bool,
    tunnel_verified: bool,
}

impl Default for VpnController {
    fn default() -> Self {
        Self::new()
    }
}

impl VpnController {
    pub fn new() -> Self {
        Self {
            state: VpnState::Disconnected,
            gateway_id: None,
            private_session_active: false,
            tunnel_verified: false,
        }
    }

    pub fn state(&self) -> VpnState {
        self.state
    }

    pub fn begin_private_session(&mut self, gateway_id: &str) {
        self.private_session_active = true;
        self.gateway_id = Some(gateway_id.to_string());
        self.tunnel_verified = false;
        self.state = VpnState::Connecting;
    }

    pub fn mark_tunnel_up_pending_verification(&mut self) {
        if self.private_session_active {
            self.tunnel_verified = false;
            self.state = VpnState::Verifying;
        }
    }

    /// Only transitions to `Connected` after routing/leak verification passes.
    pub fn complete_verification(&mut self, dns_ok: bool, webrtc_ok: bool, ipv6_ok: bool) {
        if !self.private_session_active {
            return;
        }
        if dns_ok && webrtc_ok && ipv6_ok {
            self.tunnel_verified = true;
            self.state = VpnState::Connected;
        } else {
            self.tunnel_verified = false;
            self.state = VpnState::Blocked;
        }
    }

    /// Fail-closed policy: any tunnel loss immediately blocks private traffic.
    pub fn on_tunnel_disconnected(&mut self) {
        self.tunnel_verified = false;
        if self.private_session_active {
            self.state = VpnState::Blocked;
        } else {
            self.state = VpnState::Disconnected;
        }
    }

    /// Traffic is allowed in Private Session ONLY when state is verified `Connected`.
    pub fn is_private_traffic_allowed(&self) -> bool {
        if !self.private_session_active {
            return true;
        }
        self.state == VpnState::Connected && self.tunnel_verified
    }

    pub fn end_private_session(&mut self) {
        self.private_session_active = false;
        self.gateway_id = None;
        self.tunnel_verified = false;
        self.state = VpnState::Disconnected;
    }
}

