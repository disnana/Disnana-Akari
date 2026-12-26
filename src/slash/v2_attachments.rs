use std::time::Instant;

use twilight_http::{
    Client,
    request::{Request, attachment::AttachmentManager},
    response::marker::EmptyBody,
    routing::Route,
};
use twilight_model::{
    application::interaction::Interaction,
    channel::{
        Attachment,
        message::{AllowedMentions, MessageFlags},
    },
    http::{attachment::Attachment as Upload, interaction::InteractionResponseType},
    id::{Id, marker::AttachmentMarker},
};

use crate::{Error, Result, ui::ComponentsV2};

use super::{
    InitialResponder, InitialResponse, file_response::FileCallback, initial_response,
    v2_update_response,
};

#[cfg(test)]
#[path = "v2_attachment_tests.rs"]
mod tests;

impl InitialResponder<'_> {
    pub(crate) async fn v2_reply(self, message: &ComponentsV2, ephemeral: bool) -> Result<()> {
        message.validate_attachment_sizes(self.interaction.attachment_size_limit)?;
        message.validate_attachment_references(&[])?;
        let mut flags = MessageFlags::IS_COMPONENTS_V2;
        flags.set(MessageFlags::EPHEMERAL, ephemeral);
        if message.has_modern_components() {
            return self
                .send_modern(
                    message,
                    InteractionResponseType::ChannelMessageWithSource,
                    flags,
                    &[],
                )
                .await;
        }
        if message.attachments.is_empty() {
            return self
                .send(&initial_response(InitialResponse::V2(message), ephemeral))
                .await;
        }
        self.send_v2_files(
            message,
            InteractionResponseType::ChannelMessageWithSource,
            flags,
            &[],
        )
        .await
    }

    pub(crate) async fn v2_update(self, message: &ComponentsV2) -> Result<()> {
        message.validate_attachment_sizes(self.interaction.attachment_size_limit)?;
        let retained = self
            .interaction
            .message
            .as_ref()
            .map_or(&[][..], |source| source.attachments.as_slice());
        message.validate_attachment_references(retained)?;
        if message.has_modern_components() {
            return self
                .send_modern(
                    message,
                    InteractionResponseType::UpdateMessage,
                    MessageFlags::IS_COMPONENTS_V2,
                    retained,
                )
                .await;
        }
        if message.attachments.is_empty() {
            return self.send(&v2_update_response(message)).await;
        }
        self.send_v2_files(
            message,
            InteractionResponseType::UpdateMessage,
            MessageFlags::IS_COMPONENTS_V2,
            retained,
        )
        .await
    }

    async fn send_modern(
        self,
        message: &ComponentsV2,
        kind: InteractionResponseType,
        flags: MessageFlags,
        retained: &[Attachment],
    ) -> Result<()> {
        let started_at = self.info.measures_timing().then(Instant::now);
        let request = modern_v2_request(
            &Route::InteractionCallback {
                interaction_id: self.interaction.id.get(),
                interaction_token: &self.interaction.token,
                with_response: false,
            },
            message,
            Some(flags),
            retained,
            Some(kind),
            None,
        )?;
        let response = self.http.request::<EmptyBody>(request).await;
        self.report_response(kind, started_at, response)
    }

    async fn send_v2_files(
        self,
        message: &ComponentsV2,
        kind: InteractionResponseType,
        flags: MessageFlags,
        retained: &[Attachment],
    ) -> Result<()> {
        let retained_ids = retained_ids(&message.attachments, retained)?;
        self.send_file_callback(
            FileCallback::V2 {
                kind,
                components: &message.components,
                flags,
            },
            &message.attachments,
            retained_ids,
        )
        .await
    }
}

pub(crate) async fn edit_v2_response(
    http: &Client,
    interaction: &Interaction,
    message: &ComponentsV2,
    retained: Option<&[Attachment]>,
) -> Result<()> {
    message.validate_attachment_sizes(interaction.attachment_size_limit)?;
    if let Some(retained) = retained {
        message.validate_attachment_references(retained)?;
    }
    if message.has_modern_components() {
        let request = modern_v2_request(
            &Route::UpdateInteractionOriginal {
                application_id: interaction.application_id.get(),
                interaction_token: &interaction.token,
            },
            message,
            Some(MessageFlags::IS_COMPONENTS_V2),
            retained.unwrap_or_default(),
            None,
            None,
        )?;
        http.request::<twilight_model::channel::Message>(request)
            .await?;
        return Ok(());
    }
    let mentions = AllowedMentions::default();
    let client = http.interaction(interaction.application_id);
    let mut request = client
        .update_response(&interaction.token)
        .flags(MessageFlags::IS_COMPONENTS_V2)
        .components(Some(&message.components))
        .allowed_mentions(Some(&mentions));
    let existing_ids;
    if !message.attachments.is_empty() {
        existing_ids = retained_ids(&message.attachments, retained.unwrap_or_default())?;
        request = request
            .attachments(&message.attachments)
            .keep_attachment_ids(&existing_ids);
    }
    request.await?;
    Ok(())
}

pub(crate) fn modern_v2_request(
    route: &Route<'_>,
    message: &ComponentsV2,
    flags: Option<MessageFlags>,
    retained: &[Attachment],
    callback: Option<InteractionResponseType>,
    reply: Option<&twilight_model::channel::message::MessageReference>,
) -> Result<Request> {
    let ids = if message.attachments.is_empty() {
        Vec::new()
    } else {
        retained_ids(&message.attachments, retained)?
    };
    let files = AttachmentManager::new()
        .set_files(message.attachments.iter().collect())
        .set_ids(ids);
    let mut data = serde_json::Map::new();
    data.insert(
        "components".into(),
        serde_json::json!(message.wire_components()?),
    );
    data.insert(
        "allowed_mentions".into(),
        serde_json::json!(AllowedMentions::default()),
    );
    if let Some(flags) = flags {
        data.insert("flags".into(), serde_json::json!(flags));
    }
    if let Some(reply) = reply {
        data.insert("message_reference".into(), serde_json::json!(reply));
    }
    if !files.is_empty() {
        data.insert(
            "attachments".into(),
            serde_json::json!(files.get_partial_attachments()),
        );
    }
    let body = match callback {
        Some(kind) => serde_json::json!({"type":kind,"data":data}),
        None => serde_json::Value::Object(data),
    };
    let request = Request::builder(route)
        .use_authorization_token(matches!(route, Route::CreateMessage { .. }));
    Ok(if files.is_empty() {
        request.json(&body)
    } else {
        let bytes = serde_json::to_vec(&body).map_err(Error::handler)?;
        request.form(files.build_form(&bytes))
    }
    .build()?)
}

pub(super) fn retained_ids(
    uploads: &[Upload],
    retained: &[Attachment],
) -> Result<Vec<Id<AttachmentMarker>>> {
    if retained.iter().any(|existing| {
        uploads
            .iter()
            .any(|new| new.filename == existing.filename || new.id == existing.id.get())
    }) {
        return Err(Error::InvalidUi(
            "新しい添付ファイルの名前と ID は、保持する添付ファイルと重複できません。",
        ));
    }
    Ok(retained.iter().map(|attachment| attachment.id).collect())
}
