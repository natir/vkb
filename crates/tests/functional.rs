//! Functional test check regression in help message

/* std use */

/* crate use */
use strum::IntoEnumIterator as _;

/* project use */
#[cfg(all(feature = "bin", feature = "request"))]
use vkb::iceberg::catalog::Catalog as _;

#[cfg(feature = "bin")]
const INIT_STDERR_A: &[u8] = b"INFO Start create warehouse directory.
INFO End create warehouse directory.
";

#[cfg(feature = "bin")]
const INIT_STDERR_REF_FILE: &[u8] = b"INFO Start build reference offset file.
INFO End build reference offset file.
";

#[cfg(feature = "bin")]
const INIT_STDERR_B: &[u8] = b"INFO Start write ";

#[cfg(feature = "bin")]
const INIT_STDERR_C: &[u8] = b"/vkb.toml configuraton file.
INFO End write ";

#[cfg(feature = "bin")]
const INIT_STDERR_D: &[u8] = b"/vkb.toml configuraton file.
INFO Start create exploded directory.
INFO End create exploded directory.
";

#[cfg(feature = "bin")]
fn _init_warehouse<P>(
    warehouse_path: P,
    vkb_id: vkb::variant_id::VariantId,
) -> vkb::error::Result<()>
where
    P: std::convert::AsRef<std::path::Path>,
{
    let mut cmd = assert_cmd::cargo_bin_cmd!("vkb");
    cmd.args(vec![
        "-vvv",
        "-w",
        &format!("{}", warehouse_path.as_ref().display()),
        "init",
        "-e",
        &format!("{}", warehouse_path.as_ref().join("exploded").display()),
        "-u",
        &format!("{}", warehouse_path.as_ref().join("unified").display()),
        "-i",
        &vkb_id.to_string(),
    ]);

    if let vkb::variant_id::VariantId::VkbId = vkb_id {
        cmd.args(["-r", "tests/data/default/reference.fasta"]);
    }

    let assert = cmd.assert();

    let mut truth_stderr = INIT_STDERR_A.to_vec();
    if let vkb::variant_id::VariantId::VkbId = vkb_id {
        truth_stderr.extend_from_slice(INIT_STDERR_REF_FILE);
    }
    truth_stderr.extend_from_slice(INIT_STDERR_B);
    truth_stderr.extend_from_slice(format!("{}", warehouse_path.as_ref().display()).as_bytes());
    truth_stderr.extend_from_slice(INIT_STDERR_C);
    truth_stderr.extend_from_slice(format!("{}", warehouse_path.as_ref().display()).as_bytes());
    truth_stderr.extend_from_slice(INIT_STDERR_D);

    assert.success().stderr(truth_stderr).stdout(b"" as &[u8]);

    Ok(())
}

#[cfg(feature = "bin")]
#[test]
fn init_warehouse() -> vkb::error::Result<()> {
    let temp_dir = tempfile::tempdir()?;
    let temp_path = temp_dir.path();

    let warehouse_path = temp_path.join("warehouse_uuid3");
    _init_warehouse(&warehouse_path, vkb::variant_id::VariantId::Uuid3)?;

    let warehouse_path = temp_path.join("warehouse_uuid5");
    _init_warehouse(&warehouse_path, vkb::variant_id::VariantId::Uuid5)?;

    let warehouse_path = temp_path.join("warehouse_vkbid");
    _init_warehouse(&warehouse_path, vkb::variant_id::VariantId::VkbId)?;

    let mut ref2offset: Vec<(String, u64)> =
        vkb::parser::csv::load_reference_offset(warehouse_path.join("reference_offset.csv"))?
            .into_iter()
            .collect();

    ref2offset.sort();

    assert_eq!(
        ref2offset,
        vec![
            ("chr1".to_string(), 0),
            ("chr2".to_string(), 16384),
            ("chr3".to_string(), 24576),
            ("chr4".to_string(), 28672),
            ("chr5".to_string(), 30720)
        ]
    );

    Ok(())
}

#[cfg(feature = "bin")]
const LOAD_CSV_UNIFIED_A: &[u8] = b"INFO Start create unified database.
INFO End create unified database.
INFO Start insertion of ";

const LOAD_CSV_UNIFIED_B: &[u8] = b" data in unified database.
INFO Start insertion in table unified.";

const LOAD_CSV_UNIFIED_C: &[u8] = b".
INFO End insertion in table unified.";

