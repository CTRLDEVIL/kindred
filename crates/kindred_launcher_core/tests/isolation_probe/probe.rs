use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::time::Duration;

fn main() {
    let mut report = String::new();
    let mut say = |line: String| {
        println!("{line}");
        writeln!(report, "{line}").unwrap();
    };
    for host in ["ops2-pc-auth.prod.demonware.net", "example.com"] {
        match (host, 443).to_socket_addrs() {
            Ok(found) => say(format!("resolve {host} ok {:?}", found.collect::<Vec<_>>())),
            Err(error) => say(format!("resolve {host} failed {error}")),
        }
    }
    match TcpStream::connect_timeout(&"1.1.1.1:443".parse().unwrap(), Duration::from_secs(3)) {
        Ok(_) => say("tcp 1.1.1.1:443 connected".to_owned()),
        Err(error) => say(format!("tcp 1.1.1.1:443 failed {error}")),
    }
    let udp = UdpSocket::bind("0.0.0.0:0").unwrap();
    say(format!("udp 8.8.8.8:3074 send {:?}", udp.send_to(b"ping", "8.8.8.8:3074").map_err(|e| e.to_string())));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        let (mut peer, _) = listener.accept().unwrap();
        let mut buffer = [0u8; 4];
        peer.read_exact(&mut buffer).unwrap();
        peer.write_all(&buffer).unwrap();
    });
    let mut client = TcpStream::connect(address).unwrap();
    client.write_all(b"echo").unwrap();
    let mut back = [0u8; 4];
    client.read_exact(&mut back).unwrap();
    say(format!("loopback echo {}", String::from_utf8_lossy(&back)));
    std::fs::write(std::env::args().nth(1).unwrap(), report).unwrap();
}
