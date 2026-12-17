use std::{path::Path, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, rom] if cmd == "info" => match headless::info(Path::new(rom)) {
            Ok(text) => {
                print!("{text}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("erro: {e}");
                ExitCode::from(1)
            }
        },
        _ => {
            eprintln!("uso: headless info <rom>");
            ExitCode::from(2)
        }
    }
}