const LOAD_CSV_UNIFIED_D: &[u8] = b".
INFO End insertion of ";

const LOAD_CSV_UNIFIED_E: &[u8] = b" data in unified database.
";

#[cfg(feature = "bin")]
fn _load_csv_unified<P, Q>(
    warehouse_path: P,
    csv_path: Q,
    partition: vkb::catalog::PartitionGroup,
    tables: &[&str],
    ignore_columns: &[&str],
) -> vkb::error::Result<()>
where
    P: std::convert::AsRef<std::path::Path>,
    Q: std::convert::AsRef<std::path::Path>,
{
    let mut cmd = assert_cmd::cargo_bin_cmd!("vkb");
    cmd.args(vec![
        "-vvv",
        "-w",
        &format!("{}", warehouse_path.as_ref().display()),
        "csv2unified",
        "-i",
        &format!("{}", csv_path.as_ref().display()),
        "-p",
        &format!("{}", partition),
    ]);

    for table in tables {
        cmd.args(vec!["-t", table]);
    }

    for column in ignore_columns {
        cmd.args(vec!["-c", column]);
    }

    let assert = cmd.assert();

    let mut truth_stderr = LOAD_CSV_UNIFIED_A.to_vec();
    truth_stderr.extend_from_slice(format!("{}", csv_path.as_ref().display()).as_bytes());
    truth_stderr.extend_from_slice(LOAD_CSV_UNIFIED_B);
    truth_stderr.extend_from_slice(format!("{}", partition).as_bytes());
    truth_stderr.extend_from_slice(LOAD_CSV_UNIFIED_C);
    truth_stderr.extend_from_slice(format!("{}", partition).as_bytes());
    truth_stderr.extend_from_slice(LOAD_CSV_UNIFIED_D);
    truth_stderr.extend_from_slice(format!("{}", csv_path.as_ref().display()).as_bytes());
    truth_stderr.extend_from_slice(LOAD_CSV_UNIFIED_E);

    assert.success().stderr(truth_stderr).stdout(b"" as &[u8]);

    Ok(())
}

#[cfg(feature = "bin")]
#[test]
fn load_csv_unified_full() -> vkb::error::Result<()> {
    let temp_dir = tempfile::tempdir()?;
    let temp_path = temp_dir.path();

    for partition in vkb::catalog::PartitionGroup::iter() {
        let warehouse_path = temp_path.join(format!("warehouse_{}", partition));
        _init_warehouse(&warehouse_path, vkb::variant_id::VariantId::Uuid3)?;

        _load_csv_unified(
            &warehouse_path,
            "tests/data/default/unified_full.csv",
            partition,
            &[
                "variant",
                "genotyping",
                "symptom",
                "coverage",
                "gnomad",
                "clinvar",
                "vep",
                "annotsv",
                "aggregation",
            ],
            &[],
        )?;
    }

    Ok(())
}

#[cfg(feature = "bin")]
#[test]
fn load_csv_unified() -> vkb::error::Result<()> {
    let temp_dir = tempfile::tempdir()?;
    let temp_path = temp_dir.path();

    for partition in vkb::catalog::PartitionGroup::iter() {
        match partition {
            vkb::catalog::PartitionGroup::AnnotationGenomeSample
            | vkb::catalog::PartitionGroup::AnnotationSample
            | vkb::catalog::PartitionGroup::AnnotationSampleGenome
            | vkb::catalog::PartitionGroup::GenomeAnnotationSample
            | vkb::catalog::PartitionGroup::GenomeSample
            | vkb::catalog::PartitionGroup::GenomeSampleAnnotation
            | vkb::catalog::PartitionGroup::Sample
            | vkb::catalog::PartitionGroup::SampleAnnotation
            | vkb::catalog::PartitionGroup::SampleAnnotationGenome
            | vkb::catalog::PartitionGroup::SampleGenome => continue,
            _ => (),
        }

        let warehouse_path = temp_path.join(format!("warehouse_{}", partition));
        _init_warehouse(&warehouse_path, vkb::variant_id::VariantId::Uuid3)?;

        _load_csv_unified(
            &warehouse_path,
            "tests/data/default/unified.csv",
            partition,
            &[
                "variant",
                "genotyping",
                "symptom",
                "coverage",
                "gnomad",
                "clinvar",
                "vep",
                "annotsv",
                "aggregation",
            ],
            &["sample_name", "genotype"],
        )?;
    }

    Ok(())
}

