// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Venue connection profiles: how a venue's show connects to the outside world. Saved with the
//! workspace (so per venue / project) and set in the Venue tab's "Show Control & Connections".
//!
//! - **Local**: everything runs inside Stagecraft – built-in audio, the 3D stage and lighting –
//!   with no network sockets at all. Network and custom cues are held back (flagged overridden).
//! - **Network**: the OSC bridge (UDP / TCP 53000, replies 53001, plain text 53535) and network
//!   cues to QLab, Eos, MultiPlay, SCS or Companion.
//! - **DMX**: Art-Net / sACN in from a desk, and DMX out (Art-Net, sACN or a USB DMX interface)
//!   so lighting cues drive real fixtures.
//! - **Custom**: choose each connection yourself (OSC, DMX in / out, custom endpoints).
//!
//! MIDI / MSC is separate (a cable, not a network) and can be on in any mode.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionMode {
    /// Standalone: no network sockets.
    #[default]
    Local,
    /// OSC bridge and network cues.
    Network,
    /// Art-Net / sACN / USB DMX.
    Dmx,
    /// Each connection chosen individually.
    Custom,
}

impl ConnectionMode {
    pub const ALL: [ConnectionMode; 4] = [ConnectionMode::Local, ConnectionMode::Network, ConnectionMode::Dmx, ConnectionMode::Custom];
    pub fn label(self) -> &'static str {
        match self {
            ConnectionMode::Local => "Local",
            ConnectionMode::Network => "External / Network",
            ConnectionMode::Dmx => "DMX",
            ConnectionMode::Custom => "Custom",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            ConnectionMode::Local => "🔌",
            ConnectionMode::Network => "📡",
            ConnectionMode::Dmx => "💡",
            ConnectionMode::Custom => "⚙",
        }
    }
    pub fn help(self) -> &'static str {
        match self {
            ConnectionMode::Local => "Runs 100% inside Stagecraft: built-in sound, 3D stage and lighting. No network at all.",
            ConnectionMode::Network => "OSC over UDP and TCP so QLab, Eos, MultiPlay, SCS, Companion or a Stream Deck can control the show, and network cues can control them.",
            ConnectionMode::Dmx => "Art-Net or sACN from a lighting desk, and DMX out (Art-Net, sACN or USB DMX) so lighting cues drive real lights.",
            ConnectionMode::Custom => "Pick each connection yourself: OSC, DMX in, DMX out and custom endpoints.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DmxProtocol {
    #[default]
    ArtNet,
    Sacn,
    /// An Enttec DMX USB Pro–compatible interface on a serial (COM / tty) port.
    UsbDmx,
}

impl DmxProtocol {
    pub const ALL: [DmxProtocol; 3] = [DmxProtocol::ArtNet, DmxProtocol::Sacn, DmxProtocol::UsbDmx];
    pub fn label(self) -> &'static str {
        match self {
            DmxProtocol::ArtNet => "Art-Net",
            DmxProtocol::Sacn => "sACN (E1.31)",
            DmxProtocol::UsbDmx => "USB DMX (Enttec Pro-compatible)",
        }
    }
}

/// Sending the rig's levels out as DMX.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DmxOutput {
    pub enabled: bool,
    pub protocol: DmxProtocol,
    /// Art-Net / sACN destination ("" = broadcast for Art-Net, multicast for sACN; "127.0.0.1" =
    /// software on this computer).
    #[serde(default)]
    pub dest: String,
    /// Serial port of a USB DMX interface ("COM3", "/dev/ttyUSB0").
    #[serde(default)]
    pub usb_port: String,
    /// Frames per second.
    #[serde(default = "thirty")]
    pub rate: u8,
}

fn thirty() -> u8 {
    30
}

impl Default for DmxOutput {
    fn default() -> Self {
        DmxOutput { enabled: false, protocol: DmxProtocol::ArtNet, dest: String::new(), usb_port: String::new(), rate: 30 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EndpointKind {
    #[default]
    Udp,
    Tcp,
    /// A serial port (relay boards, Arduino bridges, projectors): written as a device file.
    Serial,
}

impl EndpointKind {
    pub const ALL: [EndpointKind; 3] = [EndpointKind::Udp, EndpointKind::Tcp, EndpointKind::Serial];
    pub fn label(self) -> &'static str {
        match self {
            EndpointKind::Udp => "UDP",
            EndpointKind::Tcp => "TCP",
            EndpointKind::Serial => "Serial / relay",
        }
    }
}

/// A raw trigger destination for Custom cues.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomEndpoint {
    pub name: String,
    pub kind: EndpointKind,
    /// Host name / IP (UDP, TCP) or serial device ("COM4", "/dev/ttyACM0").
    pub address: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default = "yes")]
    pub enabled: bool,
    /// Sent by "Test Connection" (escapes: \r \n \t \xNN).
    #[serde(default)]
    pub test_message: String,
}

