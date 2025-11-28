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

    value = list(generator.symptom.generate_symptom(10))

    truth = [
        ("sample_0", True, "Marfan syndrome", "HP:0001166;HP:0100775;HP:0002435", "XY"),
        ("sample_1", True, "Alport syndrome", "HP:0000822;HP:0012735;HP:0002094;HP:0000093", "XX"),
        ("sample_2", True, "Marfan syndrome", "HP:0001166;HP:0100775;HP:0002435", "XY"),
        ("sample_3", True, "Alport syndrome", "HP:0000478;HP:0000083;HP:0000407;HP:0000790;HP:0012735", "XY"),
        ("sample_4", True, "Alport syndrome", "HP:0000478;HP:0000083;HP:0000407;HP:0000790;HP:0012735", "XX"),
        ("sample_5", True, "Marfan syndrome", "HP:0001166;HP:0100775;HP:0002435", "XY"),
        ("sample_6", True, "Marfan syndrome", "HP:0001166;HP:0100775;HP:0002435", "XX"),
        ("sample_7", True, "Marfan syndrome", "HP:0001166;HP:0100775;HP:0002435", "XY"),
        ("sample_8", True, "Marfan syndrome", "HP:0001166;HP:0100775;HP:0002435", "XY"),
        ("sample_9", True, "Alport syndrome", "HP:0000822;HP:0012735;HP:0002094;HP:0000093", "XX"),
    ]
    assert value == truth
