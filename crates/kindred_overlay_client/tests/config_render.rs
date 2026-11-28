use kindred_overlay_client::{Hotkey, OverlayConfig, Renderer};

#[test]
fn empty_config_renders_nothing() {
    assert_eq!(OverlayConfig::new().render(), "");
}

#[test]
fn every_key_renders_in_the_dll_format() {
    let config = OverlayConfig::new()
        .renderer(Renderer::Dx12)
        .log("kindred_hosted.log")
        .hotkey(Hotkey::F4)
        .mute_xinput(true);
    assert_eq!(
        config.render(),
        "renderer=dx12\nlog=kindred_hosted.log\nhotkey=F4\nmute_xinput=1\n"
    );
}

#[test]
fn unmuted_xinput_renders_zero() {
    assert_eq!(
        OverlayConfig::new().mute_xinput(false).render(),
        "mute_xinput=0\n"
    );
}

#[test]
fn renderer_and_hotkey_names_match_the_dll() {
    assert_eq!(Renderer::Auto.name(), "auto");
    assert_eq!(Renderer::Dx11.name(), "dx11");
    assert_eq!(Hotkey::default().name(), "Insert");
    assert_eq!(Hotkey::Tilde.name(), "Tilde");
    assert_eq!(Hotkey::PageDown.name(), "PageDown");
}

#[test]
fn newlines_in_the_log_path_cannot_inject_keys() {
    let config = OverlayConfig::new().log("a.log\nhotkey=F1");
    assert_eq!(config.render(), "log=a.loghotkey=F1\n");
}
