use serde::Serialize;

/// This configures the blog. It would also be used in zola-web to load the blog
/// This should be in a common place (another repo?) or maybe even merge the two repos

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ZolaConfig {
    pub title: String,
    pub public_key: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum SectionOrder {
    AlphabetAscending,
    AlphabetDescending,
    DateAscending,
    DateDescending,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DefaultSectionConfig {
    pub name: String,
    pub order: SectionOrder,
}
