"""Module contains variant subcommand entry point function."""

# std import
import logging
import pathlib

# 3rd party import
import click

# project import
import generator
from generator import cli


@cli.main.command(name="variant")
@click.option(
    "-o",
    "--output-path",
    help="Output path",
    type=click.Path(writable=True, allow_dash=True, path_type=pathlib.Path),
    required=True,
)
@click.option(
    "-n",
    "--number-variant",
    help="Number of variant",
    type=click.IntRange(1),
    default=500,
)
@click.option(
    "-f",
    "--output-format",
    help="Output format",
    type=click.Choice(generator.utils.input_output.OutputFormat),
    required=True,
)
def variant(
    output_path: pathlib.Path,
    output_format: generator.utils.input_output.OutputFormat,
    *,
    number_variant: int = 500,
) -> None:
    """Create variant."""
    logger = logging.getLogger("variant")

    logger.debug(f"parameter: {output_path=} {output_format=}")
    df = generator.variant.polars_df(number_variant)

    df = df.sort(df.schema.names())

    generator.utils.input_output.write_df(df, output_path, output_format)
