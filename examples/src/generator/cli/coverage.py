"""Module contains coverage subcommand entry point function."""

# std import
import logging
import pathlib

# 3rd party import
import click
import polars

# project import
import generator
from generator import cli


@cli.main.command(name="coverage")
@click.option(
    "-o",
    "--output-path",
    help="Output path",
    type=click.Path(writable=True, allow_dash=True, path_type=pathlib.Path),
    required=True,
)
@click.option(
    "-c",
    "--coverage",
    help="Target coverage",
    type=int,
    default=40,
    required=True,
)
@click.option(
    "-f",
    "--output-format",
    help="Output format",
    type=click.Choice(generator.utils.input_output.OutputFormat),
    required=True,
)
def coverage(
    output_path: pathlib.Path,
    *,
    coverage: int = 40,
    output_format: generator.utils.input_output.OutputFormat = generator.utils.input_output.OutputFormat.Csv,
) -> None:
    """Create coverage curve."""
    logger = logging.getLogger("coverage")

    logger.debug(f"parameter: {output_path=} {coverage=} {output_format=}")

    dfs = []
    for chrom_name in generator.consts.CHR2LEN:
        dfs.append(generator.coverage.polars_df(chrom_name, coverage))

    df = polars.concat(dfs)
    df = df.sort(df.schema.names())

    generator.utils.input_output.write_df(df, output_path, output_format)
