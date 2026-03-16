"""Tests for the core module.

Covers three layers:
- Unit tests  — fixed inputs, verify exact outputs.
- Property tests — ``@given`` generates random inputs and checks invariants.

When adding new core functions:
1. Write at least one unit test for the happy path.
2. Write at least one ``@given`` test for any mathematical invariant
   (commutativity, associativity, idempotency, round-trip, etc.).
"""

from hypothesis import given
from hypothesis import strategies as st

from {{crate_name}} import gc_content

DNA_ALPHABET = st.text(alphabet="ACGTacgt", min_size=0, max_size=200)


# ── Unit tests ────────────────────────────────────────────────────────────────


def test_gc_content_of_empty_sequence_is_zero() -> None:
    assert gc_content("") == 0.0


def test_gc_content_of_all_gc_bases_is_one() -> None:
    assert gc_content("GCGC") == 1.0
    assert gc_content("gcgc") == 1.0


def test_gc_content_of_all_at_bases_is_zero() -> None:
    assert gc_content("ATAT") == 0.0


def test_gc_content_of_mixed_sequence() -> None:
    # ATGC: 2 GC bases out of 4 = 0.5
    assert gc_content("ATGC") == 0.5


# ── Property-based tests ──────────────────────────────────────────────────────
#
# Hypothesis saves failing examples to .hypothesis/examples/ — commit that
# directory so CI replays every known-failing case automatically.


@given(sequence=DNA_ALPHABET)
def test_gc_content_is_always_in_unit_interval(sequence: str) -> None:
    result = gc_content(sequence)
    assert 0.0 <= result <= 1.0


@given(length=st.integers(1, 100))
def test_gc_content_of_all_gc_sequence_is_one(length: int) -> None:
    sequence = "GC" * length
    assert gc_content(sequence) == 1.0


@given(length=st.integers(1, 100))
def test_gc_content_of_all_at_sequence_is_zero(length: int) -> None:
    sequence = "AT" * length
    assert gc_content(sequence) == 0.0
