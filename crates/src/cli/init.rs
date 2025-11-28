//! Subcommand init

/* std use */

use std::io::Write as _;

/* crate use */

/* project use */
use crate::catalog;
use crate::config;
use crate::error;
use crate::parser;
use crate::variant_id;

#[derive(clap::Parser, std::fmt::Debug, std::clone::Clone)]
pub struct Init {
    /// Exploded catalog path, if directory not exist full path will be generate
    #[clap(short = 'e', long = "exploded-path")]
    exploded_path: Option<std::path::PathBuf>,

    /// Unifieded catalog path, if directory not exist full path will be generate
    #[clap(short = 'u', long = "unified-path")]
    unified_path: Option<std::path::PathBuf>,

    /// Vkb variant id type use in this vkb warehouse
    #[clap(short = 'i', long = "id-type")]
    id_type: variant_id::VariantId,

    /// Reference genome file
    #[clap(short = 'r', long = "reference-path")]
    reference_path: Option<std::path::PathBuf>,

    /// Beacon port
    #[clap(short = 'p', long = "port")]
    port: Option<u16>,

    /// Beacon adress
    #[clap(short = 'a', long = "address")]
    address: Option<String>,

    /// Overwrite
    #[clap(short = 'o', long = "overwrite", action=clap::ArgAction::SetTrue)]
    overwrite: bool,
}

impl Init {
    pub fn exploded_path(&self, warehouse_path: &std::path::Path) -> std::path::PathBuf {
        self.exploded_path
            .clone()
            .unwrap_or(warehouse_path.join("exploded"))
    }

    pub fn unified_path(&self, warehouse_path: &std::path::Path) -> std::path::PathBuf {
        self.unified_path
            .clone()
            .unwrap_or(warehouse_path.join("unified"))
    }

    pub fn id_type(&self) -> &variant_id::VariantId {
        &self.id_type
    }

    pub fn reference_path(&self) -> &Option<std::path::PathBuf> {
        &self.reference_path
    }

    pub fn port(&self) -> u16 {
        self.port.unwrap_or(8080)
    }

    pub fn address(&self) -> error::Result<core::net::IpAddr> {
        Ok(self
            .address
            .clone()
            .unwrap_or("127.0.0.1".to_string())
            .parse()?)
    }
}

pub async fn main(warehouse_path: &std::path::PathBuf, subcmd: &Init) -> error::Result<()> {
    if subcmd.overwrite && warehouse_path.exists() {
        log::info!("Start clean previous warehouse directory.");
        std::fs::remove_dir_all(warehouse_path)?;
        log::info!("End clean previous warehouse directory.");
    }

    if !warehouse_path.exists() {
        log::info!("Start create warehouse directory.");
        std::fs::create_dir_all(warehouse_path)?;
        log::info!("End create warehouse directory.");
    }

    let ref_offset_path = match (subcmd.id_type(), subcmd.reference_path()) {
        (variant_id::VariantId::VkbId, Some(path)) => {
            log::info!("Start build reference offset file.");

            let ref_offset_path = warehouse_path.join("reference_offset.csv");

            parser::fasta::fasta_path2ref_offset(path, &ref_offset_path)?;
            log::info!("End build reference offset file.");
            Some(ref_offset_path)
        }
        (variant_id::VariantId::VkbId, None) => anyhow::bail!(error::Error::VkbIdNeedReference),
        (_, _) => None,
    };

    let exploded_path = subcmd.exploded_path(warehouse_path);
    let unified_path = subcmd.unified_path(warehouse_path);

    let config_path = warehouse_path.as_path().join("vkb.toml");
    log::info!("Start write {} configuraton file.", config_path.display());
    let config = config::Config::new(
        &exploded_path,
        &unified_path,
        subcmd.id_type(),
        &ref_offset_path,
        &Some(config::Beacon::new(subcmd.port(), subcmd.address()?)),
    );

    std::fs::File::create(&config_path)?.write_all(toml::to_string_pretty(&config)?.as_bytes())?;
    log::info!("End write {} configuraton file.", config_path.display());

    if !exploded_path.exists() {
        log::info!("Start create exploded directory.");
        catalog::exploded::create(exploded_path).await?;
        log::info!("End create exploded directory.");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
}
