use std::fs;
use crate::consts::*;
use crate::cli::InitArgs;
use crate::config::{ZolaConfig, SectionOrder, DefaultSectionConfig};
use std::path::Path;

pub fn do_init_zola(args: InitArgs) {
    let post_path = Path::new(CONTENT_DIR).join(POSTS_DIR);
    fs::create_dir_all(post_path).expect(&format!("Failed to create directory '{}'", CONTENT_DIR));

    let post_section_config = DefaultSectionConfig {
        name: String::from(DEFAULT_SECTION_NAME),
        order: SectionOrder::DateDescending,
    };

    let post_config_path = Path::new(CONTENT_DIR).join(POSTS_DIR).join(SECTION_CONFIG_NAME);
    let post_section_config_file = fs::File::create(&post_config_path)
        .expect(&format!("Failed to create post section config file '{}'", post_config_path.display()));

    serde_json::to_writer_pretty(post_section_config_file, &post_section_config)
        .expect(&format!("Failed to write to the configuration file '{}'", post_config_path.display()));

    let config = ZolaConfig {
        title: args.title,
        public_key: args.public_key,
    };

    let config_file = fs::File::create(CONFIG_FILE_NAME)
        .expect(&format!("Failed to create config file '{}'", CONFIG_FILE_NAME));

    serde_json::to_writer_pretty(config_file, &config)
        .expect(&format!("Failed to write to the configuration file '{}'", CONFIG_FILE_NAME));
}