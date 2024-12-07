use clap::{Parser, Subcommand, Args, ArgAction};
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
    /// Deploy blog/site to Nostr relays
    Deploy(DeployArgs),
}

#[derive(Args, Debug)]
pub struct DeployArgs {
    #[arg(short = 'k', long)]
    pub private_key: String,

    #[arg(short = 'd', long, value_name = "DIR")]
    pub path: PathBuf,

    #[arg(short = 'r', long)]
    pub relays: Vec<String>,

    /// prints events before sending
    #[arg(short = 'l', long, action(ArgAction::SetTrue))]
    pub print_event: bool,

    /// prints summery of events before sending
    #[arg(short = 'p', long, action(ArgAction::SetTrue))]
    pub print: bool,

    // skip publishing. Only collect posts. Used for debuging
    #[arg(short = 'n', long, action(ArgAction::SetTrue))]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
pub struct NewArgs {
    /// post title. Will be the title tag and the name of the file
    #[arg(short = 't', long)]
    pub title: String,
    
    /// path in which to place the new post
    #[arg(short='c', long, value_name = "DIR")]
    pub content_dir: PathBuf,

    /// optional date for post in RFC 3339 format. Default: now()
    #[arg(short = 'd', long)]
    pub date: Option<String>,

    /// overide file if it already exists
    #[arg(short, long, action(ArgAction::SetTrue))]
    pub force: bool,
}
