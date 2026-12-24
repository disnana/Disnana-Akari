# Color Picker

`/ui-demo feature:color` を実行し、「メイン」の色を変更します。「任意」は空のまま送信すると、返信にメインの `#RRGGBB` と「未選択」が表示されます。黒を選ぶと `#000000` と表示されます。

## 入力欄を作り、値を読む

```rust
use disnana_akari::{
    Events, ModalContext, Result, SlashContext,
    ui::{ColorPicker, Modal, RgbColor},
};

async fn show(ctx: &mut SlashContext<'_>) -> Result<()> {
    let modal = Modal::new("guide:colors", "配色")
        .color_picker(ColorPicker::new("accent", "メイン")
            .default_color(RgbColor::from_rgb(88, 101, 242)))
        .color_picker(ColorPicker::new("secondary", "任意").required(false));
    ctx.show_modal(&modal).await
}

fn register(events: &mut Events) -> Result<()> {
    events.on_modal("guide:colors", async |ctx: &mut ModalContext<'_>| {
        let answer = match ctx.color_picker("secondary") {
            Some(Some(color)) => format!("#{:06X}", color.value()),
            Some(None) => "未選択".to_owned(),
            None => "色の入力欄を取得できませんでした。フォームを開き直してください。".to_owned(),
        };
        ctx.reply_ephemeral(&answer).await
    })
}
```

- Color Picker はモーダルの Label の中に置きます。Akari の `Modal::color_picker` が Label を付けます。Akari のモーダルには1〜5部品を指定します。
- 欄の `custom_id` は1〜100文字でフォーム内で一意にし、Label の表示名は45文字以内、説明は100文字以内にします。色は `0x000000`〜`0xFFFFFF` の RGB 整数です。初期値は任意で、入力は既定で必須です。
- フォームは `show_modal` で初回応答として開きます。提出はフォーム ID に登録した `on_modal` で受け、色はその中の欄 ID で読み取ります。

フォームが開かない場合は、先に返信や遅延応答を送っていないか確認します。未選択と欄の取得失敗は `Some(None)` と `None` で区別できます。

[Discord の Color Picker 仕様](https://docs.discord.com/developers/components/reference#color-picker)
