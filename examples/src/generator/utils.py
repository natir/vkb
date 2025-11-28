"""A module for utils object and function."""

# std import
import collections
import collections.abc
import functools
import math
import random

# project import
import generator

# 3rd party import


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
