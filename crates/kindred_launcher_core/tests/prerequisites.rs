use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use kindred_launcher_core::prerequisites::{
    ArchiveMember, Artifact, InstallOutcome, Payload, Prerequisite, PrerequisiteError, Requirement,
    STATE_DIR_NAME, Status, copy_verified, install_from_file, status,
};
use sha2::{Digest, Sha256};

use crate::scratch::fresh_dir;

fn sha_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn zip_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in entries {
        writer
            .start_file(*name, zip::write::SimpleFileOptions::default())
            .expect("entry starts");
        writer.write_all(data).expect("entry writes");
    }
    writer.finish().expect("zip finishes").into_inner()
}

fn write_fixture(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, bytes).expect("fixture writes");
    path
}

fn nupkg_prerequisite(archive: &[u8]) -> Prerequisite {
    Prerequisite {
        id: "agility-sdk".to_string(),
        title: "D3D12 Agility SDK".to_string(),
        licence_notice: "Microsoft D3D12 Agility SDK licence".to_string(),
        requirement: Requirement::Required,
        artifact: Artifact {
            url: "https://example.invalid/agility.nupkg".to_string(),
            sha256: sha_of(archive),
            size: Some(archive.len() as u64),
            payload: Payload::Archive {
                members: vec![
                    ArchiveMember {
                        name_in_archive: "build/native/bin/x64/D3D12Core.dll".to_string(),
                        destination: "D3D12/D3D12Core.dll".to_string(),
                    },
                    ArchiveMember {
                        name_in_archive: "build/native/bin/x64/d3d12SDKLayers.dll".to_string(),
                        destination: "D3D12/d3d12SDKLayers.dll".to_string(),
                    },
                ],
            },
        },
    }
}

fn nupkg_fixture() -> Vec<u8> {
    zip_bytes(&[
        ("build/native/bin/x64/D3D12Core.dll", b"core"),
        ("build/native/bin/x64/d3d12SDKLayers.dll", b"layers"),
        ("[Content_Types].xml", b"<xml/>"),
    ])
}

#[test]
fn installs_named_members_from_a_nupkg_and_is_idempotent() {
    let dir = fresh_dir("prereq_nupkg");
    let archive = nupkg_fixture();
    let downloaded = write_fixture(&dir, "agility.nupkg", &archive);
    let base = dir.join("base");
    let prerequisite = nupkg_prerequisite(&archive);
    assert_eq!(status(&prerequisite, &base), Status::NotInstalled);
    assert_eq!(
        install_from_file(&prerequisite, &base, &downloaded).expect("installs"),
        InstallOutcome::Installed
    );
    assert_eq!(
        std::fs::read(base.join("D3D12/D3D12Core.dll")).unwrap(),
        b"core"
    );
    assert!(!base.join("[Content_Types].xml").exists());
    assert_eq!(status(&prerequisite, &base), Status::Installed);
    assert_eq!(
        install_from_file(&prerequisite, &base, &downloaded).expect("second run"),
        InstallOutcome::AlreadyInstalled
    );
}

#[test]
fn a_deleted_file_makes_it_not_installed_again() {
    let dir = fresh_dir("prereq_deleted");
    let archive = nupkg_fixture();
    let downloaded = write_fixture(&dir, "a.nupkg", &archive);
    let base = dir.join("base");
    let prerequisite = nupkg_prerequisite(&archive);
    install_from_file(&prerequisite, &base, &downloaded).expect("installs");
    std::fs::remove_file(base.join("D3D12/D3D12Core.dll")).unwrap();
    assert_eq!(status(&prerequisite, &base), Status::NotInstalled);
}

#[test]
fn refuses_an_archive_whose_hash_differs() {
    let dir = fresh_dir("prereq_mismatch");
    let archive = nupkg_fixture();
    let other = zip_bytes(&[("build/native/bin/x64/D3D12Core.dll", b"evil")]);
    let downloaded = write_fixture(&dir, "a.nupkg", &other);
    let base = dir.join("base");
    let result = install_from_file(&nupkg_prerequisite(&archive), &base, &downloaded);
    assert!(matches!(result, Err(PrerequisiteError::HashMismatch(_))));
    assert!(!base.join("D3D12/D3D12Core.dll").exists());
}

