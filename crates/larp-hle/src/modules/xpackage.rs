//! XPackage: the title's own installation, complete and launchable, with
//! every chunk ready; no other package (content, add-ons) is installed.
//! The package is the folder of the title's executable (`G:` to the title).
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::{c_char, c_void};
use std::path::Path;
use std::sync::OnceLock;

use super::xasync::{self, AsyncBlock};
use super::xgameruntime::{
    Guid, HRESULT, Interface, Methods, Object, S_OK, add_ref, missing, put, put_string, text, token,
};
use crate::runtime;

pub const PROVIDER: Guid = Guid::new(
    0xaf40_6016,
    0xe850,
    0x4aa8,
    [0xa8, 0x8d, 0x2f, 0x3d, 0xcb, 0x9d, 0xac, 0x7e],
);

/// As the title (2026) asks for it. Its slots up to 0xd0 take the
/// arguments the public API lists in the same order; 0x110 uninstalls a
/// package, 0x128/0x130 mount one with UI, 0x138 enumerates packages.
pub const IID_2026: Guid = Guid::new(
    0x0b9d_556e,
    0xab70,
    0x43f4,
    [0xba, 0xa0, 0x99, 0x99, 0xac, 0x4c, 0xb0, 0x40],
);

pub static OBJECT: Object = Object::new("package", &VTABLE);
pub const INTERFACES: &[Interface] = &[(PROVIDER, IID_2026, &OBJECT)];

/// The documented "could not resolve an identifier for the package".
pub const NO_PACKAGE: HRESULT = 0x8924_5208_u32 as i32;

/// Our installation's identifier: the title id in hex (titles keep it in 33
/// bytes and hand it back to us).
pub fn identifier() -> String {
    format!("{:08X}", runtime::title().id)
}

fn is_ours(id: *const c_char) -> bool {
    text(id).is_some_and(|id| id == identifier())
}

/// Bytes in the package folder, counted once.
fn package_bytes() -> u64 {
    fn size(dir: &Path) -> u64 {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return 0;
        };
        entries
            .flatten()
            .map(|e| match e.metadata() {
                Ok(m) if m.is_dir() => size(&e.path()),
                Ok(m) => m.len(),
                Err(_) => 0,
            })
            .sum()
    }
    static BYTES: OnceLock<u64> = OnceLock::new();
    *BYTES.get_or_init(|| {
        let exe = runtime::main_image().and_then(runtime::image_path);
        exe.as_deref().and_then(Path::parent).map_or(0, size)
    })
}

type This = *const Object;

extern "system" fn current_identifier(_: This, size: usize, buffer: *mut u8) -> HRESULT {
    put_string(&identifier(), size, buffer, std::ptr::null_mut())
}

#[cfg(windows)]
fn system_preferred_locale() -> String {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserPreferredUILanguages(
            flags: u32,
            count: *mut u32,
            names: *mut u16,
            size: *mut u32,
        ) -> i32;
    }

    const MUI_LANGUAGE_NAME: u32 = 8;
    let (mut count, mut size) = (0, 0);
    // SAFETY: a null buffer queries the required count of UTF-16 units.
    if unsafe {
        GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut size)
    } == 0
    {
        return "en-US".to_string();
    }
    let mut names = vec![0u16; size as usize];
    // SAFETY: the UTF-16 output buffer contains size units.
    if unsafe {
        GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, names.as_mut_ptr(), &mut size)
    } == 0
    {
        return "en-US".to_string();
    }
    names
        .split(|&unit| unit == 0)
        .find(|tag| !tag.is_empty())
        .map(String::from_utf16_lossy)
        .filter(|tag| !tag.trim().is_empty())
        .unwrap_or_else(|| "en-US".to_string())
}

#[cfg(not(windows))]
fn system_preferred_locale() -> String {
    "en-US".to_string()
}

fn resolve_game_locale(env_val: Option<&str>) -> String {
    let trimmed = env_val.map(str::trim).unwrap_or("");
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("auto")
        || trimmed.eq_ignore_ascii_case("system")
    {
        return system_preferred_locale();
    }
    // Community Indonesian subtitle packs patch the English string table; route
    // id / id-ID to en-US so the title loads the patched table cleanly.
    if trimmed.eq_ignore_ascii_case("id") || trimmed.eq_ignore_ascii_case("id-id") {
        return "en-US".to_string();
    }
    trimmed.to_string()
}

