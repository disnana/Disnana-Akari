# Collapsible

`/ui-demo feature:collapsible` を実行します。「閉じている項目」を開き、「開いている項目」を閉じます。項目を複数同時に開けます。開閉は各利用者の Discord クライアント内で行われます。

## 折りたたみを送る

```rust
use disnana_akari::{Result, SlashContext, ui::{CollapsibleItem, ComponentsV2}};

async fn show(ctx: &mut SlashContext<'_>) -> Result<()> {
    let details = CollapsibleItem::new("配送", ComponentsV2::new().text("発送準備中です。"))
        .description("現在の状態")
        .expanded(true);
    ctx.reply_v2_ephemeral(&ComponentsV2::new().collapsible(vec![details])).await
}
```

- 折りたたみはメッセージ直下または Container 内に置けます。1〜10項目が必要です。各項目の見出しと任意の説明は1〜100文字のプレーンテキストです。初期状態は閉じています。
- 各項目には Action Row、Section、Text Display、Media Gallery、File、Separator のいずれかを1個以上置きます。Container や別の Collapsible を項目内に入れると Akari の検証で失敗します。
- Components V2 の40部品上限には Collapsible 本体と項目内の部品が入ります。項目の見出しは部品数に入りません。

開閉時の Gateway イベントや Bot の返信はありません。送信エラーの場合は、入れ子・空の項目・全体の部品数を確認します。Twilight 0.18 では受信メッセージの折りたたみは `Component::Unknown(24)` として扱われます。受信側で項目の内容を使う場合は、送信に使ったデータをアプリ側で保持してください。

[Discord の Collapsible 仕様](https://docs.discord.com/developers/components/reference#collapsible)
