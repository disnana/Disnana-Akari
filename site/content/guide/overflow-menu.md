# Overflow Menu

`/ui-demo feature:overflow` を実行し、返信の「…」から「確定」を選びます。「確定を受信しました。」が自分だけに表示されます。「Discord の仕様」はリンクを開きます。

## 組み立てと受け取り

`OverflowMenuGroup` に項目を入れ、`Events::on_menu_action` に同じ `custom_id` を登録します。

```rust
use disnana_akari::{
    ButtonContext, Events, Result, SlashContext,
    ui::{ComponentsV2, MenuActionItem, OverflowMenu, OverflowMenuGroup},
};

async fn show(ctx: &mut SlashContext<'_>) -> Result<()> {
    let menu = OverflowMenu::new(vec![OverflowMenuGroup::new(vec![
        MenuActionItem::new("guide:details", "詳細"),
        MenuActionItem::link("仕様", "https://docs.discord.com/developers/components/reference"),
    ]).label("操作")]);

    ctx.reply_v2_ephemeral(&ComponentsV2::new().overflow_menu(menu)).await
}

fn register(events: &mut Events) -> Result<()> {
    events.on_menu_action("guide:details", async |ctx: &mut ButtonContext<'_>| {
        ctx.reply_ephemeral("詳細を選びました。").await
    })
}
```

- `overflow_menu` は専用の Action Row を作ります。`overflow_row` ではボタンとメニューを合計5個まで置けます。選択メニューは専用の行に置きます。
- `section_with_overflow_menu` はテキストの横にメニューを置きます。Section のテキストは1〜3個です。
- グループは1〜8個で、メニュー全体の項目は最大8個です。グループには各1項目以上が必要です。項目・グループのラベルは1〜80文字、任意の項目説明は1〜100文字です。
- 操作用 `custom_id` は1〜100文字で、メッセージ内で一意にします。リンクには Akari が検証する512文字以内の絶対 HTTP(S) URL を指定します。メニューと各操作項目は Components V2 の40部品上限に含まれます。

クリックしても Bot が応答しない場合は、リンク項目と無効化された項目の設定、`on_menu_action` の登録名、送信した `custom_id` を確認します。メニューを開くだけではイベントは届きません。

[Discord の Overflow Menu 仕様](https://docs.discord.com/developers/components/reference#overflow-menu)
