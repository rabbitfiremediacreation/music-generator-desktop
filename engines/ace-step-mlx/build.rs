//! Adds the app's sandbox bridge to the plug-in, so that it can read the chosen model folder,
//! and links what the pinned MLX version needs beyond mlx-sys.

const BRIDGE: &str = "../../scripts/desktop/engine-sandbox.mm";

fn main() {
    println!("cargo:rerun-if-changed={BRIDGE}");
    // Passed as an object: the linker would drop an archive member that nothing calls.
    for object in cc::Build::new()
        .cpp(true)
        .file(BRIDGE)
        .compile_intermediates()
    {
        println!("cargo:rustc-link-arg-cdylib={}", object.display());
    }
    println!("cargo:rustc-link-arg-cdylib=-Wl,-framework,Foundation");
    // MLX 0.32.5 counts the GPU cores; mlx-sys 0.7.0 does not link the framework for that yet.
    println!("cargo:rustc-link-lib=framework=IOKit");
}