fn yes() -> bool {
    true
}

/// A venue's connection settings (the OSC details live in `WorkspaceSettings::osc`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionProfile {
    pub mode: ConnectionMode,
    /// Custom mode only: switch the OSC bridge on.
    #[serde(default)]
    pub custom_osc: bool,
    /// Custom mode only: Art-Net / sACN input.
    #[serde(default)]
    pub custom_dmx_in: bool,
    /// MIDI / MSC input (any mode).
    #[serde(default)]
    pub midi: bool,
    #[serde(default)]
    pub dmx_out: DmxOutput,
    #[serde(default)]
    pub custom: Vec<CustomEndpoint>,
}

impl Default for ConnectionProfile {
    fn default() -> Self {
        ConnectionProfile { mode: ConnectionMode::Local, custom_osc: false, custom_dmx_in: false, midi: false, dmx_out: DmxOutput::default(), custom: Vec::new() }
    }
}

/// Which connections are actually live for a profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Effective {
    pub osc: bool,
    pub network_cues: bool,
    pub dmx_in: bool,
    pub dmx_out: bool,
    pub custom: bool,
    pub midi: bool,
}

impl ConnectionProfile {
    /// What runs, given the profile and whether DMX input is configured.
    pub fn effective(&self, dmx_in_configured: bool) -> Effective {
        match self.mode {
            ConnectionMode::Local => Effective { midi: self.midi, ..Default::default() },
            ConnectionMode::Network => Effective { osc: true, network_cues: true, custom: true, midi: self.midi, ..Default::default() },
            ConnectionMode::Dmx => Effective { dmx_in: dmx_in_configured, dmx_out: self.dmx_out.enabled, midi: self.midi, ..Default::default() },
            ConnectionMode::Custom => Effective { osc: self.custom_osc, network_cues: true, dmx_in: self.custom_dmx_in && dmx_in_configured, dmx_out: self.dmx_out.enabled, custom: true, midi: self.midi },
        }
    }
}

/// Turn "\r", "\n", "\t", "\\" and "\xNN" in a typed message into bytes.
pub fn unescape(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 1 < b.len() {
            match b[i + 1] {
                b'r' => out.push(b'\r'),
                b'n' => out.push(b'\n'),
                b't' => out.push(b'\t'),
                b'\\' => out.push(b'\\'),
                b'x' if i + 3 < b.len() => {
                    if let Some(v) = std::str::from_utf8(&b[i + 2..i + 4]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                        out.push(v);
                        i += 4;
                        continue;
                    }
                    out.push(b'\\');
                    i += 1;
                    continue;
                }
                _ => {
                    out.push(b'\\');
                    i += 1;
                    continue;
                }
            }
            i += 2;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_switch_connections() {
        let mut p = ConnectionProfile::default();
        assert_eq!(p.effective(true), Effective::default(), "local: no sockets");
        p.mode = ConnectionMode::Network;
        assert!(p.effective(true).osc && !p.effective(true).dmx_in);
        p.mode = ConnectionMode::Dmx;
        p.dmx_out.enabled = true;
        let e = p.effective(true);
        assert!(e.dmx_in && e.dmx_out && !e.osc && !e.network_cues);
        p.mode = ConnectionMode::Custom;
        p.custom_osc = true;
        assert!(p.effective(false).osc && !p.effective(false).dmx_in);
        p.midi = true;
        p.mode = ConnectionMode::Local;
        assert!(p.effective(true).midi, "MIDI is a cable, allowed locally");
    }

    #[test]
    fn escapes() {
        assert_eq!(unescape("GO\\r\\n"), b"GO\r\n".to_vec());
        assert_eq!(unescape("\\xFF\\x01A"), vec![0xFF, 0x01, b'A']);
        assert_eq!(unescape("a\\qb"), b"a\\qb".to_vec());
        assert_eq!(unescape("end\\x4"), b"end\\x4".to_vec());
    }

    #[test]
    fn older_workspaces_get_a_local_profile() {
        let p: ConnectionProfile = serde_json::from_str("{\"mode\":\"dmx\"}").unwrap();
        assert_eq!(p.mode, ConnectionMode::Dmx);
        assert!(p.custom.is_empty() && p.dmx_out.rate == 30);
    }
}
