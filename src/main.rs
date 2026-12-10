pub mod commands;

use std::env;
use dotenvy;
use serenity::all::{Command, Interaction, Ready};
use serenity::async_trait;
use serenity::prelude::*;

use commands::commands::SLASH_COMMANDS;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        println!("{} is connected", ready.user.name);

        for command in SLASH_COMMANDS {
            if let Err(why) = Command::create_global_command(&ctx.http, command.get_registration()).await {
                println!("Could not register command {}: {why}", command.get_name())
            }
        }
    }

    async fn interaction_create(&self,ctx: Context, interaction: Interaction) {
        if let Interaction::Command(command) = interaction {
            let Some(slash_command) = SLASH_COMMANDS.iter()
                .find(|c| c.get_name() == command.data.name)else { return; };

            if let Err(why) = slash_command.execute(ctx, command).await {
                println!("Command {} failed due to error: {why}", slash_command.get_name())
            }
        }
    }
}


#[tokio::main]
async fn main() {

    dotenvy::dotenv().ok();
    println!("Initialized .env");


    let token = env::var("TOKEN").expect("Expected a TOKEN in the environment variables");
    println!("Fetched token");

    let intents = GatewayIntents::non_privileged();

    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .await
        .expect("Error Creating Client");
    println!("Created client obj");

    println!("Starting bot...");
    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
