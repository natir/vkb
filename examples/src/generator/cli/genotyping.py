"""Module contains genotyping subcommand entry point function."""

# std import
import logging
import pathlib

# 3rd party import
import click
import polars

# project import
import generator
from generator import cli


@cli.main.command(name="genotyping")
@click.option(
    "-v",
    "--variant-input-path",
    help="Variant input path",
    type=click.Path(writable=True, allow_dash=True, path_type=pathlib.Path),
    required=True,
)
@click.option(
    "-o",
    "--output-path",
    help="Output path",
    type=click.Path(writable=True, allow_dash=True, path_type=pathlib.Path),
    required=True,
)
@click.option(
    "-n",
    "--number-sample",
    help="Number of sample",
    type=click.IntRange(1),
    required=True,
)
@click.option(
    "-f",
    "--output-format",
    help="Output format",
    type=click.Choice(generator.utils.input_output.OutputFormat),
    required=True,
)
def genotyping(
    variant_input_path: pathlib.Path,
    output_path: pathlib.Path,
    number_sample: int,
    *,
    output_format: generator.utils.input_output.OutputFormat = generator.utils.input_output.OutputFormat.Csv,
) -> None:
    """Create genotyping required variant."""
    logger = logging.getLogger("genotyping")

    logger.debug(f"parameter: {variant_input_path=} {output_path=} {output_format=}")

    variant_df = polars.read_csv(variant_input_path)

    genotyping_df = generator.genotyping.edit_df(variant_df, number_sample)

    genotyping_df = genotyping_df.sort(genotyping_df.schema.names())
    generator.utils.input_output.write_df(genotyping_df, output_path, output_format)
