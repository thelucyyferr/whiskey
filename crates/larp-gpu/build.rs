//! Compiles D3D12 Memory Allocator and the layer's two C functions over it (`d3d12ma/`), for
//! `src/texheap.rs`. Only a Windows target has D3D12.

fn read_whiskey_version() -> String {
    let conf = std::path::Path::new("../../whiskey-launcher/src-tauri/tauri.conf.json");
    println!("cargo:rerun-if-changed={}", conf.display());
    if let Ok(text) = std::fs::read_to_string(conf) {
        if let Some(pos) = text.find("\"version\"") {
            let tail = &text[pos + "\"version\"".len()..];
            if let Some(colon) = tail.find(':') {
                let after = tail[colon + 1..].trim_start();
                if let Some(rest) = after.strip_prefix('"') {
                    if let Some(end) = rest.find('"') {
                        let v = rest[..end].trim();
                        if !v.is_empty() {
                            return v.to_owned();
                        }
                    }
                }
            }
        }
    }
    "0.7.9".to_owned()
}

fn main() {
    println!("cargo:rustc-env=WHISKEY_VERSION={}", read_whiskey_version());
    println!("cargo:rerun-if-changed=d3d12ma");
    // The directory line covers files added or removed; these name the files
    // compiled below and the header both of them include, so an edit of one
    // reruns the build even where a directory timestamp would not.
    println!("cargo:rerun-if-changed=d3d12ma/D3D12MemAlloc.cpp");
    println!("cargo:rerun-if-changed=d3d12ma/D3D12MemAlloc.h");
    println!("cargo:rerun-if-changed=d3d12ma/shim.cpp");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut build = cc::Build::new();
    build.cpp(true).std("c++17").include("d3d12ma").file("d3d12ma/D3D12MemAlloc.cpp").file("d3d12ma/shim.cpp");
    // The tests' helpers (`test-shim`: on for this crate's tests only, see Cargo.toml).
    if std::env::var_os("CARGO_FEATURE_TEST_SHIM").is_some() {
        build.file("d3d12ma/test_shim.cpp");
    }
    build.warnings(false).compile("larp_d3d12ma");
}
