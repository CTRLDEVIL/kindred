use std::collections::HashMap;
use std::io::{Cursor, Read, Write};
use std::net::TcpListener;
use std::path::Path;

use ed25519_dalek::{Signer, SigningKey};
use kindred_launcher_core::setup::{CommandSpec, CommandWrapper, SetupContext};
use sha2::{Digest, Sha256};

pub const FAKE_CHILD: &str = env!("CARGO_BIN_EXE_kindred_fake_setup_child");
pub const TEST_PLATFORM: &str = "windows";

pub fn sha_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn signing_key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

pub fn public_key_hex(seed: u8) -> String {
    signing_key(seed)
        .verifying_key()
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn zip_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in entries {
        writer
            .start_file(*name, zip::write::SimpleFileOptions::default())
            .expect("entry starts");
        writer.write_all(data).expect("entry writes");
    }
    writer.finish().expect("zip finishes").into_inner()
}

pub fn manifest_json(version: &str, files: &[(&str, &str, &str, &[u8])]) -> Vec<u8> {
    let entries: Vec<String> = files
        .iter()
        .map(|(name, kind, platform, bytes)| {
            format!(
                r#"{{"name":"{name}","kind":"{kind}","platform":"{platform}","size":{},"sha256":"{}"}}"#,
                bytes.len(),
                sha_of(bytes)
            )
        })
        .collect();
    format!(
        r#"{{"channel":"release","commit":"abc1234","version":"{version}","files":[{}]}}"#,
        entries.join(",")
    )
    .into_bytes()
}

pub fn write_signed_release(
    dir: &Path,
    seed: u8,
    version: &str,
    files: &[(&str, &str, &str, &[u8])],
) -> Vec<u8> {
    std::fs::create_dir_all(dir).expect("release dir creates");
    for (name, _, _, bytes) in files {
        std::fs::write(dir.join(name), bytes).expect("release file writes");
    }
    let manifest = manifest_json(version, files);
    std::fs::write(dir.join("manifest.json"), &manifest).expect("manifest writes");
    std::fs::write(
        dir.join("manifest.json.sig"),
        signing_key(seed).sign(&manifest).to_bytes(),
    )
    .expect("signature writes");
    manifest
}

pub fn context_in(dir: &Path) -> SetupContext {
    let game_dir = dir.join("game");
    std::fs::create_dir_all(&game_dir).expect("game dir creates");
    SetupContext::new(game_dir, dir.join("work"), "kindred-test")
}

pub fn command_spec(id: &str, args: &[&str]) -> CommandSpec {
    CommandSpec {
        id: id.to_owned(),
        title: format!("Command {id}"),
        program: FAKE_CHILD.to_owned(),
        args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        env: Vec::new(),
        done_marker: None,
        done_key: None,
        wrapper: CommandWrapper::None,
    }
}

pub fn serve(files: Vec<(String, Vec<u8>)>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("loopback binds");
    let port = listener.local_addr().expect("address known").port();
    let table: HashMap<String, Vec<u8>> = files.into_iter().collect();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut request = Vec::new();
            let mut byte = [0u8; 1];
            while !request.ends_with(b"\r\n\r\n") {
                match stream.read(&mut byte) {
                    Ok(1) => request.push(byte[0]),
                    _ => break,
                }
            }
            let text = String::from_utf8_lossy(&request).into_owned();
            let target = text.split_whitespace().nth(1).unwrap_or("/");
            let path = target.split('?').next().unwrap_or("/");
            let (status, body) = match table.get(path) {
                Some(body) => ("200 OK", body.clone()),
                None => ("404 Not Found", Vec::new()),
            };
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
        }
    });
    format!("http://127.0.0.1:{port}")
}
