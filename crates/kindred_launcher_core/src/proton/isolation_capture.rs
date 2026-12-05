use std::io;
use std::net::{Ipv4Addr, Ipv6Addr};

use rustix::net::{AddressFamily, RecvFlags, SocketType, eth, recv, socket};

const PROTOCOL_ICMP: u8 = 1;
const PROTOCOL_TCP: u8 = 6;
const PROTOCOL_UDP: u8 = 17;
const IPV4_MIN_HEADER: usize = 20;
const IPV6_HEADER: usize = 40;
const TCP_FLAGS_OFFSET: usize = 13;
const TCP_SYN: u8 = 0x02;
const TCP_ACK: u8 = 0x10;
const PACKET_BUFFER: usize = 65_536;
const IPV6_MULTICAST_PREFIX: u8 = 0xff;

/// Starts a capture thread on a packet socket that sees outgoing packets of every interface and
/// logs each one sent toward a non-loopback address. Only the dummy interface can carry such
/// packets, and nothing is attached to it, so the packets are seen and dropped.
pub fn start_capture(log: impl Fn(&str) + Send + 'static) -> io::Result<()> {
    let sock = socket(AddressFamily::PACKET, SocketType::DGRAM, Some(eth::ALL))?;
    std::thread::spawn(move || {
        let mut buffer = vec![0u8; PACKET_BUFFER];
        while let Ok((length, _)) = recv(&sock, &mut buffer[..], RecvFlags::empty()) {
            let packet = &buffer[..length];
            let line = match packet.first().map(|first| first >> 4) {
                Some(4) => describe_ipv4_packet(packet),
                Some(6) => describe_ipv6_packet(packet),
                _ => None,
            };
            if let Some(line) = line {
                log(&line);
            }
        }
    });
    Ok(())
}

pub fn describe_ipv4_packet(packet: &[u8]) -> Option<String> {
    if packet.len() < IPV4_MIN_HEADER || packet[0] >> 4 != 4 {
        return None;
    }
    let destination = Ipv4Addr::new(packet[16], packet[17], packet[18], packet[19]);
    if destination.is_loopback() {
        return None;
    }
    let header = usize::from(packet[0] & 0x0f) * 4;
    describe(packet[9], packet.get(header..)?, &destination.to_string())
}

pub fn describe_ipv6_packet(packet: &[u8]) -> Option<String> {
    if packet.len() < IPV6_HEADER || packet[0] >> 4 != 6 {
        return None;
    }
    let octets: [u8; 16] = packet[24..40].try_into().ok()?;
    let destination = Ipv6Addr::from(octets);
    let link_local = octets[0] == 0xfe && octets[1] & 0xc0 == 0x80;
    if destination.is_loopback() || octets[0] == IPV6_MULTICAST_PREFIX || link_local {
        return None;
    }
    describe(
        packet[6],
        &packet[IPV6_HEADER..],
        &format!("[{destination}]"),
    )
}

fn describe(protocol: u8, payload: &[u8], destination: &str) -> Option<String> {
    let port = || Some(u16::from_be_bytes([*payload.get(2)?, *payload.get(3)?]));
    match protocol {
        PROTOCOL_TCP => {
            let flags = *payload.get(TCP_FLAGS_OFFSET)?;
            if flags & TCP_SYN == 0 || flags & TCP_ACK != 0 {
                return None;
            }
            Some(format!("tcp connect {destination}:{}", port()?))
        }
        PROTOCOL_UDP => Some(format!("udp send {destination}:{}", port()?)),
        PROTOCOL_ICMP => Some(format!("icmp to {destination}")),
        other => Some(format!("ip protocol {other} to {destination}")),
    }
}
