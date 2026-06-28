use poise::serenity_prelude as serenity;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{Read, Write},
    sync::{Mutex, Arc},
};
use tokio_cron_scheduler::{Job, JobScheduler};
use tokio::sync::OnceCell;

const CHARACTER_SCALING: u32 = 50;

#[derive(Default, Deserialize, Serialize)]
struct Data {
    #[serde(skip_serializing, default)]
    data_file: String,
    guild_channels: Mutex<HashMap<serenity::GuildId, HashSet<serenity::ChannelId>>>,
    channel_map: Mutex<HashMap<serenity::ChannelId, ChannelData>>,
}

impl Data {
    // Helper function to save current state to disk
    fn save_to_file(&self) -> Result<(), Error> {
        let json = serde_json::to_string_pretty(self)?;
        let mut file = File::create(&self.data_file)?;
        file.write_all(json.as_bytes())?;
        Ok(())
    }
}

#[derive(Default, Deserialize, Serialize)]
struct ChannelData {
    messages: u32,
    characters: u32,
}

impl ChannelData {
    fn generate_message(&self) -> Option<String> {
        let characters = self.characters / CHARACTER_SCALING;
        if self.messages>=3000 || characters>=3000 {
            Some(String::from("https://media.discordapp.net/attachments/1424067888381165709/1520507819487658204/yap_level_catastrophic.png?ex=6a421b81&is=6a40ca01&hm=29088db895d418f2d983ee77a883185ebade2e1c53d2ac37112d2610dd1abb24&=&format=webp&quality=lossless"))
        } else if self.messages>=1000 || characters>=1000 {
            Some(String::from("https://media.discordapp.net/attachments/1424067888381165709/1520507819747442769/yap_level_extreme.png?ex=6a421b81&is=6a40ca01&hm=8623a8003f585b1f123b38d148663cfc66ee264f70a0d25e1548cf2c639a4db4&=&format=webp&quality=lossless"))
        } else if self.messages>=400 || characters>=400 {
            Some(String::from("https://media.discordapp.net/attachments/1424067888381165709/1520507819995037838/yap_level_severe.png?ex=6a421b81&is=6a40ca01&hm=9bb636cab5618be89c4e9b03021a4731837f3e1f4e3ef799e0b9b7d988cf5c6d&=&format=webp&quality=lossless"))
        } else if self.messages>=150 || characters>=150 {
            Some(String::from("https://media.discordapp.net/attachments/1424067888381165709/1520507820259410040/yap_level_very_high.png?ex=6a421b82&is=6a40ca02&hm=e510547b3879cdd19193db211eb719a8d72feff8ad20169e96f0c65bb3c2d280&=&format=webp&quality=lossless"))
        } else if self.messages>=100 || characters>=100 {
            Some(String::from("https://media.discordapp.net/attachments/1424067888381165709/1520507820502417559/yap_level_high.png?ex=6a421b82&is=6a40ca02&hm=b1bae6e66849ce06bb4537eba594c148d8314f48b8761bba9267d1082e41daf2&=&format=webp&quality=lossless"))
        } else if self.messages>=50 || characters>=50 {
            Some(String::from("https://media.discordapp.net/attachments/1424067888381165709/1520506649087840316/image.png?ex=6a421a6a&is=6a40c8ea&hm=2f90ea852373857b2da68e2a3e647e291417e11f08463d4b8e08516171d555c6&=&format=webp&quality=lossless"))
        } else if self.messages>=2 || characters>=200 {
            Some(String::from("https://media.discordapp.net/attachments/1424067888381165709/1520802420018643044/image.png?ex=6a428520&is=6a4133a0&hm=8a597bbe9a80e48026ed2ef95704bb64a72ff1db4ee5f756e0b57a66582959b0&=&format=webp&quality=lossless"))
        } else {
            None
        }
    }
}

type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Arc<Data>, Error>;

