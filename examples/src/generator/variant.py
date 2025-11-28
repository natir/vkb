"""Module contains class and function to generate variant."""

# std import
import typing

# 3rd party import
import polars

# project import
import generator.utils


def generate_variant(number_variant: int = 100) -> typing.Iterator[tuple[str, int, int, str, str, str, str, int, int]]:
    """Generate variant."""
    for _ in range(number_variant):
        # independant value
        chromosome = generator.utils.random._chromosome_name()
        variant_class = generator.utils.random._variant_class()

        # dependant value
        start = generator.utils.random._position_of_event(chromosome)
        length = generator.utils.random._length_variant(variant_class)
        end = start + length

        reference = "".join(generator.utils.random._dna(variant_class, length))
        alternate = "".join(generator.utils.random._dna(variant_class, length, reference=False))

        if variant_class in {
            generator.consts.VariantClass.SNP,
            generator.consts.VariantClass.SINS,
            generator.consts.VariantClass.SDEL,
            generator.consts.VariantClass.DEL,
            generator.consts.VariantClass.INS,
        }:
            second_chromosome = None
            second_start = None
            second_end = None
        elif variant_class == generator.consts.VariantClass.INV:
            second_chromosome = chromosome
            second_start = end
            second_end = start
        elif variant_class in {generator.consts.VariantClass.DUP, generator.consts.VariantClass.TRS}:
            second_chromosome = chromosome
            second_start = start
            second_end = end
        else:
            second_chromosome = generator.utils.random._chromosome_name()
            second_start = generator.utils.random._position_of_event(second_chromosome)
            second_end = second_start + 1

        yield (
            chromosome,
            start,
            end,
            reference,
            alternate,
            str(variant_class),
            second_chromosome,
            second_start,
            second_end,
        )


def polars_df(number_variant: int = 100) -> polars.DataFrame:
    """Generate a polars df."""
    lf = polars.LazyFrame(
        generate_variant(number_variant),
        schema={
            "chromosome": polars.String,
            "start": polars.Int64,
            "end": polars.Int64,
            "reference": polars.String,
            "alternate": polars.String,
            "variant_class": polars.String,
            "second_chromosome": polars.String,
            "second_start": polars.Int64,
            "second_end": polars.Int64,
        },
    )

    return lf.unique().collect()
