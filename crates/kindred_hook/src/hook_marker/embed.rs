pub const fn marker_bytes<const LEN: usize>(text: &str) -> [u8; LEN] {
    let source = text.as_bytes();
    let mut bytes = [0u8; LEN];
    let mut index = 0;
    while index < LEN {
        bytes[index] = source[index];
        index += 1;
    }
    bytes
}

#[macro_export]
macro_rules! embed_hook_marker {
    ($game_id:expr, $build_commit:expr) => {
        const _: () = {
            const TEXT: &str =
                ::core::concat!("KINDRED-HOOK\0", $game_id, "\0", $build_commit, "\0");
            #[used]
            #[allow(
                unsafe_code,
                reason = "an exported name keeps the marker in the linked DLL"
            )]
            #[unsafe(no_mangle)]
            pub static KINDRED_HOOK_MARKER: [u8; TEXT.len()] =
                $crate::hook_marker::marker_bytes::<{ TEXT.len() }>(TEXT);
        };
    };
}
