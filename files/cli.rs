//! Minimal command-line interface for the Mathworks Matlab 2024B helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Mathworks Matlab 2024B v4.0.0 - Windows helper\n\
     \n\
     USAGE:\n\
         mathworks-matlab-2024b-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Mathworks Matlab 2024B\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Mathworks Matlab 2024B and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
