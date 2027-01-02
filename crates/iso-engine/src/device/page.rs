#[expect(unsafe_code, reason = "the page answers these, in web/iso-engine.js")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn iso_engine_take(at: *mut u8);
    fn iso_engine_storage_read(key: *const u8, key_length: usize) -> usize;
    fn iso_engine_storage_write(
        key: *const u8,
        key_length: usize,
        text: *const u8,
        length: usize,
    ) -> i32;
    fn iso_engine_storage_remove(key: *const u8, key_length: usize) -> i32;
    safe fn iso_engine_languages() -> usize;
    safe fn iso_engine_touch_first() -> i32;
}

/// The version of `web/iso-engine.js` this code goes with; miniquad warns when the page has another.
#[expect(unsafe_code, reason = "miniquad looks for it by this name")]
#[unsafe(no_mangle)]
extern "C" fn iso_engine_crate_version() -> u32 {
    1
}

/// Takes the text the page holds, given one more than its size; 0 when there is none.
#[expect(unsafe_code, reason = "the page writes as many bytes as it said")]
fn take(size: usize) -> Option<String> {
    let mut bytes = vec![0; size.checked_sub(1)?];
    unsafe { iso_engine_take(bytes.as_mut_ptr()) };
    String::from_utf8(bytes).ok()
}

/// What the browser keeps under `key`.
#[expect(unsafe_code, reason = "the page only reads the key")]
pub(super) fn read(key: &str) -> Option<String> {
    take(unsafe { iso_engine_storage_read(key.as_ptr(), key.len()) })
}

/// Keeps `text` under `key`; false when the browser does not let it.
#[expect(unsafe_code, reason = "the page only reads the key and the text")]
pub(super) fn write(key: &str, text: &str) -> bool {
    unsafe { iso_engine_storage_write(key.as_ptr(), key.len(), text.as_ptr(), text.len()) != 0 }
}

/// Forgets what is under `key`; false when the browser does not let it.
#[expect(unsafe_code, reason = "the page only reads the key")]
pub(super) fn remove(key: &str) -> bool {
    unsafe { iso_engine_storage_remove(key.as_ptr(), key.len()) != 0 }
}

/// The languages of the browser, joined by commas.
pub(super) fn languages() -> Option<String> {
    take(iso_engine_languages())
}

/// Whether the device is meant for fingers.
pub(super) fn touch_first() -> bool {
    iso_engine_touch_first() != 0
}
