use clap::{Parser, Subcommand, Args, ArgAction, ArgGroup};
use std::path::PathBuf;
use crate::metadata_tag::MetadataTag;


#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Create an empty blog directory
    Init(InitArgs),
    /// Adds posts/documents to blog/site
    New(NewArgs),
    /// Deploy blog/site to Nostr relays
    Deploy(DeployArgs),
    /// Add / Modify posts metadata
    Metadata(MetaDataCommand),
}

#[derive(Args, Debug)]
pub struct InitArgs {
    #[arg(short = 't', long)]
    pub title: String,

    #[arg(short = 'k', long)]
    pub public_key: String,
}

#[derive(Args, Debug)]
pub struct DeployArgs {
    /// When sel will deploy all posts found in path.
    /// Otherwise will deploy only posts not found on relay
    #[arg(short = 'a', long, action(ArgAction::SetFalse))]
    pub all: bool,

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

#[derive(Args, Debug)]
pub struct MetaDataCommand {
    #[command(subcommand)]
    pub command: MetaDataArgs,
}

#[derive(Subcommand, Debug)]
pub enum MetaDataArgs {
    /// prints out the metadata of a post
    Show(MetaDataShowArgs),

    /// Adds metadata fields
    Add(MetaDataAddArgs),

    /// Replaces a metadata
    Replace(MetaDataReplaceArgs),
}

#[derive(Args, Debug)]
pub struct MetaDataShowArgs {
    #[arg(short, long, action(ArgAction::SetTrue))]
    pub all: bool,

    #[arg(short, long)]
    pub path: PathBuf,

    #[arg(short, long)]
    pub recursive: bool,
}

#[derive(Args, Debug)]
#[command(group(
    ArgGroup::new("input")
        .args(["value", "calc"])
        .required(true)
        .multiple(false)
))]
pub struct MetaDataAddArgs {
    #[arg(short, long, value_enum)]
    pub name: MetadataTag,

    #[arg(short, long)]
    pub value: Option<String>,

    #[arg(
        long,
        requires_if("identifier", "name"),
        requires_if("date", "name"),
        conflicts_with = "value"
    )]
    pub calc: bool,

    #[arg(short, long)]
    pub path: PathBuf,
}

#[derive(Args, Debug)]
#[command(group(
    ArgGroup::new("input")
        .args(["value", "calc"])
        .required(true)
        .multiple(false)
))]
pub struct MetaDataReplaceArgs {
    #[arg(short, long, value_enum)]
    pub name: MetadataTag,

    #[arg(short, long)]
    pub value: Option<String>,

    #[arg(
        long,
        requires_if("identifier", "name"),
        requires_if("date", "name"),
        conflicts_with = "value"
    )]
    pub calc: bool,

    #[arg(short, long)]
    pub path: PathBuf,
}
