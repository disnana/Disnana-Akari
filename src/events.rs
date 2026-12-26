use std::{future::Future, num::NonZeroUsize, pin::Pin, sync::Arc};

use twilight_gateway::{Event, EventTypeFlags, Intents};
use twilight_model::channel::Message;

pub use twilight_model::gateway::payload::incoming::{MessageDelete, MessageDeleteBulk, Ready};

mod activity;
mod cached_members;
mod cached_messages;
mod dynamic_interactions;
mod gateway;
mod reactions;
mod ui_sessions;
mod voice_notifications;
pub(crate) use activity::ActivityEvent;
use activity::ActivityHandlers;
pub use activity::{MessagePollVoteAdd, MessagePollVoteRemove, TypingStart};
use cached_members::CachedMemberHandlers;
use cached_messages::CachedMessageHandlers;
use gateway::GatewayHandlers;
pub use gateway::GatewayPayload;
pub(crate) use reactions::ReactionEvent;
use reactions::ReactionHandlers;
pub use reactions::{ReactionAdd, ReactionRemove, ReactionRemoveAll, ReactionRemoveEmoji};
use voice_notifications::VoiceNotificationHandlers;
pub use voice_notifications::{
    GuildSoundboardSoundCreate, GuildSoundboardSoundDelete, GuildSoundboardSoundUpdate,
    GuildSoundboardSoundsUpdate, SoundboardSound, SoundboardSoundId, SoundboardSoundMarker,
    SoundboardSounds, VoiceChannelEffectSend, VoiceEffectAnimation,
};
pub(crate) use voice_notifications::{VoiceNotification, VoiceNotificationTypes};

use crate::{
    ButtonContext, CachedMessageEdit, ChannelSelectContext, ErrorSource, GuildLifecycleEvent,
    MentionableSelectContext, MessageUpdate, ModalContext, Result, RoleSelectContext,
    SelectContext, UserSelectContext, VoiceStateTransition, error::adapt_handler, hooks::Reporter,
    interactions::InteractionHandlers,
};

/// Gateway イベントごとに非同期ハンドラーを登録します。
#[derive(Default)]
pub struct Events {
    ready: Vec<Box<dyn Handler<Ready>>>,
    guild_lifecycle: Vec<Box<dyn Handler<GuildLifecycleEvent>>>,
    voice_state_transitions: Vec<Box<dyn Handler<VoiceStateTransition>>>,
    voice_state_capacity: Option<NonZeroUsize>,
    message: Vec<Box<dyn Handler<Message>>>,
    message_update: Vec<Box<dyn Handler<MessageUpdate>>>,
    message_delete: Vec<Box<dyn Handler<MessageDelete>>>,
    message_delete_bulk: Vec<Box<dyn Handler<MessageDeleteBulk>>>,
    cached_messages: CachedMessageHandlers,
    cached_members: CachedMemberHandlers,
    reactions: ReactionHandlers,
    activity: ActivityHandlers,
    gateway: GatewayHandlers,
    voice_notifications: VoiceNotificationHandlers,
    pub(crate) interaction_handlers: InteractionHandlers,
    ui_session_lifetime: Option<ui_sessions::UiSessionLifetime>,
}

impl std::fmt::Debug for Events {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Events")
            .field("ready_handlers", &self.ready.len())
            .field("guild_lifecycle_handlers", &self.guild_lifecycle.len())
            .field("voice_state_handlers", &self.voice_state_transitions.len())
            .field("message_handlers", &self.message.len())
            .field("message_update_handlers", &self.message_update.len())
            .field("message_delete_handlers", &self.message_delete.len())
            .field(
                "message_delete_bulk_handlers",
                &self.message_delete_bulk.len(),
            )
            .field("reaction_handlers", &self.reactions)
            .field("activity_handlers", &self.activity)
            .field("gateway_handlers", &self.gateway)
            .field("voice_notification_handlers", &self.voice_notifications)
            .field("cached_message_types", &self.cached_message_types())
            .field("interaction_handlers", &self.interaction_handlers)
            .finish()
    }
}

impl Events {
    /// 空のイベントハンドラー一覧を作ります。
    pub fn new() -> Self {
        Self::default()
    }

