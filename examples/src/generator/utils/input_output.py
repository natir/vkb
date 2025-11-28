"""A module for input/output utils function and object."""

# std import
import enum
import logging
import pathlib

# 3rd party import
import polars
import pyarrow
import pyarrow.parquet

# project import


logger = logging.getLogger("utils.input_output")


@enum.unique
class OutputFormat(enum.StrEnum):
    """Enumeration of output type support."""

    Csv = "csv"
    Parquet = "parquet"


def write_df(df: polars.DataFrame, output_path: pathlib.Path, output_format: OutputFormat) -> None:
    """Write polars dataframe in output_path in correct format."""
    df = df.cast({key: value for key, value in COLUMN2SCHEMA.items() if key in df.schema})

    if output_format == OutputFormat.Csv:
        df.write_csv(output_path)
    elif output_format == OutputFormat.Parquet:
        table = df.to_arrow()
        table = table.cast(pyarrow.schema([
            COLUMN2ARROWSCHEMA[col] for col in df.schema.names()
        ]))

        pyarrow.parquet.write_table(table, output_path)
    else:
        logger.error(f"Output format: {output_format} isn't support.")


COLUMN2SCHEMA = {
    "chromosome": polars.String,
    "start": polars.Int64,
    "end": polars.Int64,
    "reference": polars.String,
    "alternate": polars.String,
    "second_chromosome": polars.String,
    "second_start": polars.Int64,
    "second_end": polars.Int64,
    "variant_class": polars.String,
    "an": polars.Int64,
    "gnomad_af": polars.Float64,
    "gnomad_an": polars.Int64,
    "gnomad_ac": polars.Int64,
    "clinvar_clnsig": polars.String,
    "impact": polars.String,
    "effect": polars.String,
    "gene_id": polars.String,
    "transcript_id": polars.String,
    "annotsv_impact": polars.String,
    "annotsv_effect": polars.String,
    "annotsv_gene_id": polars.String,
    "annotsv_transcript_id": polars.String,
    "canonical": polars.Boolean,
    "sample_name": polars.String,
    "genotype": polars.String,
    "inheritance": polars.String,
    "ac": polars.Int64,
    "af": polars.Float64,
    "affected": polars.Boolean,
    "preindication": polars.String,
    "hpos": polars.String,
    "karyotypic_sex": polars.String,
    "vkb_ac": polars.Int64,
}

COLUMN2ARROWSCHEMA = {
    "chromosome": pyarrow.field("chromosome", type=pyarrow.string(), nullable=False),
    "start": pyarrow.field("start", type=pyarrow.int64(), nullable=False),
    "end": pyarrow.field("end", type=pyarrow.int64(), nullable=False),
    "reference": pyarrow.field("reference", type=pyarrow.string(), nullable=False),
    "alternate": pyarrow.field("alternate", type=pyarrow.string(), nullable=False),
    "second_chromosome": pyarrow.field("second_chromosome", type=pyarrow.string(), nullable=True),
    "second_start": pyarrow.field("second_start", type=pyarrow.int64(), nullable=True),
    "second_end": pyarrow.field("second_end", type=pyarrow.int64(), nullable=True),
    "variant_class": pyarrow.field("variant_class", type=pyarrow.string(), nullable=False),
    "an": pyarrow.field("an", type=pyarrow.int64(), nullable=True),
    "gnomad_af": pyarrow.field("gnomad_af", type=pyarrow.float64(), nullable=True),
    "gnomad_an": pyarrow.field("gnomad_an", type=pyarrow.int64(), nullable=True),
    "gnomad_ac": pyarrow.field("gnomad_ac", type=pyarrow.int64(), nullable=True),
    "clinvar_clnsig": pyarrow.field("clinvar_clnsig", type=pyarrow.string(), nullable=True),
    "impact": pyarrow.field("impact", type=pyarrow.string(), nullable=True),
    "effect": pyarrow.field("effect", type=pyarrow.string(), nullable=True),
    "gene_id": pyarrow.field("gene_id", type=pyarrow.string(), nullable=True),
    "transcript_id": pyarrow.field("transcript_id", type=pyarrow.string(), nullable=True),
    "annotsv_impact": pyarrow.field("annotsv_impact", type=pyarrow.string(), nullable=True),
    "annotsv_effect": pyarrow.field("annotsv_effect", type=pyarrow.string(), nullable=True),
    "annotsv_gene_id": pyarrow.field("annotsv_gene_id", type=pyarrow.string(), nullable=True),
    "annotsv_transcript_id": pyarrow.field("annotsv_transcript_id", type=pyarrow.string(), nullable=True),
    "canonical": pyarrow.field("canonical", type=pyarrow.bool_(), nullable=True),
    "sample_name": pyarrow.field("sample_name", type=pyarrow.string(), nullable=True),
    "genotype": pyarrow.field("genotype", type=pyarrow.string(), nullable=False),
    "inheritance": pyarrow.field("inheritance", type=pyarrow.string(), nullable=False),
    "ac": pyarrow.field("ac", type=pyarrow.int64(), nullable=True),
    "af": pyarrow.field("af", type=pyarrow.float64(), nullable=True),
    "affected": pyarrow.field("affected", type=pyarrow.bool_(), nullable=True),
    "preindication": pyarrow.field("preindication", type=pyarrow.string(), nullable=False),
    "hpos": pyarrow.field("hpos", type=pyarrow.string(), nullable=False),
    "karyotypic_sex": pyarrow.field("karyotypic_sex", type=pyarrow.string(), nullable=False),
    "vkb_ac": pyarrow.field("vkb_ac", type=pyarrow.int64(), nullable=False),
}
