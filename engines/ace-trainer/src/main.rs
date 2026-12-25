//! The same command line as the plug-in, for development and tests.

fn main() {
    let program = std::env::current_exe().expect("the path of this program");
    let engine = ace_trainer::Engine::beside(&program);
    std::process::exit(ace_trainer::cli(&engine, std::env::args_os().skip(1)));
}
