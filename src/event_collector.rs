// Collect all events needed to create the blog/website
// assuming a hugo layout

use std::{collections::HashMap, path::PathBuf, str::FromStr};
use nostr_sdk::prelude::*;
use crate::file_parser;
use glob::glob;
use regex::Regex;

const MD_LINK_REGEX : &str = r#"\[([^\[]*?)\]\((.*?)\)"#;

fn capture_md_link(content: &str) -> Option<Vec<(String, String)>> {
    let re = Regex::new(MD_LINK_REGEX).unwrap();

    let mut extract : Vec<(String, String)> = Vec::new();
    for (_, [title, url]) in re.captures_iter(content).map(|m| m.extract()) {
        extract.push((title.to_string(), url.to_string()));
    }

    if extract.len() > 0 {
        Some(extract)
    } else {
        None
    }
}

fn file_path_to_nostr_uri(content: &str, title: &str, file_path: &str, nostr_uri: &str) -> String {
    let uri_swap_re = Regex::new(format!(r#"(\[{}\]\()({}\))"#, title, file_path).as_str()).unwrap();
    uri_swap_re.replace(&content, format!("${{1}}{})", nostr_uri)).to_string()
}

type EventsContainer = HashMap<std::path::PathBuf, nostr::Event>;
pub struct EventsList {
    events : EventsContainer,
    keys : Keys,
    relays : Vec<String>,
}

impl EventsList {
    pub fn new(keys: Keys, relays: &[String]) -> Self {
        Self {
            events : HashMap::new(),
            keys : keys,
            relays : relays.to_vec(),
        }
    }

    pub fn add_from_path(&mut self, path : &std::path::Path) {
        let glob_pattern = path.join("**/*.md");
        for entry in glob(&glob_pattern.to_string_lossy()).expect("Failed gto read glob pattern") {
            
            match entry {
                Ok(file) => {
                    // in hugo '_index.md' are special files which don't contain content. Skip them until we decide what to do with them
                    if file.file_name().unwrap() != "_index.md" {
                        self.add_from_file(file.as_path())
                    }
                },
                Err(error) => eprintln!("{}", error),
            }

        }

        self.add_nostr_links();
    }

    fn add_from_file(&mut self, path : &std::path::Path) {
        match file_parser::parse_file(path) {
            Ok(event_builder) => match event_builder.to_event(&self.keys) {
                Ok(event) => match path.canonicalize() {
                    Ok(canonical_path) => _ = self.events.insert(canonical_path, event),
                    Err(error) => eprintln!("Cannot canonicalize path: {}. {}", path.to_string_lossy(), error),
                },
                Err(error) => eprintln!("Error in creating event for file '{}' : {}", path.to_string_lossy(), format!("{}", error)),
            }
            Err(error) => eprintln!("Error in parsing '{}': {}", path.to_string_lossy(), format!("{}", error)),
        };
    }

    pub fn get_events(&self) -> impl IntoIterator<Item = &nostr::Event>{
        self.events.values().into_iter()
    }

    // a very simplistic way to determin if a path is a post. Needs to:
    // a. end with ".md"
    // b. exist in our events list
    fn is_link_to_post(&self, url: &str) -> bool {
        url.ends_with(".md")
    }

    fn get_links_to_posts(&self, links: Vec<(String, String)>) -> Option<Vec<(String, String)>> {
        let array: Vec<(String, String)> = links.iter().filter(|&(_title, url)| self.is_link_to_post(url)).cloned().collect();
        if array.len() > 0 {
            Some(array)
        } else {
            None
        }
    }

    fn replace_path_with_uri(&self, posts_links: Vec<(String, String)>, content: &str, origin_path: &std::path::Path) -> String{
        // create a copy of the string. If there is nothing to replace this is a wasted copy
        let mut replaced_content = content.to_string();

        // loop over all links to other posts in post
        for (title, path_str) in posts_links {
            // attempt to make the link into a path
            let path = match PathBuf::from_str(&path_str) {
                // convert the path into an an aboslute path
                Ok(path) => match path.is_absolute() {
                    true => path,
                    false => match origin_path.join(path).canonicalize() {
                        Ok(can_path) => can_path,
                        Err(error) => {
                            eprintln!("Error: Could not canonicalize link! ({})[{}]. {}", title, path_str, error);
                            continue;
                        }
                    }
                },
                Err(error) => {
                    eprint!("Error: Could not convert '{}' into a path!. {}", path_str, error);
                    continue;
                }
            };

            let mut coordinate : Coordinate = Coordinate::new(Kind::LongFormTextNote, self.keys.public_key);
            // TODO crate the tag only once tosave cpu

            let event = match self.events.get(&path) {
                Some(event) => event,
                None => {
                    eprintln!("Error: Could not find event for path: '{}'. Will not be replacing link: [{}]({})", path.to_string_lossy(), title, path_str);
                    continue;
                }
            };

            coordinate.identifier = event.get_tag_content(TagKind::SingleLetter(SingleLetterTag::lowercase(Alphabet::D))).unwrap().to_string();
            coordinate.relays = self.relays.clone();
            let nostr_uri = coordinate.to_nostr_uri().unwrap();

            replaced_content = file_path_to_nostr_uri(&replaced_content, &title, &path_str, &nostr_uri);
        }

        replaced_content
    }

    // replace links to other posts with NIP-19 nostr replaceable event coordinate (https://github.com/nostr-protocol/nips/blob/master/19.md)
    // and NIP-21 URI Schema (https://github.com/nostr-protocol/nips/blob/master/21.md)
    fn transform_posts_links(&self, path: &std::path::Path, event: &nostr::Event) -> Option<nostr::Event> {
        // find all links in post
        match capture_md_link(&event.content) {
            // collect only links to other posts
            Some(result_vec) => match self.get_links_to_posts(result_vec) {
                    Some(posts_links) => {
                        // get original posts directory (in case link is relitavie to original post)
                        let origin_post_dir = match path.parent() {
                            Some(path) => path,
                            None => {
                                eprintln!("Error: Could not get parant path of '{}'.", path.to_string_lossy());
                                return None;
                            }
                        };
                        let post_content = self.replace_path_with_uri(posts_links, &event.content, origin_post_dir);
                        return Some(
                            EventBuilder::long_form_text_note(post_content, event.tags.clone())
                            .custom_created_at(event.created_at)
                            .to_event(&self.keys).unwrap()
                        )
                    },
                    None => return None,
                }
            None => return None,
        }
    }

    fn add_nostr_links(&mut self) {
        let mut modifed_events : EventsContainer = HashMap::new();

        for (path, event) in self.events.iter() {
            match self.transform_posts_links(&path.as_path(), &event) {
                Some(updated_event) => {modifed_events.insert(path.clone(), updated_event);},
                None => (),
            }
        }

        for (path, event) in modifed_events.iter() {
            self.events.insert(path.clone(), event.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::event_collector::*;

    #[test]
    pub fn test_md_link_extraction_simple() {
        let simple_linke_md = "a page with a [simple](link.md). Catch this!";
        let result = capture_md_link(simple_linke_md).unwrap();
        assert_eq!(result, vec![("simple".to_string(), "link.md".to_string())]);
    }

    #[test]
    pub fn test_md_link_extraction_in_quote() {
        let simple_linke_md = "a page with a ^[[simple](../link.md)]. Catch this!";
        let result = capture_md_link(simple_linke_md).unwrap();
        assert_eq!(result, vec![("simple".to_string(), "../link.md".to_string())]);
    }

    #[test]
    pub fn test_md_link_extraction_wrapped_with_squere() {
        let simple_linke_md = "a page with a [[simple](link.md)]. Catch this!";
        let result = capture_md_link(simple_linke_md).unwrap();
        assert_eq!(result, vec![("simple".to_string(), "link.md".to_string())]);
    }

    #[test]
    pub fn test_md_link_extraction_wrapped_with_circle() {
        let simple_linke_md = "a page with a ([simple](link.md)). Catch this!";
        let result = capture_md_link(simple_linke_md).unwrap();
        assert_eq!(result, vec![("simple".to_string(), "link.md".to_string())]);
    }

    #[test]
    pub fn test_md_link_extraction_long_text() {
        let simple_linke_md = "a page with a [simple long label](http://link.com). Catch this!";
        let result = capture_md_link(simple_linke_md).unwrap();
        assert_eq!(result, vec![("simple long label".to_string(), "http://link.com".to_string())]);
    }

    #[test]
    pub fn test_replacewith_uri_simple() {
        let title = "simple";
        let path = "link.md";
        let uri = "nostr:naddr1qqja08khn8tea4u4670jp4u";
        let patern  = "a page with a [<title>](<path>). Catch this!";

        let result = file_path_to_nostr_uri(&patern.replace("<title>", title).replace("<path>", path),
            &title, &path, &uri);

        assert_eq!(result, patern.replace("<title>", title).replace("<path>", uri));
    }
    #[test]
    pub fn test_replacewith_uri_encapsulated() {
        let title = "simple";
        let path = "link.md";
        let uri = "nostr:naddr1qqja08khn8tea4u4670jp4u";
        let patern  = "a page with a [[<title>](<path>)]. Catch this!";

        let result = file_path_to_nostr_uri(&patern.replace("<title>", title).replace("<path>", path),
            &title, &path, &uri);

        assert_eq!(result, patern.replace("<title>", title).replace("<path>", uri));
    }
}