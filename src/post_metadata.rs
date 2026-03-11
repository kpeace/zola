use std::fmt;
use std::path::Path;
use std::fs::File;
use std::io::{BufReader, BufRead};
use crate::consts;
use crate::file_parse_error::*;
use crate::metadata_tag::MetadataTag;
use nostr_sdk::prelude::*;
use crate::utils::parser_utils::*;
use chrono::Utc;

pub struct PostMetadata {
    name: String,
    value: String,
    nostr_tag: bool,
}

impl fmt::Display for PostMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} = {}", self.name, self.value)
    }
}

impl PostMetadata {
    const INTERNAL_METADATA: &'static [&'static str] = &[
        "draft",
        ];

    pub fn new(name: &str, value: &str) -> Self {
        Self {
            name: name.to_string(),
            value: value.to_string(),
            nostr_tag: !Self::INTERNAL_METADATA.contains(&name),
        }
    }

    pub fn is_nostr_tag (&self,) -> bool {
        self.nostr_tag
    }

    pub fn from_str(line: &str) -> Result<Self, FileParseError>{
        let parts : Vec<&str> = line.split('=').map(|s| s.trim()).collect();
    // TODO remove optimisitc assumption that the tags are well formed

        if parts.len() < 2 {
            return Err(FileParseError::TagParsingError(format!("Tag ill foremd. Expecting 'name = value'. Got: '{}'", line)));
        }

        Ok(PostMetadata::new(parts[0], parts[1]))
    }

    pub fn as_tag(&self,) -> Result<Vec<Tag>, FileParseError> {
        match self.name.parse::<MetadataTag>() {
            Ok(tag) => {
                match tag {
                    MetadataTag::Identifier => parse_identifier(self.value.as_str()),
                    MetadataTag::Title => parse_title(self.value.as_str()),
                    MetadataTag::Date => parse_published_date(self.value.as_str()),
                    MetadataTag::Hashtags => parse_tags(self.value.as_str()),
                    MetadataTag::Draft => Err(FileParseError::TagParsingError(format!("tag '{}' is internal. Can't be converted to Nostr Tag", self.name))),
                }
            },
            Err(err) => {
                Err(FileParseError::TagParsingError(format!("Unkown tag '{}'. Error: {}", self.name, err)))
            }
        }
    }

    pub fn from_file(path: &Path) -> Result<Vec<PostMetadata>, FileParseError> {
        let file = match File::open(path) {
            Result::Ok(file) => file,
            Result::Err(error) => return Err(FileParseError::OpenError(error)),
        };

        let mut metadata_list: Vec<PostMetadata> = Vec::new();
        let mut in_metadata: bool = false;
        let reader = BufReader::new(file);

        for (line_num, line_res) in reader.lines().enumerate() {
            let line = match line_res {
                Result::Ok(line) => line,
                Result::Err(error) => return Err(FileParseError::LineReadError(line_num, error)),
            };

            if line.len() == 0 {
                continue;
            }

            if line.trim_start().starts_with(consts::POST_METADATA_SEP) {
                if in_metadata {
                    break
                }

                in_metadata = true;
                continue;
            }

            if in_metadata {
                match PostMetadata::from_str(&line) {
                    Err(err) => {
                        return Err(err);
                    },
                    Ok(post_metadata) => {
                        metadata_list.push(post_metadata);
                    }
                }
            }
        }

        Ok(metadata_list)
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_value(&self) -> &str {
        &self.value
    }
}

impl PartialEq<MetadataTag> for PostMetadata {
    fn eq(&self, other: &MetadataTag) -> bool {
        self.name
            .parse::<MetadataTag>()
            .map(|tag| &tag == other)
            .unwrap_or(false)
    }
}

impl PartialEq<PostMetadata> for MetadataTag {
    fn eq(&self, other: &PostMetadata) -> bool {
        other == self
    }
}

pub fn calculate_value(name: &MetadataTag, value: &Option<String>, path: &Path) -> Result<String, FileParseError> {
    if let Some(val) = value {
        return Ok(val.clone());
    }

    match name {
        MetadataTag::Date => Ok(Utc::now().to_rfc3339()),
        MetadataTag::Identifier => calculate_value_for_identifier(path),
        _ => Err(FileParseError::NotFound(name.to_string())),
    }
}

fn calculate_value_for_identifier(path: &Path) -> Result<String, FileParseError> {
    let metadata_list = PostMetadata::from_file(&path)?;

    let title = metadata_list
        .iter()
        .find(|m| **m == MetadataTag::Title)
        .map(|m| m.get_value());

    let date = metadata_list
        .iter()
        .find(|m| **m == MetadataTag::Date)
        .map(|m| m.get_value());

    match (title, date) {
        (Some(title), Some(date)) => Ok(format!("{}_{}", title.replace(" ", "_"), date)),
        _ => Err(FileParseError::NotFound(
            "Need both 'title' and 'date' tag".into(),
        )),
    }
}
