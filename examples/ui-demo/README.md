# Discord の UI を試す

検証用サーバーにテスト Bot をインストールし、環境変数 `DISCORD_TOKEN` と `DISCORD_GUILD_ID` を設定してから、リポジトリのルートで `cargo run --locked --example ui-demo` を実行します。サンプルは指定したサーバーに `/ui-demo` を登録します。

| コマンド | 確認する操作 |
| --- | --- |
| `/ui-demo feature:overflow` | メニューの「確定」を選ぶと本人だけに受信確認が返ります。リンク項目は Discord の仕様ページを開きます。 |
| `/ui-demo feature:collapsible` | 最初の項目を開き、最初から開いている項目を閉じられます。開閉は Discord クライアント内で行われます。 |
| `/ui-demo feature:color` | モーダルでメインの色を変更し、任意欄を空のまま送信します。メインの RGB 16 進数と「未選択」が本人だけに返ります。任意欄を選んで再送すると両方の値が返ります。 |
| `/ui-demo feature:thumbnail` | 同じ画像で大・中・小の固定サイズと、大・中のレスポンシブサイズを比べます。画面幅を変えて縮小を確認します。 |

iPhone では最新の Discord アプリで、対象サーバーのテキストチャンネルを開いて試してください。
