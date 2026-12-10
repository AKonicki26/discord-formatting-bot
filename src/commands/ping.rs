use serenity::all::{CreateCommand, CreateInteractionResponse, CreateInteractionResponseMessage, InstallationContext, CommandInteraction, InteractionContext};
use serenity::client::Context;
use serenity::Error;
use crate::commands::{SlashCommand};

const COMMAND_NAME: &'static str = "ping";

pub const PING_COMMAND: SlashCommand = SlashCommand {
    name: COMMAND_NAME,
    register,
    callback: |ctx, interaction| Box::pin(callback(ctx, interaction))
};

pub fn register() -> CreateCommand {
    CreateCommand::new(COMMAND_NAME)
        .description("Replies with Pong in any location!")
        .integration_types(vec![InstallationContext::User])
        .contexts(vec![
            InteractionContext::BotDm,
            InteractionContext::Guild,
            InteractionContext::PrivateChannel
        ])
}



pub async fn callback(ctx: Context, interaction: CommandInteraction) -> Result<(), Error> {
    let message = CreateInteractionResponseMessage::new().content("Pong");
    let response = CreateInteractionResponse::Message(message);

    interaction.create_response(&ctx.http, response).await
}




