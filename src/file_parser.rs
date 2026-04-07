use crate::consts;
use nostr_sdk::prelude::*;
use std::fs::File;
use std::io::{BufReader, BufRead};
use std::time::UNIX_EPOCH;
use nostr_sdk::types::time::Timestamp;
use crate::file_parse_error::FileParseError;
use crate::post_metadata::PostMetadata;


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
        if line.starts_with(consts::POST_METADATA_SEP)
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
            let post_metadata = PostMetadata::from_str(&line)?;
            if post_metadata.is_nostr_tag() {
                let tag_vec = post_metadata.as_tag()?;
                tags_list.extend(tag_vec);
            }
        }
    }

    // make sure that we have the importand tags
    let mut must_have_tags : Vec<TagKind> = vec![TagKind::Title, TagKind::PublishedAt, TagKind::SingleLetter(SingleLetterTag::lowercase(Alphabet::D))];
    for tag in tags_list.clone() {
        must_have_tags.retain(|x| *x != tag.kind());
    }

    if must_have_tags.len() > 0 {
        let str_vec: Vec<String> = must_have_tags.iter().map(|x| x.to_string()).collect();
        let error_str: String = format!("Missing tags: {:?}", str_vec);
        return Err(FileParseError::NotFound(error_str));
    }

    let timestamp = std::fs::metadata(path)
        .map_err(FileParseError::MetadataError)?
        .modified()
        .map_err(FileParseError::MetadataError)?
        .duration_since(UNIX_EPOCH)
        .map_err(FileParseError::DateConversionError)?
        .as_secs();

    Ok(
        EventBuilder::long_form_text_note(post_content)
            .tags(tags_list)
            .custom_created_at(Timestamp::from_secs(timestamp))
    )
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use crate::file_parser::parse_file;
    use tempfile::NamedTempFile;
    use std::io::Write;
    use nostr_sdk::prelude::*;
    use crate::post_metadata::PostMetadata;
    use crate::utils::file_parse_error::FileParseError;

    #[test]
    pub fn test_add_metadata_value() -> Result<(), FileParseError>{
        let identifier = "My_Post_2018-02-03T14:11:33+02:00";
        let title = "My Post";
        let date = "2018-02-03T14:11:33+02:00";
        let body = "This is a test post";
        let zola_hashtag = "zola";

        let post = format!(
            indoc! {"
                +++
                identifier = {}
                title = {}
                date = {}
                hashtags = {}
                draft = true
                +++
                # {}

                {}
            "},
            identifier,
            title,
            date,
            zola_hashtag,
            title,
            body,
        );
        let mut tmp = NamedTempFile::new().unwrap();
        write!(tmp,"{post}").unwrap();

        let event_builder = parse_file(tmp.path()).expect("Parsing failed!");

        // generate th event with throw away keys
        let event = event_builder.sign_with_keys(&nostr_sdk::Keys::new(SecretKey::generate())).expect("Error building event");

        assert_eq!(event.kind, nostr_sdk::Kind::LongFormTextNote);

        // vrify hat we hav all the tags we need
        let mut must_have_tags : Vec<Tag> = vec![
            Tag::title(title),
            Tag::identifier(identifier),
            PostMetadata::new("date", date).as_tag()?.into_iter().next().ok_or(FileParseError::NotFound("No tag found".into()))?,
            ];
        must_have_tags.extend(PostMetadata::new("hashtags", zola_hashtag).as_tag()?);

        for tag in event.tags.clone() {
            must_have_tags.retain(|x| x.kind() != tag.kind());
        }
        assert!(must_have_tags.is_empty(), "Missing tags from event: {:?}", must_have_tags);

        Ok(())
    }
}
