use nostr_sdk::prelude::*;
use std::fs::File;
use std::io::{BufReader, BufRead};
use std::time::{SystemTimeError, UNIX_EPOCH};
use nostr_sdk::types::time::Timestamp;
use chrono::{DateTime, ParseError};

#[derive(Debug)]
pub enum FileParseError {
    OpenError(std::io::Error),
    // line num (usize), error (std::io::Error)
    LineReadError(usize, std::io::Error),
    MetadataError(std::io::Error),
    DateConversionError(SystemTimeError),
    DateParsingError(String, ParseError),
    TagParsingError(String),
}

impl std::fmt::Display for FileParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match *self {
            FileParseError::OpenError(ref e) => write!(f, "Open File Error: {}", e),
            FileParseError::LineReadError(ref n, ref e) => write!(f, "At line {} read error: {}", n, e),
            FileParseError::MetadataError(ref e) => write!(f, "Can't read metadata of file: {}", e),
            FileParseError::DateConversionError(ref e) => write!(f, "Error conveerting to timestamp: {}", e),
            FileParseError::DateParsingError(ref s, ref e) => write!(f, "Error: Failed to parse date string '{}': {}", s, e),
            FileParseError::TagParsingError(ref s) => write!(f, "{}", s),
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
                Ok(tags) => {
                    for tag in tags {
                        tags_list.push(tag);
                    }
                },
                Err(error) => return Err(error),
             };

        }
    }

    // make sure that we have the importand tags
    let mut must_have_tags : Vec<TagKind> = vec![TagKind::Title, TagKind::PublishedAt];
    for tag in tags_list.clone() {
        must_have_tags.retain(|x| *x != tag.kind());
    }

    if must_have_tags.len() > 0 {
        let str_vec: Vec<String> = must_have_tags.iter().map(|x| x.to_string()).collect();
        let error_str: String = format!("Missing tags: {:?}", str_vec);
        return Err(FileParseError::TagParsingError(error_str));
    }

    let timestamp = match std::fs::metadata(path) {
        Ok(metadata) => match metadata.modified() {
            Ok(system_time) => match system_time.duration_since(UNIX_EPOCH){
                Ok(timestamp) => {
                    timestamp.as_secs()
                },
                Err(error) => {
                    return Err(FileParseError::DateConversionError(error))
                }
            },
            Err(error) => {
                return Err(FileParseError::MetadataError(error))
            }
        },
        Err(error) => {
            return Err(FileParseError::MetadataError(error));
        }
    };

    Ok(EventBuilder::long_form_text_note(post_content, tags_list).custom_created_at(Timestamp::from_secs(timestamp)))
}

fn parse_tag(tag_line : &String) -> Result<Vec<Tag>, FileParseError> {
    let parts : Vec<&str> = tag_line.split('=').map(|s| s.trim()).collect();
    // TODO remove optimisitc assumption that the tags are well formed

    if parts.len() < 2 {
        return Err(FileParseError::TagParsingError(format!("Tag ill foremd. Expecting 'name = value'. Got: '{}'", tag_line)));
    }
     
    match parts[0] {
        "title" => parse_title(parts[1]),
        "date" => parse_published_date(parts[1]),
        "hashtags" => parse_tags(parts[1]),
        // ignore unkown tags
        &_ => Ok(Vec::new()),
    }
    
}

fn parse_title(title: &str) -> Result<Vec<Tag>, FileParseError> {
    Ok(vec![Tag::title(title),Tag::identifier(title)])
}

fn parse_published_date(date_str: &str) -> Result<Vec<Tag>, FileParseError> {
    match DateTime::parse_from_rfc3339(date_str) {
        Ok(parsed) => Ok(vec![
            Tag::from_standardized(TagStandard::PublishedAt(
            Timestamp::from_secs(parsed.timestamp() as u64)))
            ]),
        Err(error) => Err(FileParseError::DateParsingError(date_str.to_string(), error)),
    }
}

fn parse_tags(tags: &str) -> Result<Vec<Tag>, FileParseError> {
    if tags.is_empty() {
        return Ok(Vec::new())
    }

    Ok(tags.split(",").map(
        |s| Tag::from_standardized(TagStandard::Hashtag(String::from(s.trim())))).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use nostr_sdk::Tag;
    use chrono::DateTime;

    use super::parse_tags;

    #[test]
    pub fn test_date_conversion() {
        use crate::file_parser::parse_published_date;

        // what we are testing here is the conversion between std structs and nostr sdk structs
        let date_str = "2024-09-03T19:34:11+03:00";
        let date_tag: &Tag = &(parse_published_date(date_str).unwrap()[0]);
        let nostr_ts = date_tag.content().unwrap();
        let sdk_ts  = DateTime::parse_from_rfc3339(date_str).unwrap();
        assert_eq!(format!("{}", sdk_ts.timestamp()) , nostr_ts);
    }

    #[test]
    pub fn test_parse_tags() {
        use nostr_sdk::{Tag, TagStandard};

        let expected: Vec<Tag> = vec![
            Tag::from_standardized(TagStandard::Hashtag(String::from("tag_a"))),
            Tag::from_standardized(TagStandard::Hashtag(String::from("tag_b"))),
            Tag::from_standardized(TagStandard::Hashtag(String::from("tag_c"))),
            ];
        
        let tags1 = parse_tags("tag_a,tag_b,tag_c");
        assert_eq!(tags1.unwrap(), expected);

        let tags2 = parse_tags("tag_a, tag_b, tag_c");
        assert_eq!(tags2.unwrap(), expected);

        let tags3 = parse_tags("tag_a,tag_b, tag_c");
        assert_eq!(tags3.unwrap(), expected);

        let tags4 = parse_tags("tag_a");
        assert_eq!(tags4.unwrap(), vec![Tag::from_standardized(TagStandard::Hashtag(String::from("tag_a")))]);

        let tags5 = parse_tags("");
        assert_eq!(tags5.unwrap(), vec![]);
    }
}