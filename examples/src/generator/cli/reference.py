"""Module contains reference subcommand entry point function."""

# std import
import logging
import pathlib

# 3rd party import
import click

# project import
import generator
from generator import cli


@cli.main.command(name="reference")
@click.option(
    "-o",
    "--output-path",
    help="Output path",
    type=click.Path(writable=True, allow_dash=True, path_type=pathlib.Path),
    required=True,
)
def reference(
    output_path: pathlib.Path,
) -> None:
    """Create reference in fasta format file."""
    logger = logging.getLogger("reference")

    logger.debug(f"parameter: {output_path=}")

    with open(output_path, "w") as fh:
        for (chrom_name, length) in generator.consts.CHR2LEN.items():
            print(f">{chrom_name}", file=fh)
            print("".join(generator.utils.random._dna(generator.consts.VariantClass.SDEL, length)), file=fh)
