#[cfg(target_arch = "wasm32")]
#[expect(
    unsafe_code,
    reason = "the page answers these, in web/iso-engine-audio.js"
)]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    safe fn iso_engine_sound_blocked() -> i32;
    safe fn iso_engine_ask_for_tap();
    safe fn iso_engine_tap_missing() -> i32;
}

/// The version of `web/iso-engine-audio.js` this code goes with; miniquad warns when the page has another.
#[cfg(target_arch = "wasm32")]
#[expect(unsafe_code, reason = "miniquad looks for it by this name")]
#[unsafe(no_mangle)]
extern "C" fn iso_engine_audio_crate_version() -> u32 {
    1
}

/// Whether the browser lets the game sound now; always true outside one.
pub fn can_sound() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        iso_engine_sound_blocked() == 0
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

/// From now on, the next tap is the one [`tap_arrived`] waits for; those before do not count.
pub fn ask_for_tap() {
    #[cfg(target_arch = "wasm32")]
    iso_engine_ask_for_tap();
}

/// Whether the tap asked for has come and the sound has had its time to wake; always true outside a browser.
pub fn tap_arrived() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        iso_engine_tap_missing() == 0
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

#[cfg(test)]
#[path = "permission.test.rs"]
mod tests;