#[poise::command(slash_command, ephemeral, guild_only)]
async fn track_channel(
    ctx: Context<'_>,
    #[description = "Channel to be tracked (defaults to current channel)"] channel: Option<
        serenity::GuildChannel,
    >,
) -> Result<(), Error> {
    let guild_channel = channel.unwrap_or(ctx.guild_channel().await.expect("Guild only"));
    let guild_id = ctx.guild_id().expect("Guild only");

    if guild_channel.guild_id != guild_id {
        ctx.say(format!(
            "Can't track channel from another guild with channel_id {}",
            guild_channel.id
        ))
        .await?;
    } else {
        ctx.data()
            .channel_map
            .lock()
            .unwrap()
            .entry(guild_channel.id)
            .or_default();
        ctx.data()
            .guild_channels
            .lock()
            .unwrap()
            .entry(guild_id)
            .and_modify(|set| {
                set.insert(guild_channel.id);
            })
            .or_insert(HashSet::from([guild_channel.id]));

        if let Err(e) = ctx.data().save_to_file() {
            println!("Error saving data: {}", e);
        }

        ctx.say(format!("Now tracking channel with id {}", guild_channel.id))
            .await?;
        guild_channel
            .say(ctx, "This channel is being tracked")
            .await?;
    }

    Ok(())
}

#[poise::command(slash_command, ephemeral, guild_only)]
async fn untrack_channel(
    ctx: Context<'_>,
    #[description = "Channel to stop tracking (defaults to current channel)"] channel: Option<
        serenity::GuildChannel,
    >,
) -> Result<(), Error> {
    let guild_channel = channel.unwrap_or(ctx.guild_channel().await.expect("Guild only"));
    let guild_id = ctx.guild_id().expect("Guild only");

    if guild_channel.guild_id != guild_id {
        ctx.say(format!(
            "Can't untrack channel from another guild with channel_id {}",
            guild_channel.id
        ))
        .await?;
    } else {
        ctx.data()
            .channel_map
            .lock()
            .unwrap()
            .remove(&guild_channel.id);
        // currently doesn't delete the entry even if tracked channels in that guild is empty
        ctx.data()
            .guild_channels
            .lock()
            .unwrap()
            .entry(guild_id)
            .and_modify(|set| {
                set.remove(&guild_channel.id);
            });

        if let Err(e) = ctx.data().save_to_file() {
            println!("Error saving data: {}", e);
        }

        ctx.say(format!(
            "No longer tracking channel with id {}",
            guild_channel.id
        ))
        .await?;
        guild_channel
            .say(ctx, "This channel has stopped being tracked")
            .await?;
    }

    Ok(())
}

#[poise::command(slash_command, ephemeral, guild_only)]
async fn list_tracked_channels(ctx: Context<'_>) -> Result<(), Error> {
    let guild_id = ctx.guild_id().expect("Guild only");
    let tracked_channels: Option<HashSet<serenity::ChannelId>> = ctx
        .data()
        .guild_channels
        .lock()
        .unwrap()
        .get(&guild_id)
        .cloned();

    let tracked_channels_string = match tracked_channels {
        None => "No channels tracked in this guild".to_string(),
        Some(set) => {
            let mut acc = String::new();
            for channel_id in set {
                let name = channel_id.name(ctx).await?;
                acc.push_str(&name);
                acc.push('\n');
            }

            if acc.is_empty() {
                "No channels tracked in this guild".to_string()
            } else {
                acc
            }
        }
    };
    ctx.say(tracked_channels_string).await?;
    Ok(())
}

#[poise::command(slash_command, ephemeral)]
async fn show_channel_stats(
    ctx: Context<'_>,
    #[description = "Channel to show stats for"] channel: Option<serenity::ChannelId>,
) -> Result<(), Error> {
    let c = channel.unwrap_or_else(|| ctx.channel_id());

    let response = if let Some(stats) = ctx.data().channel_map.lock().unwrap().get(&c) {
        format!(
            "📊 **Stats for this channel:**\n✉️ Messages: {}\n🔤 Characters: {}",
            stats.messages, stats.characters
        )
    } else {
        "❌ This channel is not currently being tracked. Use `/track_channel` to start tracking."
            .to_string()
    };
    ctx.say(response).await?;
    Ok(())
}

