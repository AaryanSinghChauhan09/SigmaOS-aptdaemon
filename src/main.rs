#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-aptdaemon — APT package management backend.
//!
//! usage: sigmaos-aptdaemon <command>
//!   search <query>
//!   policy <pkg>
//!   show <pkg>
//!   upgradable
//!   simulate-install <pkg...>
//!   install <pkg...>
//!   remove <pkg...>
//!   upgrade <pkg>

use std::process::ExitCode;

use aptdaemon::AptDaemon;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-aptdaemon: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-aptdaemon <command>\n\
         \n\
         commands:\n\
         \x20 search <query>\n\
         \x20 policy <pkg>\n\
         \x20 show <pkg>\n\
         \x20 upgradable\n\
         \x20 simulate-install <pkg...>\n\
         \x20 install <pkg...>\n\
         \x20 remove <pkg...>\n\
         \x20 upgrade <pkg>";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let daemon = AptDaemon::new();
    let Some(cmd) = args.first().map(String::as_str) else {
        usage()
    };
    let rest = &args[1..];

    match cmd {
        "search" => {
            let Some(q) = rest.first() else { usage() };
            match daemon.search(q) {
                Ok(hits) => {
                    for h in hits {
                        println!("{h}");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "policy" => {
            let Some(pkg) = rest.first() else { usage() };
            match daemon.policy(pkg) {
                Ok(p) => {
                    println!("Package: {}", p.package);
                    println!("Installed: {}", p.installed);
                    println!("Candidate: {}", p.candidate);
                    println!("Upgradable: {}", p.upgradable);
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "show" => match rest.first() {
            Some(pkg) => match daemon.show(pkg) {
                Ok(text) => {
                    print!("{text}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            },
            None => usage(),
        },
        "upgradable" => match daemon.upgradable() {
            Ok(pkgs) => {
                for p in pkgs {
                    println!("{p}");
                }
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        "simulate-install" => {
            if rest.is_empty() {
                usage();
            }
            match daemon.simulate_install(rest) {
                Ok(text) => {
                    print!("{text}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "install" | "remove" | "upgrade" => {
            if rest.is_empty() {
                usage();
            }
            let res = match cmd {
                "install" => daemon.install(rest),
                "remove" => daemon.remove(rest),
                _ => daemon.upgrade(&rest[0]),
            };
            match res {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => fail(e),
            }
        }
        _ => usage(),
    }
}
