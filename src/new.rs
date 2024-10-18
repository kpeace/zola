use crate::cli::NewArgs;
use std::fs::OpenOptions;
use chrono::Utc;
use std::io::Write;

macro_rules! RAW_NEW_CONTENT {
    () => {
"+++
title = {title}
date = {date}
hashtags = 
draft = true
+++
# {title}
"
    }
}

pub fn do_new_content(args: NewArgs) {
    let file_path = args.content_dir.join(args.title.replace(' ', "-") + ".md");

    if file_path.exists() && !args.force {
        eprintln!("File '{}' exists! use --force to overide", file_path.to_string_lossy());
        return;
    }

    let post_date = match args.date {
        Some(s) => s,
        None => Utc::now().to_rfc3339(),
    };

    let mut file = match OpenOptions::new()
        .write(true)  // Open for writing
        .truncate(true)  // Truncate if file already exists
        .create(true)  // Create new file if it doesn't exist
        .open(&file_path) {
            Ok(file) => file,
            Err(error) => {
                eprintln!("Can't open '{}' for writing: {}", file_path.to_string_lossy(), error);
                return;
            }
        };

        let write_res = file.write_all(
            format!(RAW_NEW_CONTENT!(), title = &args.title, date = post_date).as_bytes()
        );
        match write_res {
            Err(error) => eprintln!("Error attemting to write to '{}': {}", file_path.to_string_lossy(), error),
            _ => (),
        }
}