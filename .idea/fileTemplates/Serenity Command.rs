use serenity::all::{CreateCommand, CreateInteractionResponse, CreateInteractionResponseMessage, InstallationContext, CommandInteraction, InteractionContext};
use serenity::client::Context;
use serenity::Error;
use crate::commands::{SlashCommand};

const COMMAND_NAME: &'static str = "${COMMAND_NAME}";
const COMMAND_DESCRIPTION: &'static str = "";

pub const ${COMMAND_NAME.replaceAll("-", "_").toUpperCase()}_COMMAND: SlashCommand = SlashCommand {
    name: COMMAND_NAME,
    register,
    callback: |ctx, interaction| Box::pin(callback(ctx, interaction))
};

pub fn register() -> CreateCommand {
    CreateCommand::new(COMMAND_NAME)
        .description(COMMAND_DESCRIPTION)
        .integration_types(vec![InstallationContext::User])
        .contexts(vec![
            InteractionContext::BotDm,
            InteractionContext::Guild,
            InteractionContext::PrivateChannel
        ])
}



pub async fn callback(ctx: Context, interaction: CommandInteraction) -> Result<(), Error> {
    todo!()
}




