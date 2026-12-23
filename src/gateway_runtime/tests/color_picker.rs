use crate::ui::{ColorPicker, Modal, RgbColor};

use super::{
    confirmations::{button, interaction_request},
    *,
};

#[tokio::test]
async fn color_picker_modal_round_trips_through_gateway_and_http() {
    let gateway = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = gateway.local_addr().unwrap();
    let http = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut events = Events::new();
    events
        .on_button("open", async |ctx: &mut crate::ButtonContext<'_>| {
            ctx.show_modal(
                &Modal::new("colors", "配色")
                    .color_picker(
                        ColorPicker::new("primary", "メイン")
                            .default_color(RgbColor::from_rgb(88, 101, 242)),
                    )
                    .color_picker(ColorPicker::new("secondary", "任意").required(false)),
            )
            .await
        })
        .unwrap();
    events
        .on_modal("colors", async |ctx: &mut crate::ModalContext<'_>| {
            assert_eq!(
                ctx.color_picker("primary"),
                Some(Some(RgbColor::from_rgb(0, 0, 0)))
            );
            assert_eq!(ctx.color_picker("secondary"), Some(None));
            assert_eq!(ctx.color_picker("unknown"), None);
            ctx.reply_ephemeral("配色を受信しました。").await
        })
        .unwrap();
    let (mut bot, shutdown) = Bot::new(FIXTURE_TOKEN)
        .unwrap()
        .with_events(events)
        .with_shutdown();
    bot.gateway_test_port = Some(address.port());
    bot.http_test_port = Some(http.local_addr().unwrap().port());
    let (opened, mut modal) = mpsc::channel(1);

    let server = async {
        let mut socket = accept(&gateway).await;
        receive_opcode(&mut socket, 2).await;
        send_ready(
            &mut socket,
            &format!("ws://{address}"),
            "color-picker",
            [0, 1],
        )
        .await;
        send_dispatch(&mut socket, 2, "INTERACTION_CREATE", button("21", "open")).await;
        assert_eq!(modal.recv().await, Some(()));
        let mut submission = button("22", "unused");
        submission["type"] = json!(5);
        submission["data"] = json!({
            "custom_id": "colors",
            "components": [
                {"type": 18, "id": 1, "component": {
                    "type": 28, "id": 2, "custom_id": "primary", "value": 0
                }},
                {"type": 18, "id": 3, "component": {
                    "type": 28, "id": 4, "custom_id": "secondary", "value": null
                }}
            ]
        });
        send_dispatch(&mut socket, 3, "INTERACTION_CREATE", submission).await;
        expect_close(&mut socket, 1000).await;
    };
    let callbacks = async {
        let (path, response, mut socket) = interaction_request(&http).await;
        assert!(path.starts_with("POST ") && path.contains("/interactions/21/"));
        assert_eq!(response["type"], 9);
        assert_eq!(response["data"]["custom_id"], "colors");
        assert_eq!(
            response["data"]["components"],
            json!([
                {"type": 18, "label": "メイン", "component": {
                    "type": 28, "custom_id": "primary", "required": true, "default": 0x5865F2
                }},
                {"type": 18, "label": "任意", "component": {
                    "type": 28, "custom_id": "secondary", "required": false
                }}
            ])
        );
        socket
            .write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        opened.send(()).await.unwrap();

        let (path, response, mut socket) = interaction_request(&http).await;
        assert!(path.starts_with("POST ") && path.contains("/interactions/22/"));
        assert_eq!(response["type"], 4);
        assert_eq!(response["data"]["flags"], 64);
        assert_eq!(response["data"]["content"], "配色を受信しました。");
        socket
            .write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        shutdown.request();
    };
    let (result, (), ()) = timeout(Duration::from_secs(6), async {
        tokio::join!(bot.start(), server, callbacks)
    })
    .await
    .unwrap();
    assert!(result.is_ok(), "{result:?}");
}
