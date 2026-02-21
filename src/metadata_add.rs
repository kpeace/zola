use crate::cli::MetaDataAddArgs;
use tempfile::NamedTempFile;
use crate::file_parse_error::FileParseError;
use crate::metadata_tag::MetadataTag;
use std::fs::File;
use std::io::{BufReader, BufRead, Write};
use std::path::Path;
use crate::consts;
use crate::post_metadata::*;


pub fn do_metadata_add(args: MetaDataAddArgs) {
    match scan_file(args) {
        Ok(_) => return,
        Err(err) => eprintln!("Error: {}", err),
    }
}

fn scan_file(args: MetaDataAddArgs) -> Result<(), FileParseError> {
    // calculate value
    let value = calculate_value(&args.name, &args.value, &args.path)?;

    // open temporary file
    let dir = args.path.parent().unwrap_or(Path::new("."));
    let mut tmp_file = match NamedTempFile::new_in(dir) {
        Ok(file) => file,
        Err(err) => return Err(FileParseError::OpenError(err)),
    };

    // open original file
    let file = match File::open(args.path.as_path()) {
        Result::Ok(file) => file,
        Result::Err(error) => return Err(FileParseError::OpenError(error)),
    };

    let mut done_replace = false;
    let mut in_metadata: bool = false;
    let reader = BufReader::new(file);

    // write each line to temporary file replacing the line we want to change
    for (line_num, line_res) in reader.lines().enumerate() {
        let line = match line_res {
            Result::Ok(line) => line,
            Result::Err(error) => return Err(FileParseError::LineReadError(line_num, error)),
        };

        // handle special case - if the line is the order of the header section
        if line.trim_start().starts_with(consts::POST_METADATA_SEP) {
            if in_metadata {
                // we got to the end of the metadata section
                let new_metadata = PostMetadata::new(args.name.to_string().as_str(), value.as_str());
                writeln!(tmp_file, "{}", new_metadata.to_string()) .map_err(|e| FileParseError::WriteError(e))?;
                done_replace = true;
                in_metadata = false
            } else {
                in_metadata = true;
            }

        }

        if in_metadata {
            if metadata_exists(&line, &args.name) {
                return Err(FileParseError::AlreadyExists(format!("metadata {} exists. Can't add another one", args.name)));
            }

        }

        writeln!(tmp_file, "{line}") .map_err(|e| FileParseError::WriteError(e))?;
    }

    if done_replace {
        tmp_file.persist(args.path)?;
    }

    Ok(())
}

fn metadata_exists(line: &str, name: &MetadataTag) -> bool {
    match PostMetadata::from_str(&line) {
        Err(_) => (),
        Ok(post_metadata) => {
            if post_metadata == *name {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;
    use std::fs;
    use indoc::indoc;

    #[test]
    pub fn test_add_metadata_calc() {
        let original_text = indoc! {"
            +++
            title = My Post
            date = 2018-02-03T14:11:33+02:00
            hashtags = test
            draft = true
            +++
            # My Post
        "};

        let expected_text = indoc! {"
            +++
            title = My Post
            date = 2018-02-03T14:11:33+02:00
            hashtags = test
            draft = true
            identifier = My_Post_2018-02-03T14:11:33+02:00
            +++
            # My Post
        "};

        let mut tmp = NamedTempFile::new().unwrap();
        write!(tmp,"{original_text}").unwrap();

        let args = MetaDataAddArgs {
            name: MetadataTag::Identifier,
            calc: true,
            path: tmp.path().to_path_buf(),
            value: None,
        };

        do_metadata_add(args);

        let content = fs::read_to_string(tmp.path()).unwrap();

        assert_eq!(content, expected_text);

    }

    #[test]
    pub fn test_add_metadata_value() {
        let original_text = indoc! {"
            +++
            title = My Post
            date = 2018-02-03T14:11:33+02:00
            hashtags = test
            identifier = My_Post_2018-02-03T14:11:33+02:00
            +++
            # My Post
        "};

        let expected_text = indoc! {"
            +++
            title = My Post
            date = 2018-02-03T14:11:33+02:00
            hashtags = test
            identifier = My_Post_2018-02-03T14:11:33+02:00
            draft = true
            +++
            # My Post
        "};

        let mut tmp = NamedTempFile::new().unwrap();
        write!(tmp,"{original_text}").unwrap();

        let args = MetaDataAddArgs {
            name: MetadataTag::Draft,
            calc: false,
            path: tmp.path().to_path_buf(),
            value: Some("true".to_string()),
        };

        do_metadata_add(args);

        let content = fs::read_to_string(tmp.path()).unwrap();

        assert_eq!(content, expected_text);

    }
}
