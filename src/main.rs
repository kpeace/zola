use std::path::PathBuf;
use clap::Parser;
use nostr_sdk::prelude::*;
use zola::event_publisher;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the person to greet
    #[arg(short = 'k', long)]
    private_key: String,

    #[arg(short, long, value_name = "DIR")]
    path: PathBuf,
}

#[tokio::main]
async fn main() -> Result<(), ()> {
    let args = Args::parse();

    // loading signing key

    // TODO add removal of "nsec" prefix
    let sign_key_result = Keys::parse( &args.private_key);

    let sign_key = match sign_key_result {
        Result::Err(_error) => {
            panic!("Error in parsing private key: {}" , &args.private_key)
        },
        Result::Ok(key) => key
    };
    
    println!("using private key which matches the public key {}", sign_key.public_key.to_hex());

    // load a file
    if ! args.path.exists() {
        eprint!("Error! path '{}' does not exist!", args.path.display());
        return Err(());
    } else if !args.path.is_dir() {
        eprint!("Error! path '{}' is not a directory!", args.path.display());
        return Err(());
    }

    let mut relays : Vec<String> = Vec::new();
    relays.push("ws://192.168.68.104:7007".to_string());

    event_publisher::publish_events(args.path.as_path(), relays.as_slice(), sign_key).await;

    Ok(())
}
