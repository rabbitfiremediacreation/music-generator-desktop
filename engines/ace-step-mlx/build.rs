//! Links what the pinned MLX version needs beyond mlx-sys.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // MLX 0.32.5 counts the GPU cores; mlx-sys 0.7.0 does not link the framework for that yet.
    println!("cargo:rustc-link-lib=framework=IOKit");
}