pub(crate) fn configured_game_locale() -> &'static str {
    static LOCALE: OnceLock<String> = OnceLock::new();
    LOCALE.get_or_init(|| {
        let env = std::env::var("LARP_GAME_LOCALE").ok();
        let resolved = resolve_game_locale(env.as_deref());
        if let Some(raw) = env.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            tracing::info!(requested = raw, locale = %resolved, "packages: game locale configured");
        }
        resolved
    })
}

/// Returns `Some(locale)` only when `LARP_GAME_LOCALE` explicitly overrides the
/// host Windows locale (anything other than unset / empty / `"auto"` / `"system"`).
pub(crate) fn explicit_game_locale_override() -> Option<&'static str> {
    static OVERRIDE: OnceLock<Option<String>> = OnceLock::new();
    OVERRIDE
        .get_or_init(|| {
            let raw = std::env::var("LARP_GAME_LOCALE").ok()?;
            let trimmed = raw.trim();
            if trimmed.is_empty()
                || trimmed.eq_ignore_ascii_case("auto")
                || trimmed.eq_ignore_ascii_case("system")
            {
                return None;
            }
            let resolved = resolve_game_locale(Some(trimmed));
            tracing::info!(requested = trimmed, locale = %resolved, "locale: game locale override configured");
            Some(resolved)
        })
        .as_deref()
}

/// Maps a BCP-47 locale tag to an ISO 3166-1 alpha-2 region code for
/// `GetUserDefaultGeoName`.
pub(crate) fn geo_for_locale(locale: &str) -> &'static str {
    let trimmed = locale.trim();
    if let Some((_, region)) = trimmed.split_once(['-', '_']) {
        let r = region.split(['-', '_', '.']).next().unwrap_or(region);
        if r.eq_ignore_ascii_case("JP") {
            return "JP";
        }
        if r.eq_ignore_ascii_case("KR") {
            return "KR";
        }
        if r.eq_ignore_ascii_case("CN") {
            return "CN";
        }
        if r.eq_ignore_ascii_case("TW") || r.eq_ignore_ascii_case("HK") {
            return "TW";
        }
        if r.eq_ignore_ascii_case("FR") {
            return "FR";
        }
        if r.eq_ignore_ascii_case("DE") {
            return "DE";
        }
        if r.eq_ignore_ascii_case("IT") {
            return "IT";
        }
        if r.eq_ignore_ascii_case("MX") {
            return "MX";
        }
        if r.eq_ignore_ascii_case("ES") {
            return "ES";
        }
        if r.eq_ignore_ascii_case("BR") || r.eq_ignore_ascii_case("PT") {
            return "BR";
        }
        if r.eq_ignore_ascii_case("PL") {
            return "PL";
        }
        if r.eq_ignore_ascii_case("RU") {
            return "RU";
        }
        if r.eq_ignore_ascii_case("GB") {
            return "GB";
        }
    }
    let lang = trimmed.split(['-', '_', '.']).next().unwrap_or("");
    if lang.eq_ignore_ascii_case("ja") {
        "JP"
    } else if lang.eq_ignore_ascii_case("ko") {
        "KR"
    } else {
        "US"
    }
}

extern "system" fn user_locale(_: This, size: usize, buffer: *mut u8) -> HRESULT {
    let locale = configured_game_locale();
    tracing::debug!(locale, "packages: user locale");
    put_string(locale, size, buffer, std::ptr::null_mut())
}

extern "system" fn is_packaged(_: This) -> bool {
    true
}

/// Installation monitors all watch the same finished installation, so the
/// handle is a fixed address.
static MONITOR: u8 = 0;
fn monitor() -> *const c_void {
    (&raw const MONITOR).cast()
}

