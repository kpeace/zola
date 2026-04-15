use std::fs;
use crate::consts::*;
use crate::cli::InitArgs;
use crate::config::ZolaConfig;

pub fn do_init_zola(args: InitArgs) {
    fs::create_dir(CONTENT_DIR).expect(&format!("Failed to create directory '{}'", CONTENT_DIR));

    let config = ZolaConfig {
        title: args.title,
        public_key: args.public_key,
    };

    let config_file = fs::File::create(CONFIG_FILE_NAME)
        .expect(&format!("Failed to create config file '{}'", CONFIG_FILE_NAME));

    serde_json::to_writer_pretty(config_file, &config)
        .expect(&format!("Failed to write to the configuration file '{}'", CONFIG_FILE_NAME));
}