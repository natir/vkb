"""A module for random utils function."""

# std import
import collections
import collections.abc
import functools
import math
import random

# 3rd party import
import numpy

# project import
import generator


def random_choice[**P, R](
    func: collections.abc.Callable[P, R],
) -> collections.abc.Callable[P, R]:
    """Wrap function that return random choices value."""

    @functools.wraps(func)
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> R:
        """Wrap function."""
        parameter = func(*args, **kwargs)
        if "k" in parameter:
            return random.choices(**parameter)  # noqa: S311 it's not cryptographic random choices

        return random.choices(**parameter)[0]  # noqa: S311 it's not cryptographic random choices

    return wrapper


@random_choice
def _chromosome_name() -> str:
    """Choose a chromosome name."""
    return {
        "population": generator.consts.CHR_NAME,
    }


@random_choice
def _variant_class() -> str:
    """Choose a variant_class."""
    return {
        "population": list(generator.consts.VariantClass),
        "weights": [
            16,
            4,
            4,
            1,
            1,
            1,
            1,
            1,
            1,
        ],
    }


@random_choice
@functools.lru_cache(generator.consts.NUM_CHR)
def _position_of_event(chrom_name: str) -> dict[str : list[int]]:
    """Choose position of an event on chromosome."""
    centromere_size = math.floor(generator.consts.CHR2LEN[chrom_name] * generator.consts.CENTROMERE_RATIO)

    len_before_centromere = generator.consts.CHR2CENTROMERE_START[chrom_name]
    len_after_centromere = (
        generator.consts.CHR2LEN[chrom_name] - centromere_size - generator.consts.CHR2CENTROMERE_START[chrom_name]
    )

    return {
        "population": list(range(generator.consts.CHR2LEN[chrom_name])),
        "weights": [generator.consts.DEFAULT_WEIGHT] * len_before_centromere
        + [generator.consts.LOW_WEIGHT] * centromere_size
        + [generator.consts.DEFAULT_WEIGHT] * len_after_centromere,
    }


@random_choice
def _length_variant(variant_class: generator.consts.VariantClass) -> int:
    """Choose a length of variant."""
    if variant_class in {generator.consts.VariantClass.SNP, generator.consts.VariantClass.BND}:
        return {"population": [1]}

    if variant_class in {generator.consts.VariantClass.SINS, variant_class, generator.consts.VariantClass.SDEL}:
        return {
            "population": list(range(2, 51)),
            "weights": [51 - x for x in range(2, 51)],
        }

    return {"population": list(range(100, 1000, 100)), "weights": [1000 - x for x in range(100, 1000, 100)]}


@random_choice
def _dna(variant_class: generator.consts.VariantClass, length: int, *, reference: bool = True) -> int:
    """Generate a dna of variant."""
    if (
        variant_class == generator.consts.VariantClass.SNP
        or (variant_class == generator.consts.VariantClass.SINS and reference)
        or (variant_class == generator.consts.VariantClass.SDEL and not reference)
    ):
        return {"population": generator.consts.DNA_ALPHABET, "k": 1}

    if (variant_class == generator.consts.VariantClass.SINS and not reference) or (
        variant_class == generator.consts.VariantClass.SDEL and reference
    ):
        return {
            "population": generator.consts.DNA_ALPHABET,
            "k": length,
        }

    return {
        "population": ["*"],
        "k": 1,
    }


@random_choice
@functools.lru_cache(1)
def _ratio() -> float:
    """Generate a random float value between 0 and 1."""
    return {"population": [denominator / 1000 for denominator in range(1, 1000)]}


def _integer_power_law(shape: float, max_value: int) -> int:
    """Generate a random interger number following a power law."""
    value = numpy.random.power(a=shape, size=1)

    return math.ceil(value[0] * max_value)


def _integer_gaussian_law(mean: int, stddev: float) -> int:
    """Generate a random interger number following a gaussian law."""
    value = numpy.random.normal(loc=mean, scale=stddev, size=1)

    return math.floor(value[0])


@random_choice
def _clinsig() -> str:
    """Generate a random clinsig."""
    return {
        "population": [
            "Benign",
            "Likely_benign",
            "Uncertain_significance",
            "Conflicting_classifications",
            "Likely_pathogenic",
            "Pathogenic",
        ],
        "weights": [
            209830,
            995608,
            1938364,
            149623,
            104875,
            174542,
        ],
    }


def _ensgt_id() -> str:
    """Generate a number with 5 digit to simulate an ENSG or ENST id."""
    return random.randint(10_000, 99_999)  # noqa: S311 it's not cryptographic random choices


@random_choice
def _effect(impact: str) -> str:
    """Generate effect from impact."""
    return generator.consts.IMPACT2EFFECT[impact]


@random_choice
def _impact() -> str:
    """Generate impact."""
    return {
        "population": generator.consts.IMPACT,
        "weights": [1, 2, 4, 4],
    }


@random_choice
@functools.lru_cache(10)
def _sample_id(max_sample_id: int) -> str:
    """Generate sample name."""
    return {
        "population": range(1, max_sample_id + 1),
    }


def _n_sample(number_of_sample: int, shape: float = 1.0) -> int:
    value = numpy.random.power(a=shape, size=1)

    return math.ceil(value[0] * number_of_sample)


@random_choice
def _genotypes() -> str:
    """Generate genotypes."""
    return {"population": generator.consts.GENOTYPES, "weights": [1, 1, 0]}


@random_choice
def _inheritance() -> str:
    """Generate inheritance."""
    return {"population": generator.consts.INHERITANCES, "weights": [1, 4, 4, 1, 1]}


@random_choice
def _preindication() -> str:
    """Generate preindication."""
    return {"population": generator.consts.PREINDICATION}


@random_choice
def _preindication2hpos(preindication: str) -> str:
    """Generate a hpos from preindication."""
    return generator.consts.HPO_CHOICES[preindication]


@random_choice
def _karyotypic_sex() -> str:
    """Generate a karyotypic_sex."""
    return generator.consts.KARYOTYPIC_SEX
