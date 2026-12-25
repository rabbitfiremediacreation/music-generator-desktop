//! The same command line as the plug-in, for development.

fn main() {
    std::process::exit(ace_step_mlx::cli(std::env::args().skip(1)));
}
