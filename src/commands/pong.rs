use serenity::all::{CommandInteraction, Context, CreateCommand, CreateInteractionResponse, CreateInteractionResponseMessage, InstallationContext, InteractionContext};
use serenity::Error;
use crate::commands::SlashCommand;

const COMMAND_NAME: &'static str = "pong";

pub const PONG_COMMAND: SlashCommand = SlashCommand {
    name: COMMAND_NAME,
    register,
    callback: |ctx, i| Box::pin(callback(ctx, i))

};

fn register() -> CreateCommand {
    CreateCommand::new(COMMAND_NAME)
        .description("Replies ping in any location")
        .integration_types(vec![InstallationContext::User])
        .contexts(vec![
            InteractionContext::BotDm,
            InteractionContext::Guild,
            InteractionContext::PrivateChannel
        ])
}

async fn callback(ctx: Context, interaction: CommandInteraction)  -> Result<(), Error> {
    let message = CreateInteractionResponseMessage::new().content("Ping");
    let response = CreateInteractionResponse::Message(message);

    interaction.create_response(&ctx.http, response).await
}