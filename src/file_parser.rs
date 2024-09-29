use nostr_sdk::prelude::*;
use std::fs::File;
use std::io::{BufReader, BufRead};

#[derive(Debug)]
pub enum FileParseError {
    OpenError(std::io::Error),
    // line num (usize), error (std::io::Error)
    LineReadError(usize, std::io::Error),
}

impl std::fmt::Display for FileParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match *self {
            FileParseError::OpenError(ref e) => write!(f, "Open File Error: {}", e),
            FileParseError::LineReadError(ref n, ref e) => write!(f, "At line {} read error: {}", n, e),
        }
    }
}

impl std::error::Error for FileParseError {}

pub fn parse_file(path : &std::path::Path) -> Result<EventBuilder, FileParseError> {

    let file = match File::open(path) {
        Result::Ok(file) => file,
        Result::Err(error) => return Err(FileParseError::OpenError(error)),
    };

    let reader = BufReader::new(file);

    let mut in_header : bool = false;
    let mut in_content : bool = false;
    let mut post_content: String = String::new();

    for (line_num, line_res) in reader.lines().enumerate() {
        let line = match line_res {
            Result::Ok(line) => line,
            Result::Err(error) => return Err(FileParseError::LineReadError(line_num, error)),
        };

        /*
        hugo headers, the insperation for this tool, is expected
        attributes are stored as 'name = value' lines which are nested
        between a '+++' header and footer
        */
        if line.starts_with("+++")
        {
            if in_header {
                in_header = false;
                in_content = true;
            }
            else {
                in_header = true;
            }

            continue;
        }

        if in_content {
            post_content.push_str(&line);
        }
    }

    Ok(EventBuilder::long_form_text_note(post_content, [Tag::title("My Title")]))
}