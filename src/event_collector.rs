// Collect all events needed to create the blog/website
// assuming a hugo layout

use nostr_sdk::prelude::*;
use crate::file_parser;
use glob::glob;

pub struct EventsList {
    events : Vec<Event>,
    keys : Keys,
}

impl EventsList {
    pub fn new(keys: Keys) -> Self {
        Self {
            events : Vec::new(),
            keys : keys,
        }
    }

    pub fn add_from_path(&mut self, path : &std::path::Path) {
        let glob_pattern = path.join("**/*.md");
        for entry in glob(&glob_pattern.to_string_lossy()).expect("Failed gto read glob pattern") {
            
            match entry {
                Ok(file) => {
                    // in hugo '_index.md' are special files which don't contain content. Skip them until we decide what to do with them
                    if file.file_name().unwrap() != "_index.md" {
                        self.add_from_file(file.as_path())
                    }
                },
                Err(error) => eprintln!("{}", error),
            }

        }
    }

    fn add_from_file(&mut self, path : &std::path::Path) {
        match file_parser::parse_file(path) {
            Ok(event_builder) => match event_builder.to_event(&self.keys) {
                Ok(event) => self.events.push(event),
                Err(error) => eprintln!("Error in creating event for file '{}' : {}", path.to_string_lossy(), format!("{}", error)),
            }
            Err(error) => eprintln!("Error in parsing '{}': {}", path.to_string_lossy(), format!("{}", error)),
        };
    }

    pub fn get(&self) -> &[Event] {
        self.events.as_slice()
    }
}