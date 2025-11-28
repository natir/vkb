"""Tests for the `annotation` module."""

# std import
from __future__ import annotations

import random

# 3rd party import
import numpy

# project import
import generator


def test_annotation_gnomad() -> None:
    """Check annotation gnomad."""
    random.seed(42)
    numpy.random.seed(42)

    gnomad_ann = list(generator.annotation._generator(generator.annotation.AnnotationType.Gnomad)(10))

    truth = [
        (0.5388, 118, 219), (0.3608, 70, 194), (0.0053, 1, 190),
        (0.7526, 143, 190), (0.0038, 1, 263), (0.9435, 217, 230),
        (0.0331, 6, 181), (0.0362, 8, 221), (0.1866, 39, 209),
        (0.0894, 11, 123)
    ]  # fmt: skip

    assert gnomad_ann == truth


def test_annotation_clinvar() -> None:
    """Check annotation clinvar."""
    random.seed(42)
    numpy.random.seed(42)

    value = list(generator.annotation._generator(generator.annotation.AnnotationType.Clinvar)(10))

    truth = [
        "Uncertain_significance", "Benign", "Likely_benign", "Likely_benign",
        "Uncertain_significance", "Uncertain_significance",
        "Conflicting_classifications", "Likely_benign",
        "Uncertain_significance", "Benign"
    ]  # fmt: skip

    assert value == truth


def test_annotation_vepsnpeff() -> None:
    """Check annotation vepsnpeff."""
    random.seed(42)
    numpy.random.seed(42)

    value = list(generator.annotation._generator(generator.annotation.AnnotationType.VepSnpeff)(10))

    truth = [
        ("ENSG00000013278", "ENST00000046048", "True", "MODIFIER", "downstream_gene_variant"),
        ("ENSG00000028289", "ENST00000023434", "True", "MODIFIER", "coding_sequence_variant"),
        ("ENSG00000081482", "ENST00000021395", "True", "MODIFIER", "gene_variant"),
        ("ENSG00000014165", "ENST00000013905", "True", "MODIFIER", "3_prime_UTR_variant"),
        ("ENSG00000040495", "ENST00000076237", "True", "MODIFIER", "coding_sequence_variant"),
        ("ENSG00000083563", "ENST00000036062", "True", "MODIFIER", "regulatory_region_variant"),
        ("ENSG00000081426", "ENST00000064987", "True", "MODIFIER", "downstream_gene_variant"),
        ("ENSG00000087236", "ENST00000046463", "True", "MODIFIER", "transcript_variant"),
        ("ENSG00000010851", "ENST00000030926", "True", "MODIFIER", "coding_sequence_variant"),
        ("ENSG00000054597", "ENST00000046421", "True", "MODIFIER", "5_prime_UTR_variant")
    ]  # fmt: skip

    assert value == truth


def test_annotation_annotsv() -> None:
    """Check annotation annotsv."""
    random.seed(42)
    numpy.random.seed(42)

    value = list(generator.annotation._generator(generator.annotation.AnnotationType.AnnotSv)(10))

    truth = [
        ("ENSG00000046048", "ENST00000042098", "3_prime_UTR_variant", "MODIFIER"),
        ("ENSG00000098696", "ENST00000081482", "inframe_insertion", "MODERATE"),
        ("ENSG00000013905", "ENST00000022280", "gene_fusion", "HIGH"),
        ("ENSG00000013478", "ENST00000083563", "inframe_deletion", "MODERATE"),
        ("ENSG00000081426", "ENST00000064987", "inframe_insertion", "MODERATE"),
        ("ENSG00000010851", "ENST00000030926", "inframe_deletion", "MODERATE"),
        ("ENSG00000030379", "ENST00000038221", "exon_variant", "MODIFIER"),
        ("ENSG00000022156", "ENST00000059797", "exon_variant", "MODIFIER"),
        ("ENSG00000089131", "ENST00000044671", "missense_variant", "MODERATE"),
        ("ENSG00000080284", "ENST00000026361", "regulatory_region_variant", "MODIFIER")
    ]  # fmt: skip

    assert value == truth
