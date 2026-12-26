//! Discord の新しい UI を検証用サーバーで試すサンプルです。

use std::env;

use disnana_akari::{
    Bot, Error, Events, InfoEvent, Messages, Result, SlashCommands, SlashContext,
    model::application::command::CommandOption,
    ui::{
        CollapsibleItem, ColorPicker, ComponentsV2, Media, MenuActionItem, Modal, OverflowMenu,
        OverflowMenuGroup, RgbColor, ThumbnailSize,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Feature {
    Overflow,
    Collapsible,
    Color,
    Thumbnail,
}

impl Feature {
    const ALL: [Self; 4] = [
        Self::Overflow,
        Self::Collapsible,
        Self::Color,
        Self::Thumbnail,
    ];

    fn choice(self) -> (&'static str, &'static str) {
        match self {
            Self::Overflow => ("メニュー操作", "overflow"),
            Self::Collapsible => ("折りたたみ", "collapsible"),
            Self::Color => ("色の入力", "color"),
            Self::Thumbnail => ("サムネイルの比較", "thumbnail"),
        }
    }

    fn from_choice(value: Option<&str>) -> Option<Self> {
        let value = value?;
        Self::ALL
            .into_iter()
            .find(|feature| feature.choice().1 == value)
    }
}

fn feature_option() -> CommandOption {
    let mut option = SlashCommands::string_option("feature", "試す機能を選ぶ", false);
    option.choices = Some(
        Feature::ALL
            .into_iter()
            .map(|feature| {
                let (name, value) = feature.choice();
                SlashCommands::string_choice(name, value)
            })
            .collect(),
    );
    option
}

fn usage() -> String {
    let mut lines =
        vec!["試す機能を選んでください。最初は「メニュー操作」がおすすめです。".to_owned()];
    lines.extend(Feature::ALL.into_iter().map(|feature| {
        let (name, value) = feature.choice();
        format!("- {name} · `/ui-demo feature:{value}`")
    }));
    lines.join("\n")
}

#[tokio::main(flavor = "current_thread")]
#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "検証 Bot の同期状況と、秘密を含まない診断を端末に表示する"
)]
async fn main() -> Result<()> {
    let guild = env::var("DISCORD_GUILD_ID")
        .map_err(|_| Error::msg("検証サーバーの ID を DISCORD_GUILD_ID に設定してください。"))?
        .parse()
        .map_err(|_| Error::msg("DISCORD_GUILD_ID に検証サーバーの数値 ID を指定してください。"))?;
    let mut commands = SlashCommands::for_guild(guild);
    commands.register(
        "ui-demo",
        "Akari の UI を試す",
        vec![feature_option()],
        demo,
    )?;
    let mut events = Events::new();
    events.on_menu_action("ui-demo:overflow:confirm", async |ctx| -> Result<()> {
        ctx.reply_ephemeral("確定を受信しました。").await
    })?;
    events.on_modal("ui-demo:color", async |ctx| -> Result<()> {
        let reply = color_reply(ctx.color_picker("accent"), ctx.color_picker("optional"));
        ctx.reply_ephemeral(&reply).await
    })?;
    let mut messages = Messages::default();
    messages.slash_command_failed =
        Some("デモを開けませんでした。端末のログを確認してください。".into());
    messages.button_failed =
        Some("操作に失敗しました。/ui-demo で画面を開き直してください。".into());
    messages.modal_failed =
        Some("色を受け取れませんでした。/ui-demo でフォームを開き直してください。".into());
    Bot::from_env()?
        .with_messages(messages)
        .on_info(|event| match event {
            InfoEvent::SlashCommandsSynced { .. } => {
                println!("/ui-demo を検証サーバーに同期しました。")
            }
            InfoEvent::GatewayReady => println!("Discord に接続しました。"),
            InfoEvent::InteractionResponseFailed {
                http_status,
                discord_code,
                ..
            } => {
                eprintln!(
                    "応答に失敗しました（HTTP {http_status:?} / Discord {discord_code:?}）。"
                );
            }
            _ => {}
        })
        .on_error(|report| {
            eprintln!(
                "UI デモのエラー（{} / {}）",
                report.source,
                report.name.unwrap_or("名称なし")
            );
            if let Error::InvalidUi(reason) = report.error {
                eprintln!("{reason}");
            }
        })
        .with_events(events)
        .with_slash_commands(commands)
        .start()
        .await
}