extern "system" fn create_monitor(
    _: This,
    id: *const c_char,
    _selector_count: u32,
    _selectors: *const c_void,
    _interval_ms: u32,
    _queue: *const c_void,
    out: *mut *const c_void,
) -> HRESULT {
    if !is_ours(id) {
        return NO_PACKAGE;
    }
    put(out, monitor())
}
extern "system" fn close_monitor(_: This, _: *const c_void) {}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub total_bytes: u64,
    pub installed_bytes: u64,
    pub launch_bytes: u64,
    pub launchable: bool,
    pub completed: bool,
}

extern "system" fn progress(_: This, _: *const c_void, out: *mut Progress) {
    let bytes = package_bytes();
    put(
        out,
        Progress {
            total_bytes: bytes,
            installed_bytes: bytes,
            launch_bytes: bytes,
            launchable: true,
            completed: true,
        },
    );
}

/// The installation is complete, so progress never changes.
extern "system" fn register_progress(
    _: This,
    _monitor: *const c_void,
    _context: *mut c_void,
    _callback: *const c_void,
    out: *mut u64,
) -> HRESULT {
    put(out, token())
}

/// 0: ready.
// shortcut: every selector counts as installed, including ones the
// package's layout does not have (the console answers those with an
// invalid-selector error); the title asks only about its own
// chunks, which a full install has.
extern "system" fn find_availability(
    _: This,
    id: *const c_char,
    _selector_count: u32,
    _selectors: *const c_void,
    out: *mut u32,
) -> HRESULT {
    if !is_ours(id) {
        return NO_PACKAGE;
    }
    put(out, 0)
}

extern "system" fn change_order(
    _: This,
    id: *const c_char,
    _count: u32,
    _selectors: *const c_void,
) -> HRESULT {
    if is_ours(id) { S_OK } else { NO_PACKAGE }
}

static INSTALL: u8 = 0;

/// Everything is installed: done at once, the result is a monitor.
extern "system" fn install_chunks_async(
    _: This,
    id: *const c_char,
    _count: u32,
    _selectors: *const c_void,
    _interval_ms: u32,
    _suppress_confirmation: bool,
    block: *mut AsyncBlock,
) -> HRESULT {
    let result = if is_ours(id) {
        Ok(xasync::bytes(monitor()))
    } else {
        Err(NO_PACKAGE)
    };
    xasync::finished_with(block, (&raw const INSTALL).cast(), result)
}
extern "system" fn install_chunks_result(
    _: This,
    block: *mut AsyncBlock,
    out: *mut *const c_void,
) -> HRESULT {
    xasync::result(block, (&raw const INSTALL).cast(), out)
}

/// Nothing to download.
extern "system" fn estimate_download(
    _: This,
    id: *const c_char,
    _count: u32,
    _selectors: *const c_void,
    bytes: *mut u64,
    confirm: *mut bool,
) -> HRESULT {
    if !is_ours(id) {
        return NO_PACKAGE;
    }
    if !confirm.is_null() {
        // SAFETY: checked non-null.
        unsafe { confirm.write(false) };
    }
    put(bytes, 0)
}

// shortcut: accepted but nothing is removed (the package folder is the
// user's), so the chunks stay ready; the title's one call site
// (title+0x293b4b0, its chunk manager) would then see them still installed.
extern "system" fn uninstall_chunks(
    _: This,
    id: *const c_char,
    _count: u32,
    _selectors: *const c_void,
) -> HRESULT {
    if is_ours(id) { S_OK } else { NO_PACKAGE }
}

/// Mount handles only come from mounting another package, and there is
/// none.
extern "system" fn mount_path(_: This, _: *const c_void, _: usize, _: *mut u8) -> HRESULT {
    xasync::E_INVALIDARG
}
extern "system" fn close_mount(_: This, _: *const c_void) {}

/// Only other packages are uninstalled this way, and none is installed.
extern "system" fn uninstall_package(_: This, id: *const c_char) -> bool {
    tracing::debug!(
        id = text(id).unwrap_or_default(),
        "package uninstall: refused"
    );
    false
}

static MOUNT: u8 = 0;

