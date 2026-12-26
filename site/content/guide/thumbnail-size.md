# Thumbnail のサイズ

`/ui-demo feature:thumbnail` を実行すると、同じ画像の5サイズを上から比較できます。モバイルではチャンネルを狭い幅で開き、固定サイズとレスポンシブ指定を見比べます。レスポンシブ指定は表示できる幅が狭いときに縮小します。

## Section の横に画像を置く

```rust
use disnana_akari::{Result, SlashContext, ui::{ComponentsV2, Media, ThumbnailSize}};

async fn show(ctx: &mut SlashContext<'_>) -> Result<()> {
    let message = ComponentsV2::new().section_with_sized_thumbnail(
        ["**プロフィール**", "狭い画面では画像が縮みます。"],
        Media::new("https://cdn.discordapp.com/embed/avatars/0.png").description("プロフィール画像"),
        ThumbnailSize::MediumResponsive,
    );
    ctx.reply_v2_ephemeral(&message).await
}
```

| Akari の指定 | Discord の値 |
| --- | --- |
| `LargeResponsive` | 0、既定 |
| `Large` | 1、固定 |
| `MediumResponsive` | 2 |
| `Medium` | 3、固定 |
| `Small` | 4、固定 |

Thumbnail は Section のアクセサリーです。Section にはテキストを1〜3個入れます。`section_with_thumbnail` はサイズ指定を省略し、Discord の既定の `LargeResponsive` を使います。画像には HTTP(S) URL、または同じメッセージに添付した画像の `attachment://ファイル名` を指定します。

画像が出ない場合は、URL から画像を取得できるか、添付ファイル名が参照と一致するか確認します。Thumbnail で表示できるのは静止画・アニメーション画像です。

[Discord の Thumbnail 仕様](https://docs.discord.com/developers/components/reference#thumbnail)