    /// 新しい Gateway セッションが準備できたときに呼ばれる関数を追加します。
    pub fn on_ready<E>(
        &mut self,
        handler: impl AsyncFn(&Ready) -> std::result::Result<(), E> + Send + Sync + 'static,
    ) where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.ready
            .push(Box::new(adapt_handler!(handler, event: &Ready)));
    }

    /// Bot のサーバーへの参加・退出と、接続直後の読み込み・一時停止・復旧を区別して受け取ります。
    ///
    /// `GUILDS` Intent が必要です。元の Discord ペイロードも必要なら
    /// [`on_gateway`](Self::on_gateway) を併用できます。
    pub fn on_guild_lifecycle<E>(
        &mut self,
        handler: impl AsyncFn(&GuildLifecycleEvent) -> std::result::Result<(), E>
        + Send
        + Sync
        + 'static,
    ) where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.guild_lifecycle.push(Box::new(
            adapt_handler!(handler, event: &GuildLifecycleEvent),
        ));
    }

    pub(crate) fn has_guild_lifecycle_handlers(&self) -> bool {
        !self.guild_lifecycle.is_empty()
    }

    /// メンバーの音声状態の変更を、直前の状態とあわせて受け取ります。
    ///
    /// `GUILDS` と `GUILD_VOICE_STATES` Intent が必要です。直前の記録がない場合は
    /// [`VoiceStateTransition::before`] が `None` になります。
    pub fn on_voice_state_transition<E>(
        &mut self,
        handler: impl AsyncFn(&VoiceStateTransition) -> std::result::Result<(), E>
        + Send
        + Sync
        + 'static,
    ) where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.voice_state_transitions.push(Box::new(
            adapt_handler!(handler, event: &VoiceStateTransition),
        ));
    }

    /// 直前の音声状態を保持する件数を、シャード単位で指定します。既定は 1,024 件です。
    pub fn set_voice_state_cache_capacity(&mut self, capacity: NonZeroUsize) {
        self.voice_state_capacity = Some(capacity);
    }

    pub(crate) fn voice_state_capacity(&self) -> Option<NonZeroUsize> {
        if self.voice_state_transitions.is_empty() {
            None
        } else {
            self.voice_state_capacity.or(NonZeroUsize::new(1_024))
        }
    }

    /// サーバーで人が送信した新着メッセージを受け取る関数を追加します。
    pub fn on_message<E>(
        &mut self,
        handler: impl AsyncFn(&Message) -> std::result::Result<(), E> + Send + Sync + 'static,
    ) where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.message
            .push(Box::new(adapt_handler!(handler, event: &Message)));
    }

    /// Discord から届いたメッセージの部分更新を受け取る関数を追加します。
    ///
    /// 編集前の情報はなく、本文が変わらない更新でも呼ばれます。
    pub fn on_raw_message_edit<E>(
        &mut self,
        handler: impl AsyncFn(&MessageUpdate) -> std::result::Result<(), E> + Send + Sync + 'static,
    ) where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.message_update
            .push(Box::new(adapt_handler!(handler, event: &MessageUpdate)));
    }

    /// Discord から届いた単独削除の ID を受け取る関数を追加します。
    pub fn on_raw_message_delete<E>(
        &mut self,
        handler: impl AsyncFn(&MessageDelete) -> std::result::Result<(), E> + Send + Sync + 'static,
    ) where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.message_delete
            .push(Box::new(adapt_handler!(handler, event: &MessageDelete)));
    }

    /// サーバー内の一括削除の ID 一覧を受け取る関数を追加します。
    pub fn on_raw_bulk_message_delete<E>(
        &mut self,
        handler: impl AsyncFn(&MessageDeleteBulk) -> std::result::Result<(), E> + Send + Sync + 'static,
    ) where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.message_delete_bulk
            .push(Box::new(adapt_handler!(handler, event: &MessageDeleteBulk)));
    }

    /// 指定したカスタム ID のボタンを押したときに呼ぶ関数を登録します。
    ///
    /// # エラー
    ///
    /// ID の長さが 1 文字未満か 100 文字超、または登録済みの場合に失敗します。
    pub fn on_button<E>(
        &mut self,
        custom_id: &str,
        handler: impl AsyncFn(&mut ButtonContext<'_>) -> std::result::Result<(), E>
        + Send
        + Sync
        + 'static,
    ) -> Result<()>
    where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.interaction_handlers.register_button(
            custom_id,
            adapt_handler!(handler, ctx: &mut ButtonContext<'_>),
        )
    }

    /// Overflow Menu の操作項目が選ばれたときのハンドラーを登録します。
    ///
    /// `ButtonContext` で選んだ項目の `custom_id` と操作者を参照し、応答できます。
    ///
    /// # エラー
    /// ID が無効、または同じ操作項目 ID を登録済みの場合に失敗します。
    pub fn on_menu_action<E>(
        &mut self,
        custom_id: &str,
        handler: impl AsyncFn(&mut ButtonContext<'_>) -> std::result::Result<(), E>
        + Send
        + Sync
        + 'static,
    ) -> Result<()>
    where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.interaction_handlers.register_menu_action(
            custom_id,
            adapt_handler!(handler, ctx: &mut ButtonContext<'_>),
        )
    }

    /// 指定した ID の文字列 Select Menu が選択されたときに呼ぶ関数を登録します。
    ///
    /// # エラー
    /// ID が無効、または同じ Select Menu ID を登録済みの場合に失敗します。
    pub fn on_select<E>(
        &mut self,
        custom_id: &str,
        handler: impl AsyncFn(&mut SelectContext<'_>) -> std::result::Result<(), E>
        + Send
        + Sync
        + 'static,
    ) -> Result<()>
    where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.interaction_handlers.register_select(
            custom_id,
            adapt_handler!(handler, ctx: &mut SelectContext<'_>),
        )
    }

    /// 指定した ID のユーザー選択を処理する関数を登録します。
    ///
    /// # エラー
    /// ID が無効、または同じユーザー Select ID を登録済みの場合に失敗します。
    pub fn on_user_select<E>(
        &mut self,
        custom_id: &str,
        handler: impl AsyncFn(&mut UserSelectContext<'_>) -> std::result::Result<(), E>
        + Send
        + Sync
        + 'static,
    ) -> Result<()>
    where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.interaction_handlers.register_user_select(
            custom_id,
            adapt_handler!(handler, ctx: &mut UserSelectContext<'_>),
        )
    }

    /// 指定した ID のロール選択を処理する関数を登録します。
    ///
    /// # エラー
    /// ID が無効、または同じロール Select ID を登録済みの場合に失敗します。
    pub fn on_role_select<E>(
        &mut self,
        custom_id: &str,
        handler: impl AsyncFn(&mut RoleSelectContext<'_>) -> std::result::Result<(), E>
        + Send
        + Sync
        + 'static,
    ) -> Result<()>
    where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.interaction_handlers.register_role_select(
            custom_id,
            adapt_handler!(handler, ctx: &mut RoleSelectContext<'_>),
        )
    }

    /// 指定した ID のチャンネル選択を処理する関数を登録します。
    ///
    /// # エラー
    /// ID が無効、または同じチャンネル Select ID を登録済みの場合に失敗します。
    pub fn on_channel_select<E>(
        &mut self,
        custom_id: &str,
        handler: impl AsyncFn(&mut ChannelSelectContext<'_>) -> std::result::Result<(), E>
        + Send
        + Sync
        + 'static,
    ) -> Result<()>
    where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.interaction_handlers.register_channel_select(
            custom_id,
            adapt_handler!(handler, ctx: &mut ChannelSelectContext<'_>),
        )
    }

    /// 指定した ID のメニューでユーザーやロールを選んだときに呼ぶ関数を登録します。
    ///
    /// # エラー
    /// ID が無効、または同じ Mentionable Select ID を登録済みの場合に失敗します。
    pub fn on_mentionable_select<E>(
        &mut self,
        custom_id: &str,
        handler: impl AsyncFn(&mut MentionableSelectContext<'_>) -> std::result::Result<(), E>
        + Send
        + Sync
        + 'static,
    ) -> Result<()>
    where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.interaction_handlers.register_mentionable_select(
            custom_id,
            adapt_handler!(handler, ctx: &mut MentionableSelectContext<'_>),
        )
    }

    /// 指定した ID の Modal が送信されたときに呼ぶ関数を登録します。
    ///
    /// # エラー
    /// ID が無効、または同じ Modal ID を登録済みの場合に失敗します。
    pub fn on_modal<E>(
        &mut self,
        custom_id: &str,
        handler: impl AsyncFn(&mut ModalContext<'_>) -> std::result::Result<(), E>
        + Send
        + Sync
        + 'static,
    ) -> Result<()>
    where
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.interaction_handlers.register_modal(
            custom_id,
            adapt_handler!(handler, ctx: &mut ModalContext<'_>),
        )
    }

    pub(crate) fn has_message_handlers(&self) -> bool {
        !self.message.is_empty()
    }

    pub(crate) fn message_lifecycle_types(&self) -> EventTypeFlags {
        let mut types = EventTypeFlags::empty();
        types.set(
            EventTypeFlags::MESSAGE_UPDATE,
            !self.message_update.is_empty(),
        );
        types.set(
            EventTypeFlags::MESSAGE_DELETE,
            !self.message_delete.is_empty(),
        );
        types.set(
            EventTypeFlags::MESSAGE_DELETE_BULK,
            !self.message_delete_bulk.is_empty(),
        );
        types
    }

    pub(crate) fn cached_message_types(&self) -> EventTypeFlags {
        self.cached_messages.types()
    }

    pub(crate) async fn cached_message_edit(&self, event: &CachedMessageEdit, reporter: &Reporter) {
        self.cached_messages.edit(event, reporter).await;
    }

    pub(crate) async fn cached_message_delete(&self, event: &Message, reporter: &Reporter) {
        self.cached_messages.delete(event, reporter).await;
    }

    pub(crate) async fn cached_bulk_message_delete(
        &self,
        event: &[Arc<Message>],
        reporter: &Reporter,
    ) {
        self.cached_messages.bulk_delete(event, reporter).await;
    }

    pub(crate) fn reaction_types(&self) -> EventTypeFlags {
        self.reactions.types()
    }

    pub(crate) async fn reaction(&self, event: &ReactionEvent, reporter: &Reporter) {
        self.reactions.dispatch(event, reporter).await;
    }

    pub(crate) fn activity_types(&self) -> EventTypeFlags {
        self.activity.types()
    }

    pub(crate) async fn activity(&self, event: &ActivityEvent, reporter: &Reporter) {
        self.activity.dispatch(event, reporter).await;
    }

    pub(crate) fn gateway_types(&self, intents: Intents) -> Result<EventTypeFlags> {
        self.gateway.types(intents)
    }

    pub(crate) fn gateway_event_name(&self, event: &Event) -> Option<&'static str> {
        self.gateway.event_name(event)
    }

    pub(crate) async fn gateway(&self, event: &Event, reporter: &Reporter) {
        self.gateway.dispatch(event, reporter).await;
    }

    pub(crate) fn voice_notification_types(
        &self,
        intents: Intents,
    ) -> Result<VoiceNotificationTypes> {
        self.voice_notifications.types(intents)
    }

    pub(crate) async fn voice_notification(&self, event: &VoiceNotification, reporter: &Reporter) {
        self.voice_notifications.dispatch(event, reporter).await;
    }

    pub(crate) async fn message_update(&self, event: &MessageUpdate, reporter: &Reporter) {
        dispatch(&self.message_update, event, "MESSAGE_UPDATE", reporter).await;
    }

    pub(crate) async fn message_delete(&self, event: &MessageDelete, reporter: &Reporter) {
        dispatch(&self.message_delete, event, "MESSAGE_DELETE", reporter).await;
    }

    pub(crate) async fn message_delete_bulk(&self, event: &MessageDeleteBulk, reporter: &Reporter) {
        dispatch(
            &self.message_delete_bulk,
            event,
            "MESSAGE_DELETE_BULK",
            reporter,
        )
        .await;
    }

    pub(crate) async fn ready(&self, event: &Ready, reporter: &Reporter) {
        dispatch(&self.ready, event, "READY", reporter).await;
    }

    pub(crate) async fn guild_lifecycle(&self, event: &GuildLifecycleEvent, reporter: &Reporter) {
        dispatch(&self.guild_lifecycle, event, "GUILD_LIFECYCLE", reporter).await;
    }

    pub(crate) async fn voice_state_transition(
        &self,
        event: &VoiceStateTransition,
        reporter: &Reporter,
    ) {
        dispatch(
            &self.voice_state_transitions,
            event,
            "VOICE_STATE_UPDATE",
            reporter,
        )
        .await;
    }

    pub(crate) async fn message(&self, event: &Message, reporter: &Reporter) {
        dispatch(&self.message, event, "MESSAGE_CREATE", reporter).await;
    }
}

async fn dispatch<T: ?Sized>(
    handlers: &[Box<dyn Handler<T>>],
    event: &T,
    event_name: &str,
    reporter: &Reporter,
) {
    for handler in handlers {
        if let Err(error) = handler.call(event).await {
            reporter.report(ErrorSource::Event, Some(event_name), &error);
        }
    }
}

trait Handler<T: ?Sized>: Send + Sync {
    fn call<'a>(&'a self, event: &'a T) -> Pin<Box<dyn Future<Output = Result<()>> + 'a>>;
}

impl<T: ?Sized, F> Handler<T> for F
where
    F: AsyncFn(&T) -> Result<()> + Send + Sync,
{
    fn call<'a>(&'a self, event: &'a T) -> Pin<Box<dyn Future<Output = Result<()>> + 'a>> {
        Box::pin(self(event))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::{Handler, dispatch};
    use crate::hooks::Reporter;

    #[tokio::test]
    async fn keeps_registration_order_after_a_handler_error() {
        let observed = Arc::new(Mutex::new(Vec::new()));
        let first = Arc::clone(&observed);
        let second = Arc::clone(&observed);
        let handlers: Vec<Box<dyn Handler<i32>>> = vec![
            Box::new(async move |value: &i32| {
                first.lock().unwrap().push(*value);
                Err(crate::Error::msg("最初のイベントハンドラーのエラー"))
            }),
            Box::new(async move |value: &i32| {
                second.lock().unwrap().push(*value + 1);
                Ok(())
            }),
        ];
        dispatch(&handlers, &10, "TEST", &Reporter::default()).await;
        assert_eq!(*observed.lock().unwrap(), vec![10, 11]);
    }
}
