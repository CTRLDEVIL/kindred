use std::io;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::thread::{self, JoinHandle};

const LOOPBACK_HOST: &str = "127.0.0.1";

/// Serves a loopback listener inside the isolated namespace by relaying each connection to the
/// Unix socket at `socket`. Unix sockets are reached by path, not by network namespace, so this is
/// the only way out; the thread ends when the listener fails.
pub fn forward_loopback_to_socket(listener: TcpListener, socket: PathBuf) -> JoinHandle<()> {
    thread::spawn(move || {
        for tcp in listener.incoming().flatten() {
            let socket = socket.clone();
            thread::spawn(move || {
                if let Ok(unix) = UnixStream::connect(socket) {
                    let _ = splice(&tcp, &unix);
                }
            });
        }
    })
}

/// The launcher's end of the relay: connects each connection that arrives on its Unix socket to
/// the launcher's own loopback listener at `port`.
pub fn bridge_socket_to_loopback(listener: UnixListener, port: u16) -> JoinHandle<()> {
    thread::spawn(move || {
        for unix in listener.incoming().flatten() {
            thread::spawn(move || {
                if let Ok(tcp) = TcpStream::connect((LOOPBACK_HOST, port)) {
                    let _ = splice(&tcp, &unix);
                }
            });
        }
    })
}

fn splice(tcp: &TcpStream, unix: &UnixStream) -> io::Result<()> {
    tcp.set_nodelay(true)?;
    let (mut tcp_in, mut unix_out) = (tcp.try_clone()?, unix.try_clone()?);
    let upstream = thread::spawn(move || {
        let _ = io::copy(&mut tcp_in, &mut unix_out);
        let _ = unix_out.shutdown(Shutdown::Write);
    });
    let (mut unix_in, mut tcp_out) = (unix.try_clone()?, tcp.try_clone()?);
    let _ = io::copy(&mut unix_in, &mut tcp_out);
    let _ = tcp_out.shutdown(Shutdown::Write);
    let _ = upstream.join();
    Ok(())
}
