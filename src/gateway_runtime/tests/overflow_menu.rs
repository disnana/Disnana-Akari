use crate::ui::{Button, ComponentsV2, MenuActionItem, OverflowMenu, OverflowMenuGroup};

use super::{
    confirmations::{button, interaction_request},
    *,
};

#[tokio::test]
async fn overflow_menu_action_reaches_registered_handler_and_replies_with_v2() {
    let gateway = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = gateway.local_addr().unwrap();
    let http = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut events = Events::new();
    events
        .on_menu_action("confirm", async |ctx: &mut crate::ButtonContext<'_>| {
            assert_eq!(ctx.custom_id(), "confirm");
            let actions = OverflowMenu::new(vec![
                OverflowMenuGroup::new(vec![MenuActionItem::danger("delete", "削除")])
                    .label("操作"),
            ]);
            let links =
                OverflowMenu::new(vec![OverflowMenuGroup::new(vec![MenuActionItem::link(
                    "ガイド",
                    "https://example.com/help",
                )])]);
            let message = ComponentsV2::new()
                .overflow_row(vec![
                    Button::primary("continue", "続ける").into(),
                    actions.into(),
                ])
                .section_with_overflow_menu(["リンク"], links);
            ctx.reply_v2_ephemeral(&message).await
        })
        .unwrap();
    let (mut bot, shutdown) = Bot::new(FIXTURE_TOKEN)
        .unwrap()
        .with_events(events)
        .with_shutdown();
    bot.gateway_test_port = Some(address.port());
    bot.http_test_port = Some(http.local_addr().unwrap().port());

    let server = async {
        let mut socket = accept(&gateway).await;
        receive_opcode(&mut socket, 2).await;
        send_ready(&mut socket, &format!("ws://{address}"), "overflow", [0, 1]).await;
        let mut event = button("21", "confirm");
        event["data"]["component_type"] = json!(26);
        event["data"]["id"] = json!(3);
        event["message"]["flags"] = json!(32_768);
        event["message"]["components"] = json!([{
            "type": 1, "id": 1, "components": [{
                "type": 25, "id": 2, "groups": [{
                    "components": [{"type": 26, "id": 3, "style": 1, "label": "確定", "custom_id": "confirm"}]
                }]
            }]
        }]);
        send_dispatch(&mut socket, 2, "INTERACTION_CREATE", event).await;
        expect_close(&mut socket, 1000).await;
    };
    let callback = async {
        let (path, response, mut socket) = interaction_request(&http).await;
        assert!(path.starts_with("POST ") && path.contains("/interactions/21/"));
        assert_eq!(response["type"], 4);
        assert_eq!(response["data"]["flags"], 32_832);
        let row = &response["data"]["components"][0];
        assert_eq!(row["type"], 1);
        assert_eq!(row["components"][0]["type"], 2);
        let menu = &row["components"][1];
        assert_eq!(menu["type"], 25);
        let group = &menu["groups"][0];
        assert_eq!(group["label"], "操作");
        assert_eq!(
            group["components"][0],
            json!({
                "type": 26, "custom_id": "delete", "label": "削除", "style": 2, "disabled": false
            })
        );
        let section = &response["data"]["components"][1];
        assert_eq!(section["type"], 9);
        assert_eq!(section["accessory"]["type"], 25);
        assert_eq!(
            section["accessory"]["groups"][0]["components"][0],
            json!({
                "type": 26, "label": "ガイド", "style": 3, "url": "https://example.com/help", "disabled": false
            })
        );
        socket
            .write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        shutdown.request();
    };
    let (result, (), ()) = timeout(Duration::from_secs(6), async {
        tokio::join!(bot.start(), server, callback)
    })
    .await
    .unwrap();
    assert!(result.is_ok(), "{result:?}");
}
