# UI デモ

最初は `/ui-demo` の「メニュー操作」を選び、返信の「…」から「確定」を押します。自分だけに受信確認が返れば、メッセージの送信と操作の受信を確認できています。

## 検証サーバーで起動する

[Discord で Bot を用意する](../getting-started/discord-setup) を参考に、検証用 Bot を検証サーバーにインストールします。検証用の `DISCORD_TOKEN` と `DISCORD_GUILD_ID` を環境に設定し、該当の機能が入った Akari のチェックアウトのルートで実行します。

```sh
cargo run --locked --example ui-demo
```

端末にコマンドの同期完了と Discord への接続が表示されたら、指定の検証サーバーのテキストチャンネルで `/ui-demo` を開きます。`feature` を省くと、自分だけに実行例が表示されます。選択肢に出る日本語名と、コードで受け取る値の対応は次のとおりです。

- メニュー操作 · `/ui-demo feature:overflow` — [Overflow Menu](./overflow-menu)
- 折りたたみ · `/ui-demo feature:collapsible` — [Collapsible](./collapsible)
- 色の入力 · `/ui-demo feature:color` — [Color Picker](./color-picker)
- サムネイルの比較 · `/ui-demo feature:thumbnail` — [Thumbnail のサイズ](./thumbnail-size)

モバイルでは `feature` の候補から選べます。メニュー操作では「確定」の返信、折りたたみでは初期状態と開閉、色の入力では任意欄を空にした提出、サムネイルでは狭い幅での縮小を確認します。

## 動かないとき

- コマンドが候補に出ない場合は、同期の表示、`DISCORD_GUILD_ID` の設定先、検証 Bot のインストール先、チャンネルでアプリコマンドを使える権限を確認します。コマンド候補をいったん閉じて開き直してください。
- 応答に失敗した場合は、端末の操作名・検証エラー・HTTP ステータス・Discord の数値コードを確認します。初回応答のコード `10062` が出た場合は、コマンドを再実行して新しい画面から試します。
- メッセージの自作例は [Components V2](./components-v2)、フォームの自作例は [入力フォーム](./modals) も参照してください。メニュー・折りたたみ・サムネイルを送るときは Akari の `reply_v2` または `reply_v2_ephemeral` を使います。
