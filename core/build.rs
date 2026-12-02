fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-check-cfg=cfg(finkit_glibc_vector_math)");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let host = std::env::var("HOST").unwrap_or_default();
    let target = std::env::var("TARGET").unwrap_or_default();
    if std::env::var_os("CARGO_FEATURE_STD").is_some()
        && target_os == "linux"
        && target_arch == "x86_64"
        && target_env == "gnu"
        && host == target
    {
        println!("cargo:rerun-if-changed=src/indicators/glibc_vector_math.c");
        println!("cargo:rerun-if-env-changed=CC");
        println!("cargo:rerun-if-env-changed=AR");
        if compile_glibc_vector_math() {
            println!("cargo:rustc-cfg=finkit_glibc_vector_math");
            println!("cargo:rustc-link-lib=static=finkit_glibc_vector_math");
            println!("cargo:rustc-link-lib=dl");
        }
    }

    #[cfg(feature = "talib-c")]
    {
        let default_dir = if cfg!(windows) {
            r"C:\TA-Lib".to_string()
        } else {
            "/usr/local".to_string()
        };
        let ta_lib_dir = std::env::var("TA_LIB_DIR").unwrap_or(default_dir);
        // TA-Lib 0.8.x release packages provide the shared library on Unix and
        // its import library on Windows. Keep the link name in sync with the
        // upstream CMake target's platform-specific output.
        println!("cargo:rustc-link-search=native={ta_lib_dir}/lib");
        println!("cargo:rustc-link-lib=dylib=ta-lib");

        // Re-link if the TA-Lib library changes (e.g., when the stub is rebuilt).
        let lib_file_name = if cfg!(windows) {
            "ta-lib.lib"
        } else if cfg!(target_os = "macos") {
            "libta-lib.dylib"
        } else {
            "libta-lib.so"
        };
        let lib_path = std::path::Path::new(&ta_lib_dir)
            .join("lib")
            .join(lib_file_name);
        if lib_path.exists() {
            println!("cargo:rerun-if-changed={}", lib_path.display());
        }

        println!("cargo:rerun-if-env-changed=TA_LIB_DIR");
    }
}

fn compile_glibc_vector_math() -> bool {
    use std::process::Command;

    let output_dir = match std::env::var_os("OUT_DIR") {
        Some(path) => std::path::PathBuf::from(path),
        None => return false,
    };
    let source = std::path::Path::new("src/indicators/glibc_vector_math.c");
    let object = output_dir.join("glibc_vector_math.o");
    let archive = output_dir.join("libfinkit_glibc_vector_math.a");
    let compiler = std::env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let archiver = std::env::var("AR").unwrap_or_else(|_| "ar".to_string());

    let compile = Command::new(compiler)
        .args(["-O3", "-mavx", "-fPIC", "-c"])
        .arg(source)
        .arg("-o")
        .arg(&object)
        .status();
    if !matches!(compile, Ok(status) if status.success()) {
        println!("cargo:warning=AVX libmvec helper compiler unavailable; using portable math path");
        return false;
    }

    let archive_status = Command::new(archiver)
        .arg("crs")
        .arg(&archive)
        .arg(&object)
        .status();
    if !matches!(archive_status, Ok(status) if status.success()) {
        println!("cargo:warning=AVX libmvec helper archiver unavailable; using portable math path");
        return false;
    }
    println!("cargo:rustc-link-search=native={}", output_dir.display());
    true
}
