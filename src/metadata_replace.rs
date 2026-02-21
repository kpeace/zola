use tempfile::NamedTempFile;

use crate::cli::MetaDataReplaceArgs;
use crate::file_parse_error::FileParseError;
use std::fs::File;
use std::io::{BufReader, BufRead, Write};
use std::path::Path;
use crate::consts;
use crate::post_metadata::*;


pub fn do_metadata_replace(args: MetaDataReplaceArgs) {
    match scan_file(args) {
        Ok(_) => return,
        Err(err) => eprintln!("Error: {}", err),
    }
}

fn scan_file(args: MetaDataReplaceArgs) -> Result<(), FileParseError> {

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
                in_metadata = false
            } else {
                in_metadata = true;
            }

        }
        else if  in_metadata {
            let post_metadata = PostMetadata::from_str(&line)?;
            if post_metadata == args.name {
                let new_value = calculate_value(&args.name, &args.value, &args.path)?;
                let new_metadata = PostMetadata::new(args.name.to_string().as_str(), new_value.as_str());
                writeln!(tmp_file, "{}", new_metadata.to_string()) .map_err(|e| FileParseError::WriteError(e))?;

                done_replace = true;
                continue;
            }
        }

        writeln!(tmp_file, "{line}") .map_err(|e| FileParseError::WriteError(e))?;
    }

    if done_replace {
        tmp_file.persist(args.path)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;
    use std::fs;
    use indoc::indoc;
    use crate::metadata_tag::MetadataTag;


    #[test]
    pub fn test_replace_metadata_value() {
        let original_text = indoc! {"
            +++
            title = My Post
            date = 2018-02-03T14:11:33+02:00
            hashtags = test
            draft = true
            identifier = My_Post_2018-02-03T14:11:33+02:00
            +++
            # My Post
        "};

        let expected_text = indoc! {"
            +++
            title = My Post
            date = 2018-02-03T14:11:33+02:00
            hashtags = test
            draft = false
            identifier = My_Post_2018-02-03T14:11:33+02:00
            +++
            # My Post
        "};

        let mut tmp = NamedTempFile::new().unwrap();
        write!(tmp,"{original_text}").unwrap();

        let args = MetaDataReplaceArgs {
            name: MetadataTag::Draft,
            path: tmp.path().to_path_buf(),
            value: Some("false".to_string()),
            calc: false,
        };

        do_metadata_replace(args);

        let content = fs::read_to_string(tmp.path()).unwrap();

        assert_eq!(content, expected_text);

    }

    #[test]
    pub fn test_replace_metadata_calc() {
        let original_text = indoc! {"
            +++
            title = My Post
            date = 2018-02-03T14:11:33+02:00
            hashtags = test
            draft = true
            identifier = XXX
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

        let args = MetaDataReplaceArgs {
            name: MetadataTag::Identifier,
            path: tmp.path().to_path_buf(),
            value: None,
            calc: true,
        };

        do_metadata_replace(args);

        let content = fs::read_to_string(tmp.path()).unwrap();

        assert_eq!(content, expected_text);

    }
}