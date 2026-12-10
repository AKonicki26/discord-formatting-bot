use std::sync::LazyLock;
use regex::{Captures, Regex};

pub static ${Website.toUpperCase()}_LINK_REGEX: LazyLock<Regex> =
    LazyLock::new(|| {Regex::new(todo!())
        .expect("Invalid Regex for ${Website}")});

const ${Website.toUpperCase()}_REPLACEMENT: &'static str = "";

pub fn get_embed_link(captures: Captures) -> String {
    todo!()
}