async fn demo(ctx: &mut SlashContext<'_>) -> Result<()> {
    match Feature::from_choice(ctx.string("feature")) {
        Some(Feature::Overflow) => reply_overflow(ctx).await,
        Some(Feature::Collapsible) => reply_collapsible(ctx).await,
        Some(Feature::Color) => open_color(ctx).await,
        Some(Feature::Thumbnail) => reply_thumbnail(ctx).await,
        None => ctx.reply_ephemeral(&usage()).await,
    }
}

fn color_reply(accent: Option<Option<RgbColor>>, optional: Option<Option<RgbColor>>) -> String {
    let (Some(Some(accent)), Some(optional)) = (accent, optional) else {
        return "色の入力欄を取得できませんでした。/ui-demo からフォームを開き直してください。"
            .into();
    };
    let optional = optional.map_or_else(
        || "未選択".to_owned(),
        |color| format!("#{:06X}", color.value()),
    );
    format!("メイン #{:06X} / 任意 {optional}", accent.value())
}

async fn open_color(ctx: &mut SlashContext<'_>) -> Result<()> {
    let modal = Modal::new("ui-demo:color", "色のサンプル")
        .color_picker(
            ColorPicker::new("accent", "メイン").default_color(RgbColor::from_rgb(88, 101, 242)),
        )
        .color_picker(ColorPicker::new("optional", "任意").required(false));
    ctx.show_modal(&modal).await
}

async fn reply_overflow(ctx: &mut SlashContext<'_>) -> Result<()> {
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
    ctx.reply_v2_ephemeral(
        &ComponentsV2::new()
            .text("**メニュー操作**\n下の「…」を開いて「確定」を選びます。")
            .overflow_menu(menu),
    )
    .await
}

async fn reply_collapsible(ctx: &mut SlashContext<'_>) -> Result<()> {
    let message = ComponentsV2::new().collapsible(vec![
        CollapsibleItem::new(
            "閉じている項目",
            ComponentsV2::new().text("閉じた状態から開けました。"),
        ),
        CollapsibleItem::new(
            "開いている項目",
            ComponentsV2::new().text("この項目は最初から見えます。"),
        )
        .expanded(true),
    ]);
    ctx.reply_v2_ephemeral(&message).await
}

async fn reply_thumbnail(ctx: &mut SlashContext<'_>) -> Result<()> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use disnana_akari::model::application::command::CommandOptionChoiceValue;

    #[test]
    fn color_reply_distinguishes_black_an_empty_choice_and_missing_fields() {
        let black = RgbColor::from_rgb(0, 0, 0);
        let white = RgbColor::from_rgb(255, 255, 255);
        assert_eq!(
            color_reply(Some(Some(black)), Some(None)),
            "メイン #000000 / 任意 未選択"
        );
        assert_eq!(
            color_reply(Some(Some(black)), Some(Some(white))),
            "メイン #000000 / 任意 #FFFFFF"
        );
        for (accent, optional) in [
            (None, Some(None)),
            (Some(None), Some(None)),
            (Some(Some(black)), None),
        ] {
            assert!(color_reply(accent, optional).contains("開き直してください"));
        }
    }

    #[test]
    fn every_advertised_choice_routes_and_missing_or_unknown_values_show_usage() {
        let option = feature_option();
        assert_eq!(option.required, Some(false));
        let choices = option.choices.unwrap();
        assert_eq!(choices.len(), Feature::ALL.len());
        let help = usage();
        for (choice, expected) in choices.iter().zip(Feature::ALL) {
            let CommandOptionChoiceValue::String(value) = &choice.value else {
                panic!("expected a string choice");
            };
            assert_eq!(Feature::from_choice(Some(value)), Some(expected));
            assert!(help.contains(&format!("/ui-demo feature:{value}")));
        }
        assert_eq!(Feature::from_choice(None), None);
        assert_eq!(Feature::from_choice(Some("thumnail")), None);
    }
}
