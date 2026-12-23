//! Discord の新しい UI を検証用サーバーで試すサンプルです。

use std::env;

use disnana_akari::{
    Bot, Error, Events, Result, SlashCommands, SlashContext,
    ui::{
        CollapsibleItem, ColorPicker, ComponentsV2, Media, MenuActionItem, Modal, OverflowMenu,
        OverflowMenuGroup, RgbColor, ThumbnailSize,
    },
};

#[tokio::main(flavor = "current_thread")]
#[expect(
    clippy::print_stdout,
    reason = "検証 Bot が接続したことを端末に表示する"
)]
async fn main() -> Result<()> {
    let guild = env::var("DISCORD_GUILD_ID")
        .map_err(Error::handler)?
        .parse()
        .map_err(Error::handler)?;
    let mut commands = SlashCommands::for_guild(guild);
    commands.register(
        "ui-demo",
        "Akari の UI を試す",
        vec![SlashCommands::string_option(
            "feature",
            "thumbnail / collapsible / overflow / color",
            false,
        )],
        demo,
    )?;
    let mut events = Events::new();
    events.on_ready(async |_| -> Result<()> {
        println!("UI demo ready");
        Ok(())
    });
    events.on_menu_action("ui-demo:overflow:confirm", async |ctx| -> Result<()> {
        ctx.reply_ephemeral("確定を受信しました。").await
    })?;
    events.on_modal("ui-demo:color", async |ctx| -> Result<()> {
        let format_color = |color: Option<RgbColor>| {
            color.map_or_else(
                || "未選択".to_owned(),
                |color| format!("#{:06X}", color.value()),
            )
        };
        let accent = format_color(ctx.color_picker("accent").flatten());
        let optional = format_color(ctx.color_picker("optional").flatten());
        ctx.reply_ephemeral(&format!("メイン: {accent} / 任意: {optional}"))
            .await
    })?;
    Bot::from_env()?
        .with_events(events)
        .with_slash_commands(commands)
        .start()
        .await
}

async fn demo(ctx: &mut SlashContext<'_>) -> Result<()> {
    if ctx.string("feature") == Some("color") {
        let modal = Modal::new("ui-demo:color", "色のサンプル")
            .color_picker(
                ColorPicker::new("accent", "メイン")
                    .default_color(RgbColor::from_rgb(88, 101, 242)),
            )
            .color_picker(ColorPicker::new("optional", "任意").required(false));
        return ctx.show_modal(&modal).await;
    }
    if ctx.string("feature") == Some("overflow") {
        let menu = OverflowMenu::new(vec![
            OverflowMenuGroup::new(vec![
                MenuActionItem::new("ui-demo:overflow:confirm", "確定"),
                MenuActionItem::link(
                    "Discord の仕様",
                    "https://docs.discord.com/developers/components/reference#overflow-menu",
                ),
            ])
            .label("操作"),
        ]);
        return ctx
            .reply_v2_ephemeral(
                &ComponentsV2::new()
                    .text("… メニューから確定を選んでください。")
                    .overflow_menu(menu),
            )
            .await;
    }
    if ctx.string("feature") == Some("collapsible") {
        let message = ComponentsV2::new().collapsible(vec![
            CollapsibleItem::new(
                "開いてください",
                ComponentsV2::new().text("閉じた状態から開けました。"),
            ),
            CollapsibleItem::new(
                "開いた状態",
                ComponentsV2::new().text("この項目は最初から見えます。"),
            )
            .expanded(true),
        ]);
        return ctx.reply_v2_ephemeral(&message).await;
    }
    let image = || Media::new("https://cdn.discordapp.com/embed/avatars/0.png");
    let message = ComponentsV2::new()
        .section_with_sized_thumbnail(["大（固定）"], image(), ThumbnailSize::Large)
        .section_with_sized_thumbnail(["中（固定）"], image(), ThumbnailSize::Medium)
        .section_with_sized_thumbnail(["小（固定）"], image(), ThumbnailSize::Small)
        .section_with_sized_thumbnail(
            ["大（レスポンシブ）"],
            image(),
            ThumbnailSize::LargeResponsive,
        );
    ctx.reply_v2_ephemeral(&message).await
}
