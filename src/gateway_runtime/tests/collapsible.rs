use twilight_model::channel::{Message, message::Component};

use super::*;

#[tokio::test]
async fn collapsible_messages_and_partial_edits_reach_handlers() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (created, mut creates) = mpsc::channel(1);
    let (updated, mut updates) = mpsc::channel(1);
    let mut events = Events::new();
    events
        .on_message(async move |message: &Message| created.send(message.components.clone()).await);
    events.on_raw_message_edit(async move |message: &MessageUpdate| {
        updated.send(message.components.clone()).await
    });
    let (mut bot, shutdown) = Bot::new(FIXTURE_TOKEN)
        .unwrap()
        .add_intents(Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
        .with_events(events)
        .with_shutdown();
    bot.gateway_test_port = Some(address.port());

    let gateway = async {
        let mut socket = accept(&listener).await;
        receive_opcode(&mut socket, 2).await;
        send_ready(
            &mut socket,
            &format!("ws://{address}"),
            "collapsible",
            [0, 1],
        )
        .await;
        let components = json!([{
            "type": 24, "id": 1, "items": [
                {"label": "Details", "components": [{"type": 10, "id": 2, "content": "Text"}]}
            ]
        }]);
        let mut message: Value = serde_json::from_str(MESSAGE).unwrap();
        message["d"]["components"] = components.clone();
        message["d"]["flags"] = json!(32_768);
        send_dispatch(&mut socket, 2, "MESSAGE_CREATE", message["d"].take()).await;
        assert_eq!(creates.recv().await, Some(vec![Component::Unknown(24)]));

        let mut edit: Value = serde_json::from_str(PARTIAL_EDIT).unwrap();
        edit["d"]["components"] = components;
        send_dispatch(&mut socket, 3, "MESSAGE_UPDATE", edit["d"].take()).await;
        assert_eq!(
            updates.recv().await,
            Some(Some(vec![Component::Unknown(24)]))
        );
        shutdown.request();
        expect_close(&mut socket, 1000).await;
    };
    let (result, ()) = timeout(Duration::from_secs(6), async {
        tokio::join!(bot.start(), gateway)
    })
    .await
    .unwrap();
    assert!(result.is_ok(), "{result:?}");
}
