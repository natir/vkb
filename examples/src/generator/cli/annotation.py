"""Module contains annotation subcommand entry point function."""

# std import
import logging
import pathlib

# 3rd party import
import click
import polars

# project import
import generator
from generator import cli


@cli.main.command(name="annotation")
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
    "-a",
    "--annotation-type",
    help="Annotation type",
    type=click.Choice(generator.annotation.AnnotationType),
    required=True,
)
@click.option(
    "-f",
    "--output-format",
    help="Output format",
    type=click.Choice(generator.utils.input_output.OutputFormat),
    required=True,
)
def annotation(
    variant_input_path: pathlib.Path,
    output_path: pathlib.Path,
    annotation_type: generator.annotation.AnnotationType,
    *,
    output_format: generator.utils.input_output.OutputFormat = generator.utils.input_output.OutputFormat.Csv,
) -> None:
    """Create annotation required variant."""
    logger = logging.getLogger("annotation")

    logger.debug(f"parameter: {variant_input_path=} {output_path=} {annotation_type=} {output_format=}")

    variant_df = polars.read_csv(variant_input_path)

    annotation_df = generator.annotation.edit_df(variant_df, annotation_type)

    annotation_df = annotation_df.sort(annotation_df.schema.names())

    generator.utils.input_output.write_df(annotation_df, output_path, output_format)
