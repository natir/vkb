"""Module contains genotyping subcommand entry point function."""

# std import
import logging
import pathlib

# 3rd party import
import click

# project import
import generator
from generator import cli


@cli.main.command(name="symptom")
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
def symptom(
    output_path: pathlib.Path,
    number_sample: int,
    *,
    output_format: generator.utils.input_output.OutputFormat = generator.utils.input_output.OutputFormat.Csv,
) -> None:
    """Create vkb symptom table (medical information)."""
    logger = logging.getLogger("symptom")

    logger.debug(f"parameter: {output_path=} {number_sample=} {output_format=}")

    symptom_df = generator.symptom.polars_df(number_sample)

    symptom_df = symptom_df.sort(symptom_df.schema.names())

    generator.utils.input_output.write_df(symptom_df, output_path, output_format)
