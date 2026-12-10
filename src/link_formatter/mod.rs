use tiktok_formatter::TIKTOK_LINK_REGEX;
use twitter_formatter::TWITTER_LINK_REGEX;

mod twitter_formatter;
mod tiktok_formatter;

pub fn handle_formatting(link: &str) -> Result<String, &'static str> {
        if let Some(caps) = TWITTER_LINK_REGEX.captures(link) {
            return Ok(twitter_formatter::get_embed_link(caps))
        }

        if let Some(caps) = TIKTOK_LINK_REGEX.captures(link) {
            return Ok(tiktok_formatter::get_embed_link(caps))
        }

        Err("Unknown or Unsupported link provided")
}