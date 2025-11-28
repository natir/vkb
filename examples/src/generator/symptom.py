"""Module contains class and function to generate symptom."""

# std import
import typing

# 3rd party import
import polars

# project import
import generator


def generate_symptom(number_of_sample: int) -> typing.Iterator[tuple[typing.Any]]:
    """Generate genotyping of variant in rows."""
    for sample_id in range(1, number_of_sample + 1):
        preindication = generator.utils.random._preindication()
        hpos = generator.utils.random._preindication2hpos(preindication)
        yield (
            f"sample_{sample_id}",
            True,
            preindication,
            hpos,
            generator.utils.random._karyotypic_sex(),
        )


def polars_df(number_of_sample: int) -> polars.DataFrame:
    """Edit variant dataframe to add genotyping information."""
    genotyping_df = polars.LazyFrame(
        data=generate_symptom(number_of_sample),
        schema={
            "sample_name": polars.String,
            "affected": polars.Boolean,
            "preindication": polars.String,
            "hpos": polars.String,
            "karyotypic_sex": polars.String,
        },
    )

    return genotyping_df.collect()
