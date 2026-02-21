use std::time::SystemTimeError;
use chrono::ParseError;

// TODO this became much more then a file parsing error struct. It contains all the errors that an action can encounter
// we need to find a better name
#[derive(Debug)]
pub enum FileParseError {
    OpenError(std::io::Error),
    // line num (usize), error (std::io::Error)
    LineReadError(usize, std::io::Error),
    MetadataError(std::io::Error),
    DateConversionError(SystemTimeError),
    DateParsingError(String, ParseError),
    TagParsingError(String),
    WriteError(std::io::Error),
    NotFound(String),
    AlreadyExists(String)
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
            FileParseError::WriteError(ref e) => write!(f, "{}", e),
            FileParseError::NotFound(ref s) => write!(f, "Not found: {}", s),
            FileParseError::AlreadyExists(ref s) => write!(f, "Already Exists: {}", s),
        }
    }
}

impl std::error::Error for FileParseError {}

impl From<std::io::Error> for FileParseError {
    fn from(e: std::io::Error) -> Self {
        FileParseError::WriteError(e)
    }
}

impl From<tempfile::PersistError> for FileParseError {
    fn from(e: tempfile::PersistError) -> Self {
        FileParseError::WriteError(e.error)
    }
}
