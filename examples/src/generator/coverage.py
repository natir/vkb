"""Module contains class and function to generate coverage."""

# std import
import collections.abc

# 3rd party import
import intervaltree
import polars

# project import
import generator.consts
import generator.utils


def _coverages_generator(chrom_name: str, coverage: int, *, read_len: int = 150) -> collections.abc.Iterable[int]:
    """Generate coverage of a chromosome."""
    chrom_len = generator.consts.CHR2LEN[chrom_name]
    num_reads = chrom_len * coverage // read_len

    reads_interval = intervaltree.IntervalTree()
    for read_number in range(num_reads):
        start = generator.utils.random._position_of_event(chrom_name)
        while start + read_len > chrom_len:
            start = generator.utils.random._position_of_event(chrom_name)

        reads_interval[start : start + read_len] = read_number

    for pos in range(chrom_len):
        yield len(reads_interval[pos])


def polars_df(chrom_name: str, coverage: int, *, read_len: int = 150) -> polars.DataFrame:
    """Generate a polars df."""
    chrom_len = generator.consts.CHR2LEN[chrom_name]

    return polars.DataFrame(
        {
            "chromosome": [chrom_name] * chrom_len,
            "position": list(range(chrom_len)),
            "an": list(_coverages_generator(chrom_name, coverage, read_len=read_len)),
        }
    )
