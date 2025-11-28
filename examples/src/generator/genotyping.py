"""Module contains class and function to generate genotyping."""

# std import
import typing

# 3rd party import
import polars

# project import
import generator


def variants2genotypes(
    rows: typing.Iterator[tuple[typing.Any]], number_of_sample: int
) -> typing.Iterator[tuple[typing.Any]]:
    """Generate genotyping of variant in rows."""
    for row in rows:
        for _ in range(generator.utils.random._n_sample(number_of_sample)):
            yield (
                *row,
                f"sample_{generator.utils.random._sample_id(number_of_sample)}",
                generator.utils.random._genotypes(),
                generator.utils.random._inheritance(),
            )


def edit_df(df: polars.DataFrame, number_of_sample: int) -> polars.DataFrame:
    """Edit variant dataframe to add genotyping information."""
    genotyping_df = polars.LazyFrame(
        data=variants2genotypes(df.iter_rows(), number_of_sample),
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
            "sample_name": polars.String,
            "genotype": polars.String,
            "inheritance": polars.String,
        },
    )

    return genotyping_df.collect()