#[test]
fn reports_a_member_the_archive_lacks() {
    let dir = fresh_dir("prereq_missing_member");
    let archive = zip_bytes(&[("build/native/bin/x64/D3D12Core.dll", b"core")]);
    let downloaded = write_fixture(&dir, "a.nupkg", &archive);
    let result = install_from_file(
        &nupkg_prerequisite(&archive),
        &dir.join("base"),
        &downloaded,
    );
    assert!(matches!(
        result,
        Err(PrerequisiteError::MissingMember { .. })
    ));
}

#[test]
fn a_plain_file_artifact_is_placed_at_its_destination() {
    let dir = fresh_dir("prereq_file");
    let bytes = b"loader dll";
    let downloaded = write_fixture(&dir, "loader.dll", bytes);
    let prerequisite = Prerequisite {
        id: "amd-loader".to_string(),
        title: "AMD loader".to_string(),
        licence_notice: "AMD licence".to_string(),
        requirement: Requirement::OptIn,
        artifact: Artifact {
            url: "https://example.invalid/loader.dll".to_string(),
            sha256: sha_of(bytes).to_ascii_uppercase(),
            size: None,
            payload: Payload::File {
                destination: "amd/amd_fidelityfx_loader_dx12.dll".to_string(),
            },
        },
    };
    let base = dir.join("base");
    install_from_file(&prerequisite, &base, &downloaded).expect("installs");
    assert_eq!(
        std::fs::read(base.join("amd/amd_fidelityfx_loader_dx12.dll")).unwrap(),
        bytes
    );
    assert_eq!(status(&prerequisite, &base), Status::Installed);
}

fn single_file_prerequisite(pinned: &[u8]) -> Prerequisite {
    Prerequisite {
        id: "runtime-dll".to_string(),
        title: "Runtime DLL".to_string(),
        licence_notice: "Runtime licence".to_string(),
        requirement: Requirement::Required,
        artifact: Artifact {
            url: "https://example.invalid/runtime.dll".to_string(),
            sha256: sha_of(pinned),
            size: Some(pinned.len() as u64),
            payload: Payload::File {
                destination: "bin/runtime.dll".to_string(),
            },
        },
    }
}

#[test]
fn a_matching_file_without_a_record_is_adopted_and_recorded() {
    let base = fresh_dir("prereq_adopt");
    let bytes = b"runtime bytes";
    let prerequisite = single_file_prerequisite(bytes);
    std::fs::create_dir_all(base.join("bin")).unwrap();
    std::fs::write(base.join("bin/runtime.dll"), bytes).unwrap();
    assert_eq!(status(&prerequisite, &base), Status::Installed);
    let record = base.join(STATE_DIR_NAME).join("runtime-dll.sha256");
    assert_eq!(std::fs::read_to_string(&record).unwrap(), sha_of(bytes));
    assert_eq!(
        install_from_file(&prerequisite, &base, &base.join("bin/runtime.dll")).expect("checks"),
        InstallOutcome::AlreadyInstalled
    );
}

#[test]
fn a_file_that_does_not_match_the_pin_is_left_alone_and_missing() {
    let base = fresh_dir("prereq_no_adopt");
    let prerequisite = single_file_prerequisite(b"the pinned bytes");
    std::fs::create_dir_all(base.join("bin")).unwrap();
    std::fs::write(base.join("bin/runtime.dll"), b"someone else's bytes").unwrap();
    assert_eq!(status(&prerequisite, &base), Status::NotInstalled);
    assert_eq!(status(&prerequisite, &base), Status::NotInstalled);
    assert_eq!(
        std::fs::read(base.join("bin/runtime.dll")).unwrap(),
        b"someone else's bytes"
    );
    assert!(!base.join(STATE_DIR_NAME).exists());
}

#[test]
fn copy_verified_streams_and_accepts_a_matching_hash() {
    let dir = fresh_dir("prereq_copy_ok");
    let bytes = vec![7u8; 200_000];
    let target = dir.join("out.bin");
    let mut seen = 0;
    copy_verified(
        Cursor::new(bytes.clone()),
        &target,
        "blob",
        &sha_of(&bytes),
        Some(bytes.len() as u64),
        &mut |written| seen = written,
    )
    .expect("verifies");
    assert_eq!(seen, bytes.len() as u64);
    assert_eq!(std::fs::read(&target).unwrap(), bytes);
}

