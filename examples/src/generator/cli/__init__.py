"""Module contains cli entry point function."""

# std import
import logging
import random
import sys

# 3rd party import
import click
import numpy

# project import


@click.group(name="generator", context_settings={"help_option_names": ["-h", "--help"]}, chain=True)
@click.pass_context
@click.option(
    "-t",
    "--threads",
    help="Number of threads usable",
    default=1,
    type=click.IntRange(0),
    show_default=True,
)
@click.option(
    "-s",
    "--seed",
    help="Seed of random",
    default=42,
    type=int,
    show_default=True,
)
@click.option("-v", "--verbose", help="Verbosity level", count=True, type=click.IntRange(0, 4))
@click.option("-V", "--version", help="Show version of generator", type=bool)
def main(
    ctx: click.Context,
    *,
    threads: int = 1,
    seed: int = 42,
    verbose: int = 0,
    version: bool = False,
) -> None:
    """Run generator."""
    logging.basicConfig(
        style="{",
        format="{asctime} - {name}:{levelname}: {message}",
        encoding="utf-8",
        level=(4 - verbose) * 10,  # Python choose a strange logging levels order
        stream=sys.stderr,
    )

    logger = logging.getLogger("main")

    logger.debug(f"parameter: {threads=} {seed=} {verbose=} {version=}")

    ctx.obj = {
        "threads": threads,
    }

    random.seed(seed)
    numpy.random.seed(seed)


# module import required after main definition
from generator.cli import annotation  # noqa: E402 F401 these import should be here
from generator.cli import coverage  # noqa: E402 F401 these import should be here
from generator.cli import genotyping  # noqa: E402 F401 these import should be here
from generator.cli import reference  # noqa: E402 F401 these import should be here
from generator.cli import symptom  # noqa: E402 F401 these import should be here
from generator.cli import unified  # noqa: E402 F401 these import should be here
from generator.cli import variant  # noqa: E402 F401 these import should be here
