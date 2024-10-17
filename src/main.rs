use clap::Parser;
use zola::cli::{Cli, Commands};
use zola::deploy;
use zola::new;

#[tokio::main]
async fn main() -> Result<(), ()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Deploy(args) => {
            deploy::do_deploy(args).await?;
        },
        Commands::New(args) => new::do_new_content(args),
    }

    Ok(())
}
