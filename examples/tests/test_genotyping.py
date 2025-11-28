"""Tests for the `variant` module."""

# std import
from __future__ import annotations

import random

# 3rd party import
import numpy

# project import
import generator


def test_coverage() -> None:
    """Check coverage class produce correct value."""
    random.seed(42)
    numpy.random.seed(42)

    variants = list(generator.variant.generate_variant(10))

    truth = [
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
    ]  # fmt: skip

    assert variants == truth

    genotyping = list(generator.genotyping.variants2genotypes(variants, 4))

    truth = [
        ("chr4", 512, 513, "T", "T", "single_nucleotide_polymorphism", None, None, None, "sample_4", "Heterozygote", "Paternal"),
        ("chr4", 512, 513, "T", "T", "single_nucleotide_polymorphism", None, None, None, "sample_3", "Heterozygote", "Paternal"),
        ("chr5", 393, 394, "A", "T", "single_nucleotide_polymorphism", None, None, None, "sample_4", "Heterozygote", "Maternal"),
        ("chr5", 393, 394, "A", "T", "single_nucleotide_polymorphism", None, None, None, "sample_3", "Homozygote", "Paternal"),
        ("chr5", 393, 394, "A", "T", "single_nucleotide_polymorphism", None, None, None, "sample_1", "Heterozygote", "Biparental"),
        ("chr5", 393, 394, "A", "T", "single_nucleotide_polymorphism", None, None, None, "sample_4", "Homozygote", "Denovo"),
        ("chr1", 9689, 9690, "A", "T", "single_nucleotide_polymorphism", None, None, None, "sample_4", "Heterozygote", "Denovo"),
        ("chr1", 9689, 9690, "A", "T", "single_nucleotide_polymorphism", None, None, None, "sample_2", "Homozygote", "Maternal"),
        ("chr1", 9689, 9690, "A", "T", "single_nucleotide_polymorphism", None, None, None, "sample_4", "Homozygote", "Maternal"),
        ("chr5", 842, 843, "C", "A", "single_nucleotide_polymorphism", None, None, None, "sample_3", "Homozygote", "Biparental"),
        ("chr5", 842, 843, "C", "A", "single_nucleotide_polymorphism", None, None, None, "sample_2", "Homozygote", "Maternal"),
        ("chr5", 842, 843, "C", "A", "single_nucleotide_polymorphism", None, None, None, "sample_3", "Homozygote", "Paternal"),
        ("chr5", 86, 87, "G", "T", "single_nucleotide_polymorphism", None, None, None, "sample_4", "Heterozygote", "Paternal"),
        ("chr5", 499, 542, "CTGTGTTAACAAACTCCACGTTATACGTTTGGAACCAGGCTCG", "C", "small_deletion", None, None, None, "sample_3", "Homozygote", "Paternal"),
        ("chr2", 4184, 4185, "T", "G", "single_nucleotide_polymorphism", None, None, None, "sample_2", "Heterozygote", "Paternal"),
        ("chr2", 8173, 8174, "A", "A", "single_nucleotide_polymorphism", None, None, None, "sample_1", "Homozygote", "Maternal"),
        ("chr2", 8173, 8174, "A", "A", "single_nucleotide_polymorphism", None, None, None, "sample_1", "Heterozygote", "Biparental"),
        ("chr2", 8173, 8174, "A", "A", "single_nucleotide_polymorphism", None, None, None, "sample_1", "Homozygote", "Maternal"),
        ("chr2", 8173, 8174, "A", "A", "single_nucleotide_polymorphism", None, None, None, "sample_1", "Homozygote", "Unknow"),
        ("chr1", 13283, 13296, "A", "CGTGGATTTCTAC", "small_insertion", None, None, None, "sample_3", "Homozygote", "Maternal"),
        ("chr1", 13283, 13296, "A", "CGTGGATTTCTAC", "small_insertion", None, None, None, "sample_4", "Homozygote", "Paternal"),
        ("chr1", 13283, 13296, "A", "CGTGGATTTCTAC", "small_insertion", None, None, None, "sample_2", "Homozygote", "Maternal"),
        ("chr3", 3633, 3642, "*", "*", "copy_number_deletion", "chr3", 3633, 3642, "sample_3", "Heterozygote", "Unknow"),
        ("chr3", 3633, 3642, "*", "*", "copy_number_deletion", "chr3", 3633, 3642, "sample_1", "Homozygote", "Paternal"),
        ("chr3", 3633, 3642, "*", "*", "copy_number_deletion", "chr3", 3633, 3642, "sample_4", "Homozygote", "Paternal")
    ]  # fmt: skip

    assert genotyping == truth
