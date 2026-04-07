use nostr_sdk::prelude::*;

pub fn get_tag_content<'a>(event: &'a Event, kind: TagKind) -> Option<&'a str> {
    event
        .tags
        .iter()
        .find(|t| t.kind() == kind)
        .and_then(|t| t.content())
}