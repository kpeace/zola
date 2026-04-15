use clap::Parser;
use zola::cli::{Cli, Commands, MetaDataArgs};
use zola::deploy;
use zola::init_zola;
use zola::new;
use zola::metadata_show;
use zola::metadata_add;
use zola::metadata_replace;

#[tokio::main]
async fn main() -> Result<(), ()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init(args) => {
            init_zola::do_init_zola(args);
        },
        Commands::Deploy(args) => {
            deploy::do_deploy(args).await?;
        },
        Commands::New(args) => {
            new::do_new_content(args)
        },
        Commands::Metadata(metadata) => {
            match metadata.command {
                MetaDataArgs::Show(args) => {
                    metadata_show::do_metadata_show(args)
                },
                MetaDataArgs::Add(args) => {
                    metadata_add::do_metadata_add(args);
                },
                MetaDataArgs::Replace(args) => {
                    metadata_replace::do_metadata_replace(args);
                },
            }
        },
    }

    Ok(())
}
