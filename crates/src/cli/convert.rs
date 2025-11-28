//! Subcommand convert

/* std use */

/* crate use */
use iceberg::catalog::Catalog as _;

/* project use */
use crate::catalog;
use crate::config;
use crate::error;
use crate::iceberg;

#[derive(clap::Parser, std::fmt::Debug, std::clone::Clone)]
pub struct Convert {
    /// Input path
    #[clap(short = 'i', long = "input-path")]
    input_path: std::path::PathBuf,

    /// Input type
    #[clap(short = 't', long = "type")]
    input_type: InputType,

    /// Tables where data are write
    #[clap(short = 'T', long = "tables")]
    tables: Vec<catalog::Table>,

    /// Overwrite catalog
    #[clap(short = 'o', long = "overwrite")]
    overwrite: bool,
}

impl Convert {
    pub fn input_path(&self) -> &std::path::PathBuf {
        &self.input_path
    }

    pub fn input_type(&self) -> &InputType {
        &self.input_type
    }

    pub fn tables(&self) -> &[catalog::Table] {
        &self.tables
    }

    pub fn overwrite(&self) -> bool {
        self.overwrite
    }
}

#[derive(clap::ValueEnum, std::fmt::Debug, std::clone::Clone)]
pub enum InputType {
    Csv,
    Gvcf,
    Json,
    Phenopacket,
    Tsv,
    Vcf,
}

pub async fn main(config: config::Config, _subcmd: &Convert) -> error::Result<()> {
    if config.exploded_path().exists() {
        log::warn!("Exploded path ");
    }

    let _catalog =
        iceberg::catalog::SqliteFilesystem::from_path(config.exploded_path(), "exploded").await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
}
