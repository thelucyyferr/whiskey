fn main() {
    // v0.8.1 Windows DLL isolation: restrict Whiskey.exe implicit DLL search strictly
    // to Windows System32 so third-party mod proxy DLLs (e.g. winmm.dll) beside larp.exe
    // never load into or crash the launcher, while child larp.exe keeps normal DLL search.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        println!("cargo:rustc-link-arg=/DEPENDENTLOADFLAG:0x800");
    }
    tauri_build::build()
}
