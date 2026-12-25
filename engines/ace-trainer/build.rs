//! Adds the app's sandbox bridge to the plug-in, so that it can read the chosen model folder.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    const BRIDGE: &str = "../../scripts/desktop/engine-sandbox.mm";
    println!("cargo:rerun-if-changed={BRIDGE}");
    // Passed as an object: the linker would drop an archive member that nothing calls.
    for object in cc::Build::new()
        .cpp(true)
        .file(BRIDGE)
        .compile_intermediates()
    {
        println!("cargo:rustc-link-arg-cdylib={}", object.display());
    }
    for framework in ["Foundation", "Metal"] {
        println!("cargo:rustc-link-arg-cdylib=-Wl,-framework,{framework}");
    }
}
