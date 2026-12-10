//! Minimal command-line interface for the Inductive Automation Ignition helper binary.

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
    "Inductive Automation Ignition v4.7.29 - Windows helper\n\
     \n\
     USAGE:\n\
         inductive-automation-ignition-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Inductive Automation Ignition\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Inductive Automation Ignition and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
