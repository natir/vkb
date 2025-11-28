//! All configuration related stuff

/* std use */

/* crate use */
use figment::providers::Format as _;

/* module declaration */

/* project use */
use crate::error;
use crate::variant_id;

/* public reexport */

#[derive(
    std::fmt::Debug, std::clone::Clone, serde::Deserialize, serde::Serialize, std::default::Default,
)]
pub struct Config {
    /// Path to exploded catalog
    exploded_path: std::path::PathBuf,

    /// Path to unified catalog
    unified_path: std::path::PathBuf,

    /// Type of variant id use in this warehouse
    id_type: variant_id::VariantId,

    /// Path to reference offset, default:
    reference_offset: Option<std::path::PathBuf>,

    /// Beacon server configuration
    beacon: Option<Beacon>,
}

#[derive(
    std::fmt::Debug, std::clone::Clone, std::marker::Copy, serde::Deserialize, serde::Serialize,
)]
pub struct Beacon {
    port: u16,
    address: core::net::IpAddr,
}

impl std::default::Default for Beacon {
    fn default() -> Self {
        Beacon {
            port: 8080,
            address: core::net::IpAddr::V4(core::net::Ipv4Addr::new(127, 0, 0, 1)),
        }
    }
}

impl Beacon {
    pub fn new(port: u16, address: core::net::IpAddr) -> Self {
        Beacon { port, address }
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn address(&self) -> core::net::IpAddr {
        self.address
    }
}

impl Config {
    pub fn new(
        exploded_path: &std::path::Path,
        unified_path: &std::path::Path,
        id_type: &variant_id::VariantId,
        reference_offset: &Option<std::path::PathBuf>,
        beacon: &Option<Beacon>,
    ) -> Self {
        Config {
            exploded_path: exploded_path.to_path_buf(),
            unified_path: unified_path.to_path_buf(),
            id_type: id_type.clone(),
            reference_offset: reference_offset.clone(),
            beacon: *beacon,
        }
    }

    pub fn from_path(path: std::path::PathBuf) -> error::Result<Config> {
        Ok(figment::Figment::new()
            .merge(figment::providers::Toml::file(path))
            .extract()?)
    }

    /// Path to exploded catalog
    pub fn exploded_path(&self) -> &std::path::PathBuf {
        &self.exploded_path
    }

    /// Path to unified catalog
    pub fn unified_path(&self) -> &std::path::PathBuf {
        &self.unified_path
    }

    /// Type of variant id use in this warehouse
    pub fn id_type(&self) -> &variant_id::VariantId {
        &self.id_type
    }

    /// Path to reference offset, default: warehouse_path + "reference_offset.csv"
    pub fn reference_offset<P>(&self, warehouse_path: P) -> std::path::PathBuf
    where
        P: std::convert::AsRef<std::path::Path>,
    {
        self.reference_offset
            .clone()
            .unwrap_or(warehouse_path.as_ref().join("reference_offset.csv"))
            .to_path_buf()
    }

    /// Beacon configuration
    pub fn beacon(&self) -> Beacon {
        self.beacon.unwrap_or_default()
    }
}
