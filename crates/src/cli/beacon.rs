//! Subcommand init

/* std use */

/* crate use */

/* project use */
use crate::config;
use crate::error;
use crate::rest_api;

#[derive(clap::Parser, std::fmt::Debug, std::clone::Clone)]
pub struct Beacon {}

impl Beacon {}

#[cfg(feature = "rest_api")]
pub async fn main(config: config::Config, _subcmd: &Beacon) -> error::Result<()> {
    let port = config.beacon().port();
    let address = config.beacon().address();

    let config = rocket::Config {
        port,
        address,
        log_level: rocket::config::LogLevel::Debug,
        ..rocket::Config::debug_default()
    };

    log::info!("Beacon server address http://{address}:{port}");
    rest_api::rocket(config).launch().await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
}