extern "system" fn mount_async(_: This, id: *const c_char, block: *mut AsyncBlock) -> HRESULT {
    tracing::debug!(
        id = text(id).unwrap_or_default(),
        "package mount: not installed"
    );
    xasync::finished(block, (&raw const MOUNT).cast(), NO_PACKAGE)
}
extern "system" fn mount_result(
    _: This,
    block: *mut AsyncBlock,
    out: *mut *const c_void,
) -> HRESULT {
    xasync::result(block, (&raw const MOUNT).cast(), out)
}

/// Titles enumerate content packages (kind 1); there are none.
// shortcut: the game kind (0) also lists nothing, not this installation;
// The title enumerates only content (kind 1, title+0x2937bf0).
extern "system" fn enumerate(
    _: This,
    kind: u32,
    _scope: u32,
    _context: *mut c_void,
    _callback: *const c_void,
) -> HRESULT {
    tracing::debug!(kind, "packages: enumerated, none installed");
    S_OK
}

static VTABLE: Methods<40> = Methods([
    missing::<0> as *const (),
    add_ref as *const (),
    add_ref as *const (),
    current_identifier as *const (),    // 0x18
    is_packaged as *const (),           // 0x20
    create_monitor as *const (),        // 0x28
    close_monitor as *const (),         // 0x30
    progress as *const (),              // 0x38
    missing::<8> as *const (),          // 0x40 update a monitor
    register_progress as *const (),     // 0x48
    missing::<10> as *const (),         // 0x50 unregister it
    user_locale as *const (),           // 0x58 user locale
    find_availability as *const (),     // 0x60
    missing::<13> as *const (),         // 0x68 enumerate chunk availability
    change_order as *const (),          // 0x70
    missing::<15> as *const (),         // 0x78 install chunks
    install_chunks_async as *const (),  // 0x80
    install_chunks_result as *const (), // 0x88
    estimate_download as *const (),     // 0x90
    uninstall_chunks as *const (),      // 0x98
    missing::<20> as *const (),         // 0xa0
    missing::<21> as *const (),         // 0xa8
    missing::<22> as *const (),         // 0xb0
    missing::<23> as *const (),         // 0xb8 mount (deprecated)
    missing::<24> as *const (),         // 0xc0 mount path size
    mount_path as *const (),            // 0xc8
    close_mount as *const (),           // 0xd0
    missing::<27> as *const (),         // 0xd8
    missing::<28> as *const (),         // 0xe0 enumerate packages (older)
    missing::<29> as *const (),         // 0xe8
    missing::<30> as *const (),         // 0xf0
    missing::<31> as *const (),         // 0xf8
    missing::<32> as *const (),         // 0x100
    missing::<33> as *const (),         // 0x108
    uninstall_package as *const (),     // 0x110
    missing::<35> as *const (),         // 0x118
    missing::<36> as *const (),         // 0x120
    mount_async as *const (),           // 0x128
    mount_result as *const (),          // 0x130
    enumerate as *const (),             // 0x138
]);

#[cfg(test)]
mod tests {
    use super::resolve_game_locale;

    #[test]
    fn explicit_locale_is_preserved_and_trimmed() {
        assert_eq!(resolve_game_locale(Some("ja-JP")), "ja-JP");
        assert_eq!(resolve_game_locale(Some("  pt-BR  ")), "pt-BR");
    }

    #[test]
    fn indonesian_routes_to_english_table() {
        assert_eq!(resolve_game_locale(Some("id-ID")), "en-US");
        assert_eq!(resolve_game_locale(Some("id")), "en-US");
    }

    #[test]
    fn auto_returns_non_empty_locale() {
        assert!(!resolve_game_locale(None).is_empty());
        assert!(!resolve_game_locale(Some("auto")).is_empty());
    }

    #[test]
    fn geo_maps_common_locales() {
        assert_eq!(super::geo_for_locale("ja-JP"), "JP");
        assert_eq!(super::geo_for_locale("ko-KR"), "KR");
        assert_eq!(super::geo_for_locale("zh-CN"), "CN");
        assert_eq!(super::geo_for_locale("zh-TW"), "TW");
        assert_eq!(super::geo_for_locale("es-MX"), "MX");
        assert_eq!(super::geo_for_locale("pt-BR"), "BR");
        assert_eq!(super::geo_for_locale("en-US"), "US");
    }
}
