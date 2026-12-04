// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! Custom connection endpoints: raw messages over UDP, TCP or a serial port (relay boards,
//! Arduino bridges, projectors, other show software). Sends run on a background thread so a
//! slow TCP connection or serial port never holds up the show; results come back to the
//! Venue tab's status lights and the message monitor.

use stagecraft_showcontrol::connections::{unescape, CustomEndpoint, EndpointKind};
use std::io::Write;
use std::net::{TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// (endpoint name, worked?, what happened)
pub type Results = Arc<Mutex<Vec<(String, bool, String)>>>;

fn serial_path(name: &str) -> String {
    if cfg!(windows) && name.to_uppercase().starts_with("COM") {
        format!(r"\\.\{name}")
    } else {
        name.to_string()
    }
}

/// Send bytes to an endpoint now (blocking, short time-outs).
pub fn send_now(ep: &CustomEndpoint, bytes: &[u8]) -> Result<String, String> {
    match ep.kind {
        EndpointKind::Udp => {
            let addr = (ep.address.trim(), ep.port).to_socket_addrs().map_err(|e| format!("{}: {e}", ep.address))?.find(|a| a.is_ipv4()).ok_or("no IPv4 address")?;
            let s = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
            let _ = s.set_broadcast(true);
            s.send_to(bytes, addr).map_err(|e| e.to_string())?;
            Ok(format!("{} bytes → {addr} (UDP)", bytes.len()))
        }
        EndpointKind::Tcp => {
            let addr = (ep.address.trim(), ep.port).to_socket_addrs().map_err(|e| format!("{}: {e}", ep.address))?.next().ok_or("no address")?;
            let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(1500)).map_err(|e| format!("{addr}: {e}"))?;
            s.set_write_timeout(Some(Duration::from_millis(1500))).ok();
            s.write_all(bytes).map_err(|e| e.to_string())?;
            Ok(format!("{} bytes → {addr} (TCP)", bytes.len()))
        }
        EndpointKind::Serial => {
            let mut f = std::fs::OpenOptions::new().write(true).open(serial_path(ep.address.trim())).map_err(|e| format!("{}: {e}", ep.address))?;
            f.write_all(bytes).map_err(|e| e.to_string())?;
            Ok(format!("{} bytes → {}", bytes.len(), ep.address))
        }
    }
}

/// Send a typed message (with \r \n \xNN escapes) on a background thread.
pub fn send(ep: &CustomEndpoint, message: &str, results: &Results) {
    let ep = ep.clone();
    let bytes = unescape(message);
    let results = results.clone();
    std::thread::spawn(move || {
        let r = send_now(&ep, &bytes);
        let entry = match r {
            Ok(m) => (ep.name.clone(), true, m),
            Err(e) => (ep.name.clone(), false, e),
        };
        results.lock().unwrap().push(entry);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn udp_and_tcp_endpoints_deliver() {
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_read_timeout(Some(Duration::from_millis(800))).unwrap();
        let ep = CustomEndpoint { name: "u".into(), kind: EndpointKind::Udp, address: "127.0.0.1".into(), port: rx.local_addr().unwrap().port(), enabled: true, test_message: String::new() };
        send_now(&ep, &unescape("GO\\r")).unwrap();
        let mut b = [0u8; 16];
        let (n, _) = rx.recv_from(&mut b).unwrap();
        assert_eq!(&b[..n], b"GO\r");

        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let h = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut v = Vec::new();
            s.read_to_end(&mut v).unwrap();
            v
        });
        let ep = CustomEndpoint { kind: EndpointKind::Tcp, port, ..ep };
        send_now(&ep, b"RELAY 1 ON\n").unwrap();
        assert_eq!(h.join().unwrap(), b"RELAY 1 ON\n");
        // A port nobody listens on fails cleanly.
        let bad = CustomEndpoint { kind: EndpointKind::Serial, address: "no-such-port-xyz".into(), ..ep };
        assert!(send_now(&bad, b"x").is_err());
    }
}
