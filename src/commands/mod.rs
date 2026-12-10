mod ping;
pub mod pong;
mod format_link;

use std::pin::Pin;
use serenity::all::{CreateCommand};
use serenity::client::Context;
use serenity::model::application::CommandInteraction;


type CommandFuture = Pin<Box<dyn Future<Output = Result<(), serenity::Error>> + Send>>;

pub struct SlashCommand
{
    name: &'static str,
    register: fn() -> CreateCommand,
    callback: fn(Context, CommandInteraction) -> CommandFuture
}

impl SlashCommand
{
    pub async fn execute(&self, ctx: Context, interaction: CommandInteraction) -> Result<(), serenity::Error> {
        (self.callback)(ctx, interaction).await
    }

    pub fn get_registration(&self) -> CreateCommand {
        (self.register)()
    }

    pub fn get_name(&self) -> &str {
        self.name
    }
}

pub mod commands {
    use crate::commands::{SlashCommand};
    use crate::commands::format_link::FORMAT_LINK_COMMAND;
    use crate::commands::ping::PING_COMMAND;
    use crate::commands::pong::PONG_COMMAND;

    pub const SLASH_COMMANDS: &[SlashCommand] = &[PING_COMMAND, PONG_COMMAND, FORMAT_LINK_COMMAND];
}


