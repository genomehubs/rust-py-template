//! Core library logic.
//!
//! All domain logic lives here. This module has **no** PyO3 or clap dependencies,
//! which means it is:
//!
//! - Testable with plain `cargo test` — no Python runtime required.
//! - Linkable from both the CLI binary (`src/main.rs`) and the Python extension
//!   module (`src/lib.rs`).
//!
//! # Adding new functionality
//! 1. Write the pure logic here as small, named functions.
//! 2. Add unit tests and at least one proptest for any function with a mathematical
//!    or invariant-based contract.
//! 3. Expose the function via `src/lib.rs` (Python) or `src/main.rs` (CLI).

/// Returns the GC content of a DNA/RNA sequence as a fraction in `[0.0, 1.0]`.
///
/// GC content is the proportion of bases that are guanine (`G`/`g`) or
/// cytosine (`C`/`c`). Both upper- and lower-case bases are recognised.
/// Returns `0.0` for an empty sequence.
///
/// This placeholder function demonstrates the expected code layout:
/// pure logic here, PyO3 bindings in `lib.rs`, CLI wiring in `main.rs`.
/// Replace it with real domain logic when starting a new project.
pub fn gc_content(sequence: &str) -> f64 {
    if sequence.is_empty() {
        return 0.0;
    }
    let gc_count = sequence
        .chars()
        .filter(|base| matches!(base, 'G' | 'C' | 'g' | 'c'))
        .count();
    gc_count as f64 / sequence.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // ── Unit tests ────────────────────────────────────────────────────────

    #[test]
    fn gc_content_of_empty_sequence_is_zero() {
        assert_eq!(gc_content(""), 0.0);
    }

    #[test]
    fn gc_content_of_all_gc_bases_is_one() {
        assert_eq!(gc_content("GCGC"), 1.0);
        assert_eq!(gc_content("gcgc"), 1.0);
    }

    #[test]
    fn gc_content_of_all_at_bases_is_zero() {
        assert_eq!(gc_content("ATAT"), 0.0);
    }

    #[test]
    fn gc_content_of_mixed_sequence() {
        // ATGC: 2 GC out of 4 bases = 0.5
        assert_eq!(gc_content("ATGC"), 0.5);
    }

    // ── Property-based tests ──────────────────────────────────────────────
    //
    // proptest! generates 512 random cases (configured in proptest.toml).
    // On first failure it writes a seed to proptest-regressions/ — commit
    // that file so CI replays the failing case on every subsequent run.

    proptest! {
        #[test]
        fn gc_content_is_always_in_unit_interval(seq in "[ACGTacgt]*") {
            let result = gc_content(&seq);
            prop_assert!(result >= 0.0, "gc_content was negative: {result}");
            prop_assert!(result <= 1.0, "gc_content exceeded 1.0: {result}");
        }

        #[test]
        fn gc_content_of_all_gc_sequence_is_one(len in 1usize..100) {
            let seq: String = "GC".chars().cycle().take(len).collect();
            prop_assert_eq!(gc_content(&seq), 1.0);
        }

        #[test]
        fn gc_content_of_all_at_sequence_is_zero(len in 1usize..100) {
            let seq: String = "AT".chars().cycle().take(len).collect();
            prop_assert_eq!(gc_content(&seq), 0.0);
        }
    }
}
