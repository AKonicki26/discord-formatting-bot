use std::sync::LazyLock;
use regex::{Captures, Regex};

pub static INSTAGRAM_LINK_REGEX: LazyLock<Regex> =
    LazyLock::new(|| {
        Regex::new(todo!())
            .expect("Invalid Regex for instagram")
    });

const INSTAGRAM_REPLACEMENT: &'static str = "";

pub fn get_embed_link(captures: Captures) -> String {
    todo!()
}