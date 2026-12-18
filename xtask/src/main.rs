//! `cargo xtask check`: builds the interface, then checks style, lints and tests. A task is done when it passes.

use std::process::{Command, ExitCode};

/// Each step as the program and its arguments, run in this order from the repository root.
const CHECK: &[&[&str]] = &[
    &["npm", "--prefix", "app", "run", "build"],
    &["cargo", "fmt", "--all", "--check"],
    &[
        "cargo",
        "clippy",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ],
    &["cargo", "test", "--workspace"],
];

fn main() -> ExitCode {
    let task = std::env::args().nth(1);

    if task.as_deref() != Some("check") {
        eprintln!("Usage: cargo xtask check");

        return ExitCode::FAILURE;
    }

    for step in CHECK {
        if !run(step) {
            eprintln!("Failed: {}", step.join(" "));

            return ExitCode::FAILURE;
        }
    }

    println!("All checks passed.");

    ExitCode::SUCCESS
}

fn run(step: &[&str]) -> bool {
    let Some((program, args)) = step.split_first() else {
        return true;
    };

    println!("> {}", step.join(" "));
    // Windows runs npm through its npm.cmd script, which Command does not look up by itself.
    let program = if cfg!(windows) && *program == "npm" {
        "npm.cmd"
    } else {
        program
    };

    Command::new(program)
        .args(args)
        .status()
        .is_ok_and(|status| status.success())
}
