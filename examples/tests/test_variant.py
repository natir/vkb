"""Tests for the `variant` module."""

# std import
from __future__ import annotations

import random

# 3rd party import
# project import
import generator


def test_coverage() -> None:
    """Check coverage class produce correct value."""
    random.seed(42)

    variants = list(generator.variant.generate_variant(10))

    assert variants == [
        ("chr4", 512, 513, "T", "T", "single_nucleotide_polymorphism", None, None, None),
        ("chr5", 393, 394, "A", "T", "single_nucleotide_polymorphism", None, None, None),
        ("chr1", 9689, 9690, "A", "T", "single_nucleotide_polymorphism", None, None, None),
        ("chr5", 842, 843, "C", "A", "single_nucleotide_polymorphism", None, None, None),
        ("chr5", 86, 87, "G", "T", "single_nucleotide_polymorphism", None, None, None),
        ("chr5", 499, 542, "CTGTGTTAACAAACTCCACGTTATACGTTTGGAACCAGGCTCG", "C", "small_deletion", None, None, None),
        ("chr2", 4184, 4185, "T", "G", "single_nucleotide_polymorphism", None, None, None),
        ("chr2", 8173, 8174, "A", "A", "single_nucleotide_polymorphism", None, None, None),
        ("chr1", 13283, 13296, "A", "CGTGGATTTCTAC", "small_insertion", None, None, None),
        ("chr3", 3633, 3642, "*", "*", "copy_number_deletion", "chr3", 3633, 3642),
    ]
