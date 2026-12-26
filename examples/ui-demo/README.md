# Discord の UI を試す

検証用サーバーに検証用 Bot をインストールし、環境変数 `DISCORD_TOKEN` と `DISCORD_GUILD_ID` を設定します。リポジトリのルートで `cargo run --locked --example ui-demo` を実行します。

端末にコマンドの同期完了と接続が表示されたら、指定したサーバーで `/ui-demo` を開きます。`feature` の候補から「メニュー操作」を選ぶのが最初の確認に向いています。引数を省くと実行例が本人だけに表示されます。

| コマンド | 確認する操作 |
| --- | --- |
| `/ui-demo feature:overflow` | 「…」から「確定」を選び、本人だけに受信確認が返ることを確認します。「Discord の仕様」はリンクを開きます。 |
| `/ui-demo feature:collapsible` | 閉じている項目を開き、開いている項目を閉じます。開閉は Discord クライアント内で行われます。 |
| `/ui-demo feature:color` | メインの色を変更し、任意欄を空にして送信します。返信で RGB 値と「未選択」を確認します。 |
| `/ui-demo feature:thumbnail` | 同じ画像の5サイズを比べます。狭い画面でレスポンシブ指定の縮小を確認します。 |

コマンドが見つからないときは同期の表示と検証サーバーの ID を照合します。応答が失敗した場合は、端末の操作名、検証エラー、HTTP ステータスや Discord の数値コードを確認します。各機能の制約と Akari のコード例は [UI デモのガイド](https://disnana.github.io/Disnana-Akari/guide/ui-demo.html) にあります。
