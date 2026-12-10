use serenity::all::{CreateCommand, CreateInteractionResponse, CreateInteractionResponseMessage, InstallationContext, CommandInteraction, InteractionContext, CreateCommandOption, CommandOptionType};
use serenity::client::Context;
use serenity::Error;
use crate::commands::{SlashCommand};
use crate::link_formatter;

const COMMAND_NAME: &'static str = "format-link";

pub const FORMAT_LINK_COMMAND: SlashCommand = SlashCommand {
    name: COMMAND_NAME,
    register,
    callback: |ctx, interaction| Box::pin(callback(ctx, interaction))
};

fn register() -> CreateCommand {
    CreateCommand::new(COMMAND_NAME)
        .description("Formats a social media link with a url replacement for better embeds")
        .integration_types(vec![InstallationContext::User])
        .contexts(vec![
            InteractionContext::BotDm,
            InteractionContext::Guild,
            InteractionContext::PrivateChannel
        ])
        .add_option(
            CreateCommandOption::new(
                CommandOptionType::String, "link", "The link to format with an embed url."
            ).required(true)
        )
}


async fn callback(ctx: Context, interaction: CommandInteraction) -> Result<(), Error> {
    let first_option = interaction.data.options.first();

    let [link_option, ..] = first_option.as_slice() else {
        return Err(Error::Other("No link provided to be able to format"));
    };

    let Some(link_input) = link_option.value.as_str() else {
        return Err(Error::Other("No link provided to be able to format"));
    };

    let replaced_link = match link_formatter::handle_formatting(link_input) {
        Ok(link) => link,
        Err(why) => return Err(Error::Other(why))
    };

    let message = CreateInteractionResponseMessage::new().content(std::format!("Formatted Link: {replaced_link}"));
    let response = CreateInteractionResponse::Message(message);

    interaction.create_response(&ctx.http, response).await
}

