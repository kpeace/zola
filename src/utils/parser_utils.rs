
use crate::file_parse_error::*;
use nostr_sdk::prelude::*;
use chrono::DateTime;

// pub fn  parse_metadata(line : &String) -> Result<Vec<Tag>, FileParseError> {
//     let parts : Vec<&str> = line.split('=').map(|s| s.trim()).collect();
//     // TODO remove optimisitc assumption that the tags are well formed

//     if parts.len() < 2 {
//         return Err(FileParseError::TagParsingError(format!("Tag ill foremd. Expecting 'name = value'. Got: '{}'", line)));
//     }

//     match parts[0] {
//         consts::METADATA_IDENTIFIER_TAG => parse_identifier(parts[1]),
//         consts::METADATA_TITLE_TAG => parse_title(parts[1]),
//         consts::METADATA_DATE_TAG => parse_published_date(parts[1]),
//         consts::METADATA_HASHTAG_TAG => parse_tags(parts[1]),
//         // ignore unkown tags
//         &_ => Ok(Vec::new()),
//     }

// }

pub fn parse_identifier(id: &str) -> Result<Vec<Tag>, FileParseError> {
    Ok(vec![Tag::identifier(id)])
}

pub fn parse_title(title: &str) -> Result<Vec<Tag>, FileParseError> {
    Ok(vec![Tag::title(title)])
}

pub fn parse_published_date(date_str: &str) -> Result<Vec<Tag>, FileParseError> {
    match DateTime::parse_from_rfc3339(date_str) {
        Ok(parsed) => Ok(vec![
            Tag::from_standardized(TagStandard::PublishedAt(
            Timestamp::from_secs(parsed.timestamp() as u64)))
            ]),
        Err(error) => Err(FileParseError::DateParsingError(date_str.to_string(), error)),
    }
}

pub fn parse_tags(tags: &str) -> Result<Vec<Tag>, FileParseError> {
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
        use super::parse_published_date;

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