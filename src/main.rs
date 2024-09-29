use std::path::PathBuf;

use clap::Parser;
//use nostr_sdk::SecretKey;
use nostr_sdk::prelude::*;
use zola::file_parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the person to greet
    #[arg(short = 'k', long)]
    private_key: String,

    #[arg(short, long, value_name = "DIR")]
    path: PathBuf,
}

pub fn main() {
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
        panic!("Error! path '{}' does not exist!", args.path.display());
    }

    let page = match file_parser::parse_file(args.path.as_path()) {
        Ok(page) => page,
        Err(error) => panic!("Exiting program: {}", format!("{error}")),
    };

    // DEBUG
    let page_event = page.to_event(&sign_key).unwrap();
    println!("{}", page_event.as_pretty_json())
}