#[test]
fn copy_verified_deletes_the_file_on_a_hash_or_size_mismatch() {
    let dir = fresh_dir("prereq_copy_bad");
    let bytes = b"payload".to_vec();
    let wrong_hash = dir.join("wrong_hash.bin");
    let result = copy_verified(
        Cursor::new(bytes.clone()),
        &wrong_hash,
        "blob",
        &sha_of(b"other"),
        None,
        &mut |_| {},
    );
    assert!(matches!(result, Err(PrerequisiteError::HashMismatch(_))));
    assert!(!wrong_hash.exists());
    let wrong_size = dir.join("wrong_size.bin");
    let result = copy_verified(
        Cursor::new(bytes.clone()),
        &wrong_size,
        "blob",
        &sha_of(&bytes),
        Some(1),
        &mut |_| {},
    );
    assert!(matches!(result, Err(PrerequisiteError::HashMismatch(_))));
    assert!(!wrong_size.exists());
}

#[test]
fn validation_rejects_escaping_destinations_and_bad_hashes() {
    let archive = nupkg_fixture();
    let mut escaping = nupkg_prerequisite(&archive);
    escaping.artifact.payload = Payload::File {
        destination: "../outside.dll".to_string(),
    };
    assert!(escaping.validate().is_err());
    let mut absolute = nupkg_prerequisite(&archive);
    absolute.artifact.payload = Payload::File {
        destination: "/etc/passwd".to_string(),
    };
    assert!(absolute.validate().is_err());
    let mut short_hash = nupkg_prerequisite(&archive);
    short_hash.artifact.sha256 = "abc".to_string();
    assert!(short_hash.validate().is_err());
    let mut plain_http = nupkg_prerequisite(&archive);
    plain_http.artifact.url = "http://example.invalid/a".to_string();
    assert!(plain_http.validate().is_err());
    assert!(nupkg_prerequisite(&archive).validate().is_ok());
}

#[test]
fn a_gta_vi_style_manifest_validates() {
    let streamline = Prerequisite {
        id: "nvidia-streamline".to_string(),
        title: "NVIDIA Streamline 2.14.16 (DLSS, frame generation)".to_string(),
        licence_notice: "NVIDIA RTX SDKs licence, shown before the 263 MB download".to_string(),
        requirement: Requirement::OptIn,
        artifact: Artifact {
            url: "https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip".to_string(),
            sha256: "32041e51db0cab709a271b72a352281b690c2abbd669a827809401a5dd23956b".to_string(),
            size: Some(276_016_170),
            payload: Payload::Archive {
                members: ["sl.interposer.dll", "sl.common.dll", "sl.dlss_g.dll", "nvngx_dlssg.dll"]
                    .iter()
                    .map(|name| ArchiveMember {
                        name_in_archive: format!("bin/x64/{name}"),
                        destination: format!("nvidia-sdk/Streamline/bin/x64/{name}"),
                    })
                    .collect(),
            },
        },
    };
    let amd_loader = Prerequisite {
        id: "amd-fidelityfx-loader".to_string(),
        title: "AMD FidelityFX loader (FSR 3 frame generation)".to_string(),
        licence_notice: "AMD FidelityFX SDK licence".to_string(),
        requirement: Requirement::OptIn,
        artifact: Artifact {
            url: "https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/v2.4.0/Kits/FidelityFX/signedbin/amd_fidelityfx_loader_dx12.dll".to_string(),
            sha256: "E2191D3C0828BE45EB8AFFD4E3EC0378F2293ADC345B772A7170EDCF3B021ECB".to_string(),
            size: None,
            payload: Payload::File {
                destination: "amd-sdk/FidelityFX/bin/amd_fidelityfx_loader_dx12.dll".to_string(),
            },
        },
    };
    streamline.validate().expect("streamline validates");
    amd_loader.validate().expect("amd validates");
}
