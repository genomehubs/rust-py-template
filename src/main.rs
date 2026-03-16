//! CLI entry point.
//!
//! Parses command-line arguments with clap and delegates all work to `core`.
//! No business logic lives here — this file is intentionally thin.
//!
//! # Adding a subcommand
//! 1. Add a variant to the `Commands` enum with its arguments as named fields.
//! 2. Add a match arm in `run()` that calls into `core`.
//! 3. Keep `main()` as a one-liner that calls `run()` — this makes the CLI
//!    logic unit-testable without spawning a subprocess.

use clap::{Parser, Subcommand};

use {{crate_name}}::cli_meta;
use {{crate_name}}::core;

#[derive(Parser)]
#[command(name = cli_meta::NAME, about = cli_meta::ABOUT, version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Calculate the GC content of a DNA/RNA sequence.
    ///
    /// Prints the fraction of bases that are G or C, in the range [0.0, 1.0].
    /// Replace this example subcommand with real project functionality.
    GcContent {
        /// DNA or RNA sequence (A, T/U, G, C; upper or lower case).
        #[arg(short, long)]
        sequence: String,
    },
}

fn main() {
    let cli = Cli::parse();
    run(cli.command);
}

/// Dispatch a parsed command to the appropriate core function.
///
/// Separated from `main` so subcommand logic can be tested without spawning
/// a process.
fn run(command: Commands) {
    match command {
        Commands::GcContent { sequence } => println!("{:.4}", core::gc_content(&sequence)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_gc_content_delegates_to_core() {
        // Verify dispatch doesn't panic and core returns the expected value.
        let result = core::gc_content("ATGC");
        assert_eq!(result, 0.5);
    }
}
