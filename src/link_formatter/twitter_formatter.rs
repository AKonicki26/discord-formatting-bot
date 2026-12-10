use std::sync::LazyLock;
use regex::{Captures, Regex};

pub static TWITTER_LINK_REGEX: LazyLock<Regex> =
    LazyLock::new(|| {Regex::new(r"https://x.com/([A-Za-z0-9_]+)/status/([0-9]+)\?.+")
        .expect("Invalid Regex for Twitter")});

const TWITTER_REPLACEMENT: &'static str = "vxtwitter.com";

pub fn get_embed_link(captures: Captures) -> String {
    std::format!("https://{TWITTER_REPLACEMENT}/{}/status/{}", &captures[1], &captures[2])
}