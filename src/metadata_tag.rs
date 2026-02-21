use clap::ValueEnum;
use strum_macros::{Display, EnumString};

#[derive(Debug, Clone, ValueEnum, Display, EnumString, PartialEq)]
#[strum(serialize_all = "kebab-case")]
pub enum MetadataTag {
    Identifier,
    Title,
    Date,
    Hashtag,
    Draft,
}

