//! Subcommand aggregate

/* std use */

/* crate use */

/* project use */
use crate::catalog;
use crate::config;
use crate::error;
use crate::iceberg;

use crate::iceberg::catalog::Catalog as _;

#[derive(clap::Parser, std::fmt::Debug, std::clone::Clone)]
pub struct Aggregate {
    /// Tables use to create unified table
    #[clap(short = 't', long = "tables")]
    tables: Vec<catalog::Table>,

    /// Name of columns to drop
    #[clap(short = 'd', long = "drop-columns")]
    drop_columns: Vec<String>,

    /// Method of aggregation
    #[clap(short = 'm', long = "method")]
    method: Method,

    /// Partition use
    #[clap(short = 'p', long = "partitions")]
    partitions: Vec<catalog::PartitionGroup>,
}

impl Aggregate {
    pub fn tables(&self) -> &[catalog::Table] {
        &self.tables
    }

    pub fn drop_columns(&self) -> &[String] {
        &self.drop_columns
    }

    pub fn method(&self) -> &Method {
        &self.method
    }

    pub fn partitions(&self) -> &[catalog::PartitionGroup] {
        &self.partitions
    }
}

#[derive(clap::ValueEnum, std::fmt::Debug, std::clone::Clone)]
pub enum Method {
    Genotype,
}

pub async fn main(config: config::Config, subcmd: &Aggregate) -> error::Result<()> {
    if config.unified_path().exists() {
        log::info!("Start clean output path.");
        std::fs::remove_dir_all(config.unified_path())?;
        log::info!("End clean output path.");
    }

    log::info!("Start create unified database.");
    catalog::unified::create(
        config.unified_path(),
        subcmd.tables(),
        subcmd.partitions(),
        subcmd.drop_columns(),
    )
    .await?;
    log::info!("End create unified database.");

    let _exploded_catalog =
        iceberg::catalog::SqliteFilesystem::from_path(config.exploded_path(), "exploded").await?;
    let _unified_catalog =
        iceberg::catalog::SqliteFilesystem::from_path(config.unified_path(), "unified").await?;

    // Use exploded catalog to generate data to integrate in unified
    log::error!("Aggregation of exploded catalog aren't yet support");

    Ok(())
}

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
}
