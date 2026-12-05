use std::net::{IpAddr, UdpSocket};

use crate::proton::NameMap;

const HEADER_LEN: usize = 12;
const TYPE_A: u16 = 1;
const TYPE_AAAA: u16 = 28;
const CLASS_IN: u16 = 1;
const RESPONSE_FLAG: u16 = 0x8000;
const RECURSION_DESIRED_FLAG: u16 = 0x0100;
const RECURSION_AVAILABLE_FLAG: u16 = 0x0080;
const RCODE_NXDOMAIN: u16 = 3;
const ANSWER_TTL_SECONDS: u32 = 60;
const NAME_POINTER_TO_QUESTION: [u8; 2] = [0xC0, 0x0C];
const MAX_DATAGRAM: usize = 512;

pub fn serve(socket: UdpSocket, names: NameMap, log: impl Fn(&str) + Send + 'static) {
    let mut buffer = [0u8; MAX_DATAGRAM];
    while let Ok((length, peer)) = socket.recv_from(&mut buffer) {
        if let Some((response, line)) = answer_query(&buffer[..length], &names) {
            log(&line);
            let _ = socket.send_to(&response, peer);
        }
    }
}

/// Answers one DNS query from the name map: mapped names get their loopback addresses, everything
/// else gets NXDOMAIN. Returns the response and the log line, or `None` for a datagram that is not
/// a single-question query.
pub fn answer_query(query: &[u8], names: &NameMap) -> Option<(Vec<u8>, String)> {
    if query.len() < HEADER_LEN || u16::from_be_bytes([query[4], query[5]]) != 1 {
        return None;
    }
    let (name, question_end) = read_name(query)?;
    let question = query.get(HEADER_LEN..question_end + 4)?;
    let record_type = u16::from_be_bytes([query[question_end], query[question_end + 1]]);
    let addresses: Vec<IpAddr> = names
        .lookup(&name)
        .into_iter()
        .filter(|address| match record_type {
            TYPE_A => address.is_ipv4(),
            TYPE_AAAA => address.is_ipv6(),
            _ => false,
        })
        .collect();
    let known = !names.lookup(&name).is_empty();
    let rcode = if known { 0 } else { RCODE_NXDOMAIN };
    let flags = RESPONSE_FLAG
        | RECURSION_AVAILABLE_FLAG
        | (u16::from_be_bytes([query[2], query[3]]) & RECURSION_DESIRED_FLAG)
        | rcode;
    let mut response = Vec::with_capacity(MAX_DATAGRAM);
    response.extend_from_slice(&query[0..2]);
    response.extend_from_slice(&flags.to_be_bytes());
    response.extend_from_slice(&1u16.to_be_bytes());
    response.extend_from_slice(&u16::try_from(addresses.len()).ok()?.to_be_bytes());
    response.extend_from_slice(&[0, 0, 0, 0]);
    response.extend_from_slice(question);
    for address in &addresses {
        response.extend_from_slice(&NAME_POINTER_TO_QUESTION);
        response.extend_from_slice(&record_type.to_be_bytes());
        response.extend_from_slice(&CLASS_IN.to_be_bytes());
        response.extend_from_slice(&ANSWER_TTL_SECONDS.to_be_bytes());
        match address {
            IpAddr::V4(v4) => {
                response.extend_from_slice(&4u16.to_be_bytes());
                response.extend_from_slice(&v4.octets());
            }
            IpAddr::V6(v6) => {
                response.extend_from_slice(&16u16.to_be_bytes());
                response.extend_from_slice(&v6.octets());
            }
        }
    }
    let outcome = if !known {
        "NXDOMAIN".to_owned()
    } else if addresses.is_empty() {
        "no records of that type".to_owned()
    } else {
        addresses
            .iter()
            .map(IpAddr::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    };
    Some((
        response,
        format!("dns {} {name} -> {outcome}", type_label(record_type)),
    ))
}

fn read_name(query: &[u8]) -> Option<(String, usize)> {
    let mut position = HEADER_LEN;
    let mut labels = Vec::new();
    loop {
        let length = usize::from(*query.get(position)?);
        if length == 0 {
            return Some((labels.join("."), position + 1));
        }
        if length > 63 {
            return None;
        }
        let label = query.get(position + 1..position + 1 + length)?;
        labels.push(String::from_utf8_lossy(label).into_owned());
        position += 1 + length;
    }
}

fn type_label(record_type: u16) -> String {
    match record_type {
        TYPE_A => "A".to_owned(),
        TYPE_AAAA => "AAAA".to_owned(),
        other => format!("type {other}"),
    }
}
