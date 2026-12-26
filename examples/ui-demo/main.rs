//! Discord の新しい UI を検証用サーバーで試すサンプルです。

use std::env;

use disnana_akari::{
    Bot, Error, Result, SlashCommands, SlashContext,
    ui::{ComponentsV2, Media, ThumbnailSize},
};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let guild = env::var("DISCORD_GUILD_ID")
        .map_err(Error::handler)?
        .parse()
        .map_err(Error::handler)?;
    let mut commands = SlashCommands::for_guild(guild);
    commands.register(
        "ui-demo",
        "Akari の UI を試す",
        vec![SlashCommands::string_option("feature", "thumbnail", false)],
        demo,
    )?;
    Bot::from_env()?.with_slash_commands(commands).start().await
}

async fn demo(ctx: &mut SlashContext<'_>) -> Result<()> {
    let image = || Media::new("https://cdn.discordapp.com/embed/avatars/0.png");
    let message = ComponentsV2::new()
        .section_with_sized_thumbnail(["大（固定）"], image(), ThumbnailSize::Large)
        .section_with_sized_thumbnail(["中（固定）"], image(), ThumbnailSize::Medium)
        .section_with_sized_thumbnail(["小（固定）"], image(), ThumbnailSize::Small)
        .section_with_sized_thumbnail(
            ["大（レスポンシブ）"],
            image(),
            ThumbnailSize::LargeResponsive,
        )
        .section_with_sized_thumbnail(
            ["中（レスポンシブ）"],
            image(),
            ThumbnailSize::MediumResponsive,
        );
    ctx.reply_v2_ephemeral(&message).await
}