#[cfg(all(feature = "bin", feature = "request"))]
#[tokio::test]
async fn variant_queries_sequence() -> vkb::error::Result<()> {
    let temp_dir = tempfile::tempdir()?;
    let temp_path = temp_dir.path();
    let warehouse_path = temp_path.join("warehouse");

    _init_warehouse(&warehouse_path, vkb::variant_id::VariantId::Uuid3)?;
    _load_csv_unified(
        &warehouse_path,
        "tests/data/default/variant.csv",
        vkb::catalog::PartitionGroup::Genome,
        &["variant"],
        &[],
    )?;

    let unified_catalog = vkb::iceberg::catalog::SqliteFilesystem::from_path(
        warehouse_path.join("unified"),
        "unified",
    )
    .await?;

    let ctx = vkb::request::sessions(unified_catalog, "unified", &["genome"]).await?;
    let record_batchs =
        vkb::request::variant_queries::sequence(ctx.clone(), "genome", "chr4", 239, "T", "C")
            .await?;

    datafusion::assert_batches_sorted_eq!(
        [
            "+------------+-------+-----+-----------+-----------+--------------------------------+-------------------+--------------+------------+",
            "| chromosome | start | end | reference | alternate | variant_class                  | second_chromosome | second_start | second_end |",
            "+------------+-------+-----+-----------+-----------+--------------------------------+-------------------+--------------+------------+",
            "| chr4       | 239   | 240 | T         | C         | single_nucleotide_polymorphism |                   |              |            |",
            "+------------+-------+-----+-----------+-----------+--------------------------------+-------------------+--------------+------------+",
        ],
        &record_batchs
    );

    Ok(())
}

#[cfg(all(feature = "bin", feature = "request"))]
#[tokio::test]
async fn variant_queries_range() -> vkb::error::Result<()> {
    let temp_dir = tempfile::tempdir()?;
    let temp_path = temp_dir.path();
    let warehouse_path = temp_path.join("warehouse");

    _init_warehouse(&warehouse_path, vkb::variant_id::VariantId::Uuid3)?;
    _load_csv_unified(
        &warehouse_path,
        "tests/data/default/variant.csv",
        vkb::catalog::PartitionGroup::Genome,
        &["variant"],
        &[],
    )?;

    let unified_catalog = vkb::iceberg::catalog::SqliteFilesystem::from_path(
        warehouse_path.join("unified"),
        "unified",
    )
    .await?;

    let ctx = vkb::request::sessions(unified_catalog, "unified", &["genome"]).await?;
    let record_batchs =
        vkb::request::variant_queries::range(ctx.clone(), "genome", "chr4", 239, 1239, None, None)
            .await?;

    datafusion::assert_batches_sorted_eq!(
        [
            "+------------+-------+------+-----------+--------------------------------------------+--------------------------------+-------------------+--------------+------------+",
            "| chromosome | start | end  | reference | alternate                                  | variant_class                  | second_chromosome | second_start | second_end |",
            "+------------+-------+------+-----------+--------------------------------------------+--------------------------------+-------------------+--------------+------------+",
            "| chr4       | 1133  | 1134 | A         | G                                          | single_nucleotide_polymorphism |                   |              |            |",
            "| chr4       | 1154  | 1196 | C         | ATACCGACGGAACCTCGCAAGGCCTGTACAACAGGGCGTCTC | small_insertion                |                   |              |            |",
            "| chr4       | 1183  | 1184 | A         | A                                          | single_nucleotide_polymorphism |                   |              |            |",
            "| chr4       | 239   | 240  | T         | C                                          | single_nucleotide_polymorphism |                   |              |            |",
            "| chr4       | 416   | 417  | C         | G                                          | single_nucleotide_polymorphism |                   |              |            |",
            "| chr4       | 518   | 519  | A         | T                                          | single_nucleotide_polymorphism |                   |              |            |",
            "| chr4       | 846   | 847  | G         | C                                          | single_nucleotide_polymorphism |                   |              |            |",
            "| chr4       | 916   | 917  | A         | A                                          | single_nucleotide_polymorphism |                   |              |            |",
            "| chr4       | 923   | 932  | *         | *                                          | insertion                      |                   |              |            |",
            "+------------+-------+------+-----------+--------------------------------------------+--------------------------------+-------------------+--------------+------------+",
        ],
        &record_batchs
    );

    Ok(())
}
