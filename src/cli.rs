use clap::{Parser, Subcommand, Args};
use std::path::PathBuf;


#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Adds posts/documents to blog/site
    New(NewArgs),
    /// Depoly blog/site to Nostr relays
    Deploy(DeployArgs),
}

#[derive(Args, Debug)]
pub struct DeployArgs {
    #[arg(short = 'k', long)]
    pub private_key: String,

    #[arg(short, long, value_name = "DIR")]
    pub path: PathBuf,
}

#[derive(Args, Debug)]
pub struct NewArgs {
    #[arg(short = 't', long)]
    pub title: String,
}
