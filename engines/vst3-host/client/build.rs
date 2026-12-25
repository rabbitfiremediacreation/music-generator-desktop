fn main() {
    println!("cargo:rerun-if-changed=src/service_connection.c");
    #[cfg(target_os = "macos")]
    cc::Build::new()
        .file("src/service_connection.c")
        .flag("-mmacosx-version-min=14.0")
        .warnings(true)
        .compile("vst3_service_connection");
}
