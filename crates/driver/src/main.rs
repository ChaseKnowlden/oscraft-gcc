use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    if args.next().is_some_and(|arg| arg == "--version") && args.next().is_none() {
        println!("oscraft-gcc {}", oscraft_compiler::VERSION);
        return ExitCode::SUCCESS;
    }

    eprintln!("oscraft-gcc: compilation is not implemented yet. Try --version.");
    ExitCode::FAILURE
}
