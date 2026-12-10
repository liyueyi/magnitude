//! Whether the target's C library provides `mallinfo2`: glibc 2.33 added it.
//! Older glibc and other C libraries have only `mallinfo`, whose `int` fields
//! wrap past 2 GiB. `process` reads the live heap through it only where the
//! C library reports a count that does not wrap, by the cfg set here.

use std::env;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-check-cfg=cfg(libc_mallinfo2)");
    // Only glibc on Linux declares `mallinfo2` in `<malloc.h>`, and only the
    // Linux path of `process` reads it; every other target skips the probe.
    let linux_gnu = env::var_os("CARGO_CFG_TARGET_OS").is_some_and(|value| value == "linux")
        && env::var_os("CARGO_CFG_TARGET_ENV").is_some_and(|value| value == "gnu");
    if !linux_gnu {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let source = out.join("mallinfo2_probe.c");
    std::fs::write(
        &source,
        "#include <malloc.h>\nvoid *(*const probe)(void) = (void *(*)(void))mallinfo2;\n",
    )
    .expect("write the probe source");
    let compiled = out.join("mallinfo2_probe");
    let compiler = env::var_os("CC").unwrap_or_else(|| OsString::from("cc"));
    let linked = Command::new(compiler)
        .arg(&source)
        .arg("-o")
        .arg(&compiled)
        .status()
        .is_ok_and(|status| status.success());
    if linked {
        println!("cargo:rustc-cfg=libc_mallinfo2");
    }
}