async fn event_handler(
    _ctx: &serenity::Context,
    event: &serenity::FullEvent,
    data: &Data,
) -> Result<(), Error> {
    let mut modified = false;

    if let serenity::FullEvent::GuildDelete { incomplete, full } = event {
        // If unavailable is false, the bot was kicked, banned, or the guild was deleted.
        // If it's true, the guild is just temporarily down/offline.
        if !incomplete.unavailable {
            let guild_name = full
                .as_ref()
                .map(|g| g.name.clone())
                .unwrap_or_else(|| "Unknown Guild".to_string());
            println!(
                "The bot was kicked out of guild: {} (ID: {})",
                guild_name, incomplete.id
            );
            if let Some(tracked_channels) =
                data.guild_channels.lock().unwrap().remove(&incomplete.id)
            {
                let mut channel_map = data.channel_map.lock().unwrap();
                for channel_id in tracked_channels {
                    channel_map.remove(&channel_id);
                }
                modified = true;
            }
        }
    } else if let serenity::FullEvent::Message { new_message } = event {
        // Skip messages sent by bots to avoid infinite loops or tracking other bots
        if new_message.author.bot {
            return Ok(());
        }

        let mut channel_map = data.channel_map.lock().unwrap();

        if let Some(stats) = channel_map.get_mut(&new_message.channel_id) {
            stats.messages += 1;
            stats.characters += new_message.content.chars().count() as u32;
            modified = true;
        }
    }

    if modified && let Err(e) = data.save_to_file() {
        println!("Error saving data during event: {}", e);
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let token = std::env::var("YAPOMETER_DISCORD_TOKEN").expect("missing YAPOMETER_DISCORD_TOKEN");
    let data_file =
        std::env::var("YAPOMETER_DATA_FILE").unwrap_or("yapometer_data.json".to_string());
    let intents =
        serenity::GatewayIntents::non_privileged() | serenity::GatewayIntents::MESSAGE_CONTENT;

    let discord_ctx: Arc<OnceCell<serenity::Context>> = Arc::new(OnceCell::new());
    let discord_ctx_clone = Arc::clone(&discord_ctx);

    let mut data_struct: Data = match File::open(&data_file) {
        Ok(mut file) => {
            let mut contents = String::new();
            file.read_to_string(&mut contents)?;
            serde_json::from_str(&contents).unwrap_or_else(|e| {
                println!("Failed to parse data file: {}", e);
                println!("Starting fresh");
                Data::default()
            })
        }
        Err(_) => {
            println!("No data file found, starting fresh.");
            Data::default()
        }
    };

    data_struct.data_file = data_file;
    if let Err(e) = data_struct.save_to_file() {
        println!("Error during initial write to file: {}", e);
    } else {
        println!("Successful initial write to file.");
    }
    let data = Arc::new(data_struct);
    let data_clone = Arc::clone(&data);

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![
                track_channel(),
                untrack_channel(),
                list_tracked_channels(),
                show_channel_stats(),
            ],
            event_handler: |ctx, event, _framework, data| Box::pin(event_handler(ctx, event, data)),
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                discord_ctx_clone.set(ctx.clone())?;
                Ok(data_clone)
            })
        })
        .build();

    let sched = JobScheduler::new().await?;

    let job = Job::new_async("0 59 23 * * *", move |_id, _lock| {
        let data_clone = Arc::clone(&data);
        let discord_ctx_clone = Arc::clone(&discord_ctx);
        Box::pin(async move {
            println!("Running once-a-day async background task...");
            let mut modified = false;
            let mut messages: Vec<(serenity::ChannelId, String)> = Vec::new();
            for (&channel_id, channel_data) in data_clone.channel_map.lock().unwrap().iter_mut() {
                if channel_data.messages > 0 {
                    if let Some(message) = channel_data.generate_message() {
                        messages.push((channel_id, message));
                    }
                    *channel_data = ChannelData::default();
                    modified = true;
                }
            }

            if modified && let Err(e) = data_clone.save_to_file() {
                println!("Error saving data during event: {}", e);
            }

            for (channel_id, message_str) in messages {
                let message = serenity::CreateMessage::new().content(&message_str);
                if let Err(e) = channel_id.send_message(&discord_ctx_clone.get().unwrap().http, message).await {
                    println!("Error sending message ({}) to channel {}: {}", message_str, channel_id, e);
                }
            }
            println!("Task complete!");
        })
    })?;

    println!("Starting cron scheduler...");
    sched.add(job).await?;
    sched.start().await?;
    println!("Cron scheduler successfully started!");

    let mut client = serenity::ClientBuilder::new(token, intents)
        .framework(framework)
        .await?;
    println!("Starting Discord bot...");
    client.start().await?; // This blocks forever

    Ok(())
}
