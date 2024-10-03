use nostr_sdk::prelude::*;
use std::fs::File;
use std::io::{BufReader, BufRead};
use nostr_sdk::types::time::Timestamp;
use chrono::DateTime;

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
    let mut tags_list : Vec<Tag> = Vec::new();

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
            if ! post_content.is_empty() {
                post_content.push_str("\n");
            }

            post_content.push_str(&line);
        } else if in_header {
            // here call parse_tag and add to vector
            match parse_tag(&line) {
                Some(tag) => tags_list.push(tag),
                None => continue,
             };

        }
    }

    Ok(EventBuilder::long_form_text_note(post_content, tags_list))
}

fn parse_tag(tag_line : &String) -> Option<Tag> {
    let parts : Vec<&str> = tag_line.split('=').collect();
    // TODO remove optimisitc assumption that the tags are well formed

    if parts.len() < 2 {
        return None
    }
     
    match parts[0].trim() {
        "title" => Some(Tag::title(parts[1].trim())),
        "date" => match parse_published_date(parts[1].trim()) {
            Some(timestamp) => Some(Tag::from_standardized(TagStandard::PublishedAt(timestamp))),
            None => None,
        },
        &_ => None,
    }
    
}

fn parse_published_date(date_str: &str) -> Option<Timestamp> {
    match DateTime::parse_from_rfc3339(date_str) {
        Ok(parsed) => Some(Timestamp::from_secs(parsed.timestamp() as u64)),
        Err(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use nostr_sdk::Timestamp;
    use chrono::DateTime;
    use crate::file_parser::parse_published_date;

    #[test]
    pub fn test_date_conversion() {
        // what we are testing here is the conversion between std structs and nostr sdk structs
        let date_str = "2024-09-03T19:34:11+03:00";
        let nostr_ts: Timestamp = parse_published_date(date_str).expect("Error in parsing date_str, not rfc3339 format");
        let sdk_ts  = DateTime::parse_from_rfc3339(date_str).unwrap();
        assert_eq!(sdk_ts.timestamp() as u64, nostr_ts.as_u64());
    }
}