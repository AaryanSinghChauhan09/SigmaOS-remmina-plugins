//! SigmaOS-remmina-plugins — plugin registry CLI.
//!
//! Commands:
//!   list [dir]           list plugins (default /usr/lib/remmina/plugins or ./plugins)
//!   run <name> [dir]     execute a plugin, print its output
//!   add <name> <cmd>     register an ad-hoc command plugin for this invocation

use sigmaos_remmina_plugins::{load_dir, CommandPlugin, PluginRegistry};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

fn out(s: &str) {
    let _ = writeln!(std::io::stdout().lock(), "{s}");
}

fn default_dir() -> PathBuf {
    for cand in [
        "/usr/lib/remmina/plugins",
        "/usr/lib64/remmina/plugins",
        "./plugins",
    ] {
        let p = PathBuf::from(cand);
        if p.is_dir() {
            return p;
        }
    }
    PathBuf::from("/usr/lib/remmina/plugins")
}

fn registry_from(args: &[String]) -> PluginRegistry {
    let mut reg = PluginRegistry::new();
    // --plugin name=cmd ad-hoc registrations
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--plugin" {
            if let Some(spec) = args.get(i + 1) {
                if let Some((n, c)) = spec.split_once('=') {
                    let _ = reg.register(Box::new(CommandPlugin::new(n, c)));
                }
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    let dir = args
        .iter()
        .find(|a| !a.starts_with('-') && a.contains('/'))
        .map(PathBuf::from)
        .unwrap_or_else(default_dir);
    for p in load_dir(&dir) {
        let _ = reg.register(Box::new(p));
    }
    reg
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("");
    let reg = registry_from(&args[1..]);
    match cmd {
        "list" => {
            let names = reg.names();
            if names.is_empty() {
                eprintln!("no plugins found");
                return ExitCode::FAILURE;
            }
            for n in names {
                out(n);
            }
            ExitCode::SUCCESS
        }
        "run" => {
            let Some(name) = args.get(1) else {
                eprintln!("usage: sigmaos-remmina-plugins run <name> [dir]");
                return ExitCode::from(2);
            };
            match reg.run(name) {
                Ok(output) => {
                    if !output.is_empty() {
                        out(&output);
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage: sigmaos-remmina-plugins list|run <name> [--plugin name=cmd] [dir]");
            ExitCode::from(2)
        }
    }
}
