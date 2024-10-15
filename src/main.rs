use clap::Parser;
use zola::cli::{Cli, Commands};
use zola::deploy;

#[tokio::main]
async fn main() -> Result<(), ()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Deploy(args) => {
            deploy::do_deploy(args).await?;
        },
        Commands::New(_) => ()
        
    }

    Ok(())
}
