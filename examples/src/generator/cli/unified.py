"""Module contains total subcommand entry point function."""

# std import
import logging
import pathlib

# 3rd party import
import click
import polars

# project import
import generator
from generator import cli


@cli.main.command(name="unified")
@click.option(
    "-o",
    "--output-path",
    help="Output path",
    type=click.Path(writable=True, allow_dash=True, path_type=pathlib.Path),
    required=True,
)
@click.option(
    "-a",
    "--annotation-types",
    help="Annotation type",
    type=click.Choice(generator.annotation.AnnotationType),
    required=True,
    multiple=True,
)
@click.option(
    "-f",
    "--output-format",
    help="Output format",
    type=click.Choice(generator.utils.input_output.OutputFormat, case_sensitive=False),
    required=True,
)
@click.option(
    "-v",
    "--number-variant",
    help="Number of variant",
    type=click.IntRange(1),
    default=500,
)
@click.option(
    "-s",
    "--number-sample",
    help="Number of sample",
    type=click.IntRange(1),
    default=50,
)
@click.option(
    "-c",
    "--coverage",
    help="Target coverage",
    type=int,
    default=100,  # numbre of sample times 2
)
@click.option(
    "-n",
    "--not-aggregate-columns",
    help="which columns aren't aggregate to agregate",
    type=str,
    multiple=True,
    default=("genotype", "sample_name"),
)
def unified(
    output_path: pathlib.Path,
    output_format: generator.utils.input_output.OutputFormat,
    annotation_types: list[generator.annotation.AnnotationType],
    *,
    number_variant: int = 1000,
    number_sample: int = 50,
    coverage: int = 100,
    not_aggregate_columns: tuple[str] = ("genotype", "sample_name"),
) -> None:
    """Create data for unified catalog table."""
    logger = logging.getLogger("total")

    logger.debug(
        f"parameter: {output_path=} {output_format=} {annotation_types=} {number_variant=} {number_sample=} {coverage=} {not_aggregate_columns=}"
    )

    ## Generate data and
    variants_df = generator.variant.polars_df(number_variant)

    df = generator.genotyping.edit_df(variants_df, number_sample)

    symptom_df = generator.symptom.polars_df(number_sample)

    df = df.join(symptom_df, on="sample_name")

    coverage_df = polars.concat(
        [generator.coverage.polars_df(chrom_name, coverage) for chrom_name in generator.consts.CHR2LEN]
    )

    df = df.join(coverage_df, left_on=["chromosome", "start"], right_on=["chromosome", "position"])

    for annotation_type in annotation_types:
        annot_df = generator.annotation.edit_df(variants_df, annotation_type)
        join_set = {*annot_df.schema.names()} - {*generator.annotation._schema(annotation_type).keys()}
        df = df.join(annot_df, on=join_set, how="left")

    ## Aggregate data
    df = df.with_columns(
        genotype_int=polars.col("genotype")
        .str.replace("Wild", "0")
        .str.replace("Heterozygote", "1")
        .str.replace("Homozygote", "2")
        .cast(polars.Int64)
    )

    column_order = df.schema.names()
    column_order.remove("genotype_int")
    column_order.append("vkb_ac")

    column_order = [col_name for col_name in column_order if col_name not in not_aggregate_columns]
    aggregations_set = {*df.schema.names()} - set(not_aggregate_columns)
    df = df.group_by(aggregations_set).agg(vkb_ac=polars.col("genotype_int").sum())

    df = df.select(column_order)
    df = df.sort(column_order)

    generator.utils.input_output.write_df(df, output_path, output_format)
