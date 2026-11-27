use crate::cli::NewArgs;
use std::{fs::OpenOptions, path::PathBuf};
use chrono::Utc;
use std::io::Write;
use indoc::indoc;

fn raw_new_content(title: &str, date: &str) -> String {
    let identifier = format!("{}_{}", title.replace(' ', "_"), date);

    std::format!(
        indoc! {"
            +++
            identifier = {}
            title = {}
            date = {}
            hashtags =
            draft = true
            +++
            # {}
        "},
        identifier,
        title,
        date,
        title
    )
}

fn get_new_file_path(dir: &PathBuf, title: &str) -> PathBuf {
    dir.join(title.replace(' ', "-") + ".md")
}

pub fn do_new_content(args: NewArgs) {
    let file_path = get_new_file_path(&args.content_dir, &args.title);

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

        let write_res = file.write_all(raw_new_content(&args.title, &post_date).as_bytes());

        match write_res {
            Err(error) => eprintln!("Error attemting to write to '{}': {}", file_path.to_string_lossy(), error),
            _ => (),
        }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs;
    use indoc::indoc;

    #[test]
    pub fn test_new_content() {
        let expected_text = indoc! {"
            +++
            identifier = My_Post_2018-02-03T14:11:33+02:00
            title = My Post
            date = 2018-02-03T14:11:33+02:00
            hashtags =
            draft = true
            +++
            # My Post
        "};

        let dir = TempDir::new().unwrap();

        let args = NewArgs {
            title: "My Post".to_string(),
            date: Some("2018-02-03T14:11:33+02:00".to_string()),
            content_dir: dir.path().to_path_buf(),
            force: false,
        };

        let new_file_path = get_new_file_path(&args.content_dir, &args.title);

        do_new_content(args);

        assert!(new_file_path.exists());

        let content = fs::read_to_string(new_file_path).unwrap();
        assert_eq!(content, expected_text);

    }
}