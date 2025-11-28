//! Subcommand init

/* std use */

/* crate use */

/* project use */
use crate::catalog;
use crate::config;
use crate::error;
use crate::iceberg;
use crate::parser;

use crate::iceberg::catalog::Catalog as _;

#[derive(clap::Parser, std::fmt::Debug, std::clone::Clone)]
pub struct Csv2unified {
    /// Input data path
    #[clap(short = 'i', long = "input-path")]
    input_path: std::path::PathBuf,

    /// Tables use to create unified table
    #[clap(short = 't', long = "tables")]
    tables: Vec<catalog::Table>,

    /// Partition use
    #[clap(short = 'p', long = "partitions")]
    partitions: Vec<catalog::PartitionGroup>,

    /// Columns not present in input
    #[clap(short = 'c', long = "ignore-columns")]
    ignore_columns: Vec<String>,
}

impl Csv2unified {
    pub fn input_path(&self) -> &std::path::PathBuf {
        &self.input_path
    }

    pub fn tables(&self) -> &[catalog::Table] {
        &self.tables
    }

    pub fn partitions(&self) -> &[catalog::PartitionGroup] {
        &self.partitions
    }

    pub fn ignore_columns(&self) -> &[String] {
        &self.ignore_columns
    }
}

pub async fn main(config: config::Config, subcmd: &Csv2unified) -> error::Result<()> {
    log::info!("Start create unified database.");
    catalog::unified::create(
        config.unified_path(),
        subcmd.tables(),
        subcmd.partitions(),
        subcmd.ignore_columns(),
    )
    .await?;
    log::info!("End create unified database.");

    let catalog =
        iceberg::catalog::SqliteFilesystem::from_path(config.unified_path(), "unified").await?;

    log::info!(
        "Start insertion of {} data in unified database.",
        subcmd.input_path().display()
    );

    // Read input csv and add data in unified
    let namespace = iceberg_rust::catalog::namespace::Namespace::try_new(&["unified".to_string()])?;

    for table_id in catalog.list_tabulars(&namespace).await?.iter() {
        log::info!("Start insertion in table {}.", table_id);

        let stream = parser::path2recordbatchstream(
            subcmd.input_path(),
            subcmd.tables().to_vec(),
            subcmd.ignore_columns().iter().cloned().collect(),
            Some(true),
            Some(b','),
        )
        .await?;

        let mut table = match catalog.clone().load_tabular(table_id).await? {
            iceberg_rust::catalog::tabular::Tabular::Table(t) => t,
            _ => anyhow::bail!("View or MaterializeView are not support"),
        };

        let data_files =
            iceberg_rust::arrow::write::write_parquet_partitioned(&table, stream, None).await?;

        let transaction = table.new_transaction(None);
        transaction.append_data(data_files).commit().await?;
        log::info!("End insertion in table {}.", table_id);
    }

    log::info!(
        "End insertion of {} data in unified database.",
        subcmd.input_path().display()
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
}
