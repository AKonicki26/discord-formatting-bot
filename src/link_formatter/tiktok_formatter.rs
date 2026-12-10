use std::sync::LazyLock;
use regex::{Captures, Regex};

pub static TIKTOK_LINK_REGEX: LazyLock<Regex> =
    LazyLock::new(|| {Regex::new(r"^https://www\.tiktok\.com/([^?]+?)(?:\?.+)?$")
        .expect("Invalid Regex for TikTok")});

const TIKTOK_REPLACEMENT: &'static str = "tnktok.com";

pub fn get_embed_link(captures: Captures) -> String {
    std::format!("https://{TIKTOK_REPLACEMENT}/{}", &captures[1])
}