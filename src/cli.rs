use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "sunbrook-cli", about = "Validate Sunbrook partner feed manifests")]
pub struct CliArgs {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Validate {
        #[arg(long, default_value = "v2")]
        schema: String,
        path: String,
    },
}
