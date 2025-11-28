"""Module contains class and function to generate annotation."""

# std import
import collections
import enum
import typing

# 3rd party import
import polars

# project import
import generator


@enum.unique
class AnnotationType(enum.StrEnum):
    """Enumeration of annotation could be generate."""

    Gnomad = "gnomad"
    Clinvar = "clinvar"
    VepSnpeff = "vep_snpeff"
    AnnotSv = "annotsv"


def annotation_type2lazy_constructor(
    annotation_type: AnnotationType, number_of_record: int = 100
) -> dict[str, typing.Any]:
    """Create parameter use by LazyFrame to build it."""
    return {"data": _generator(annotation_type)(number_of_record), "schema": _schema(annotation_type)}


def _generator(annotation_type: AnnotationType) -> collections.abc.Callable[[int], typing.Iterator[tuple[typing.Any]]]:
    """Generate value of annotation dataframe."""
    if annotation_type == AnnotationType.Gnomad:

        def __generator(number_of_record: int) -> typing.Iterator[tuple[float, int, int]]:
            """Gnomad data generator."""
            for _ in range(number_of_record):
                an = generator.utils.random._integer_gaussian_law(200, 40.0)
                ac = generator.utils.random._integer_power_law(0.5, an)

                yield (round(ac / an, 4), ac, an)

    elif annotation_type == AnnotationType.Clinvar:

        def __generator(number_of_record: int) -> typing.Iterator[tuple[str]]:
            """Clinvar data generator."""
            for _ in range(number_of_record):
                yield (generator.utils.random._clinsig())

    elif annotation_type == AnnotationType.VepSnpeff:

        def __generator(number_of_record: int) -> typing.Iterator[tuple[str, str, str, str, str]]:
            """VepSnpeff data generator."""
            impact = generator.utils.random._impact()
            for _ in range(number_of_record):
                yield (
                    f"ENSG000000{generator.utils.random._ensgt_id()}",
                    f"ENST000000{generator.utils.random._ensgt_id()}",
                    True,
                    impact,
                    generator.utils.random._effect(impact),
                )

    else:

        def __generator(number_of_record: int) -> typing.Iterator[tuple[str, str, str, str]]:
            """AnnotSv data generator."""
            for _ in range(number_of_record):
                impact = generator.utils.random._impact()
                effect = generator.utils.random._effect(impact)

                yield (
                    f"ENSG000000{generator.utils.random._ensgt_id()}",
                    f"ENST000000{generator.utils.random._ensgt_id()}",
                    effect,
                    impact,
                )

    return __generator


def _schema(annotation_type: AnnotationType) -> dict[str, polars.datatypes.DataType]:
    """Get schema associate to AnnotationType."""
    if annotation_type == AnnotationType.Gnomad:
        return {
            "gnomad_af": polars.Float64,
            "gnomad_ac": polars.Int64,
            "gnomad_an": polars.Int64,
        }
    if annotation_type == AnnotationType.Clinvar:
        return {
            "clinvar_clnsig": polars.String,
        }
    if annotation_type == AnnotationType.VepSnpeff:
        return {
            "gene_id": polars.String,
            "transcript_id": polars.String,
            "canonical": polars.Boolean,
            "impact": polars.String,
            "effect": polars.String,
        }
    return {
        "annotsv_gene_id": polars.String,
        "annotsv_transcript_id": polars.String,
        "annotsv_impact": polars.String,
        "annotsv_effect": polars.String,
    }


def edit_df(df: polars.DataFrame, annotation_type: AnnotationType) -> polars.DataFrame:
    """Edit variant dataframe to add annoation match with annotation type."""
    if annotation_type != AnnotationType.AnnotSv:
        df = df.drop("second_chromosome", "second_start", "second_end")
        df = df.filter(
            polars.col("variant_class").is_in(
                {
                    generator.consts.VariantClass.SNP,
                    generator.consts.VariantClass.SINS,
                    generator.consts.VariantClass.SDEL,
                }
            )
        )
    else:
        df = df.filter(
            polars.col("variant_class")
            .is_in(
                {
                    generator.consts.VariantClass.SNP,
                    generator.consts.VariantClass.SINS,
                    generator.consts.VariantClass.SDEL,
                }
            )
            .not_()
        )

    annotation_df = polars.LazyFrame(
        **annotation_type2lazy_constructor(annotation_type, number_of_record=df.height)
    ).collect()

    return polars.concat([df, annotation_df], how="horizontal")
