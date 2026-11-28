use kindred_hook::hosted_config::{HostedSettings, RendererChoice};

#[test]
fn empty_config_is_auto_with_no_log() {
    let settings = HostedSettings::parse(b"").unwrap();
    assert_eq!(settings, HostedSettings::default());
    assert_eq!(settings.renderer, RendererChoice::Auto);
}

#[test]
fn renderer_and_log_lines_are_read() {
    let settings = HostedSettings::parse(b"renderer=dx12\nlog = C:\\k.log\n").unwrap();
    assert_eq!(settings.renderer, RendererChoice::Dx12);
    assert_eq!(settings.log_path.as_deref(), Some("C:\\k.log"));
}

#[test]
fn bad_lines_are_refused() {
    assert!(HostedSettings::parse(b"renderer=vulkan").is_err());
    assert!(HostedSettings::parse(b"nonsense").is_err());
    assert!(HostedSettings::parse(b"x=1").is_err());
    assert!(HostedSettings::parse(&[0xff, 0xfe]).is_err());
}
