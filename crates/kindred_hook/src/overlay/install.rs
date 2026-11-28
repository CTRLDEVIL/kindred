use hudhook::hooks::dx11::ImguiDx11Hooks;
use hudhook::hooks::dx12::ImguiDx12Hooks;
use hudhook::{Hooks, Hudhook};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::Sleep;

use crate::build_gate::{GateError, PeIdentity, VerifiedBuild};
use crate::diagnostics::log_line;
use crate::hosted_config::RendererChoice;
use crate::menu_view::set_menu_theme;
use crate::overlay::render_loop::MenuOverlay;
use crate::overlay::xinput_hook;
use crate::overlay::{
    OverlayGame, RENDERER_POLL_ATTEMPTS, RENDERER_POLL_INTERVAL_MS, SETTLE_AFTER_RENDERER_LOADED_MS,
};
use crate::overlay_input::InputOptions;

pub struct OverlayConfig<G> {
    pub supported_builds: &'static [PeIdentity],
    pub on_build_verified: fn(VerifiedBuild),
    pub make_game: fn(&Result<VerifiedBuild, GateError>) -> G,
}

pub fn install_when_renderer_ready<G: OverlayGame>(config: &OverlayConfig<G>) {
    if !wait_for_renderer_dll(windows_sys::w!("d3d11.dll")) {
        log_line("overlay: d3d11.dll never loaded, no overlay");
        return;
    }
    let gate = VerifiedBuild::verify(config.supported_builds);
    match &gate {
        Ok(build) => log_line(&format!(
            "build gate: pass, base {:#x}, heap sample {:#x}",
            build.module_base(),
            Box::into_raw(Box::new(0_u8)) as usize
        )),
        Err(error) => log_line(&format!("build gate: FAIL ({error})")),
    }
    if let Ok(build) = gate {
        (config.on_build_verified)(build);
    }
    let game = (config.make_game)(&gate);
    let input = game.input_options();
    apply_hooks::<ImguiDx11Hooks, G>(game, Some(gate), input, "DX11");
}

pub fn install_hosted<G: OverlayGame>(
    renderer: RendererChoice,
    supported_builds: Option<&'static [PeIdentity]>,
    input: InputOptions,
    make_game: fn() -> G,
) {
    let Some(use_dx12) = wait_for_chosen_renderer(renderer) else {
        log_line("overlay: no renderer dll loaded, no overlay");
        return;
    };
    let gate = supported_builds.map(VerifiedBuild::verify);
    if let Some(Err(error)) = &gate {
        log_line(&format!("build gate: FAIL ({error})"));
    }
    let game = make_game();
    if use_dx12 {
        apply_hooks::<ImguiDx12Hooks, G>(game, gate, input, "DX12");
    } else {
        apply_hooks::<ImguiDx11Hooks, G>(game, gate, input, "DX11");
    }
}

fn apply_hooks<H: Hooks + 'static, G: OverlayGame>(
    game: G,
    gate: Option<Result<VerifiedBuild, GateError>>,
    input: InputOptions,
    label: &str,
) {
    set_menu_theme(game.theme());
    if input.mute_xinput {
        xinput_hook::install_when_loaded();
    }
    let applied = Hudhook::builder()
        .with::<H>(MenuOverlay::new(game, gate, input))
        .build()
        .apply();
    match applied {
        Ok(()) => log_line(&format!("overlay: {label} hooks applied")),
        Err(status) => log_line(&format!("overlay: {label} hooks failed ({status:?})")),
    }
}

fn wait_for_chosen_renderer(renderer: RendererChoice) -> Option<bool> {
    match renderer {
        RendererChoice::Dx11 => {
            wait_for_renderer_dll(windows_sys::w!("d3d11.dll")).then_some(false)
        }
        RendererChoice::Dx12 => wait_for_renderer_dll(windows_sys::w!("d3d12.dll")).then_some(true),
        RendererChoice::Auto => {
            for _ in 0..RENDERER_POLL_ATTEMPTS {
                if renderer_dll_loaded(windows_sys::w!("d3d12.dll")) {
                    settle_after_renderer_loaded();
                    return Some(true);
                }
                if renderer_dll_loaded(windows_sys::w!("d3d11.dll")) {
                    settle_after_renderer_loaded();
                    return Some(false);
                }
                sleep_poll_interval();
            }
            None
        }
    }
}

fn wait_for_renderer_dll(name: *const u16) -> bool {
    for _ in 0..RENDERER_POLL_ATTEMPTS {
        if renderer_dll_loaded(name) {
            settle_after_renderer_loaded();
            return true;
        }
        sleep_poll_interval();
    }
    false
}

fn renderer_dll_loaded(name: *const u16) -> bool {
    #[expect(
        unsafe_code,
        reason = "asks the loader whether the renderer dll is mapped yet"
    )]
    // SAFETY: every caller passes a static NUL-terminated UTF-16 string.
    let handle = unsafe { GetModuleHandleW(name) };
    !handle.is_null()
}

fn settle_after_renderer_loaded() {
    #[expect(unsafe_code, reason = "sleeps this thread only")]
    // SAFETY: Sleep has no preconditions.
    unsafe {
        Sleep(SETTLE_AFTER_RENDERER_LOADED_MS)
    };
}

fn sleep_poll_interval() {
    #[expect(unsafe_code, reason = "sleeps this thread only")]
    // SAFETY: Sleep has no preconditions.
    unsafe {
        Sleep(RENDERER_POLL_INTERVAL_MS)
    };
}
