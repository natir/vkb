"""A module to generate data to test and evaluate vkb."""

# std import

# 3rd party import

# project import
from generator import annotation
from generator import consts
from generator import coverage
from generator import genotyping
from generator import symptom
from generator import utils
from generator import variant

__all__: list[str] = [
    "annotation",
    "consts",
    "coverage",
    "genotyping",
    "symptom",
    "utils",
    "variant",
]

__version__: str = "0.1.0"
