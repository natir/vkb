//! Variant Knowledge Base

#![warn(missing_docs)]

/* std use */

/* crate use */
use anyhow::Context as _;
use clap::Parser as _;

/* project use */
use vkb::cli;
use vkb::config;
use vkb::error;

fn main() -> error::Result<()> {
    // Parse argument
    let arguments = cli::Arguments::parse();

    // Setup logger
    stderrlog::new()
        .module(module_path!())
        .quiet(arguments.quiet())
        .verbosity(arguments.verbosity())
        .timestamp(arguments.timestamp())
        .init()
        .context("stderrlog already create a logger")?;

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(arguments.threads()?)
        .thread_name("vkb_worker")
        .build()?;

    let config_path = arguments.warehouse().as_path().join("vkb.toml");
    let config = match (arguments.subcommand(), config_path.exists()) {
        (_, true) => config::Config::from_path(arguments.warehouse().join("vkb.toml")), // configuration file exist perfect
        (cli::SubCommand::Init(_), false) => Ok(config::Config::default()), // configuration not exist but user request init not trouble
        (_, false) => Err(anyhow::anyhow!(error::Error::MissingConfigFile)), // no configuration file we must stop
    }?;

    match arguments.subcommand() {
        cli::SubCommand::Init(subcmd) => {
            runtime.block_on(async { vkb::cli::init::main(arguments.warehouse(), subcmd).await })
        }
        cli::SubCommand::Convert(subcmd) => {
            runtime.block_on(async { vkb::cli::convert::main(config, subcmd).await })
        }
        cli::SubCommand::Aggregate(subcmd) => {
            runtime.block_on(async { vkb::cli::aggregate::main(config, subcmd).await })
        }
        cli::SubCommand::Csv2unified(subcmd) => {
            runtime.block_on(async { vkb::cli::csv2unified::main(config, subcmd).await })
        }
        #[cfg(feature = "rest_api")]
        cli::SubCommand::Beacon(subcmd) => {
            runtime.block_on(async { vkb::cli::beacon::main(config, subcmd).await })
        }
    }
}
