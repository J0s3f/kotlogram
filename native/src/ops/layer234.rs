//! Layer-234 additions: forum topic listing, bot invitations, transcription models and the
//! per-chat AI compose style.
//!
//! grammers has no helper for any of these, so every operation builds the layer's request itself,
//! like `widgets.rs` and `users.rs` do. Request builders and projections are pure functions so the
//! unit tests in [`super::layer234_tests`] can pin them without a session.

use grammers_client::tl;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::Handler;
use crate::client::{resolve_peer, NativeClient};
use crate::error::{invocation_error, json_string, parse_payload};
use crate::payload::PeerTarget;

/// The most topics one `messages.getForumTopics` page may ask for.
const MAX_TOPICS_PER_PAGE: i32 = 100;

/// Payload of `getForumTopics`: the forum and how to page and filter its topics.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetForumTopicsPayload {
    pub(crate) peer: PeerTarget,
    /// Only topics whose title contains this text.
    pub(crate) query: Option<String>,
    /// Only topics using this custom emoji as their icon (layer 234).
    pub(crate) icon_emoji_id: Option<i64>,
    /// `true` for closed topics only, `false` for open ones only (layer 234); `None` for both.
    pub(crate) closed: Option<bool>,
    /// Epoch milliseconds of the last topic of the previous page, zero for the first page.
    #[serde(default)]
    pub(crate) offset_date: i64,
    #[serde(default)]
    pub(crate) offset_id: i32,
    #[serde(default)]
    pub(crate) offset_topic: i32,
    #[serde(default = "default_limit")]
    pub(crate) limit: i32,
}

fn default_limit() -> i32 {
    50
}

/// Payload of `inviteUsersToBot`: the bot and the users it is invited to talk to.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InviteUsersToBotPayload {
    pub(crate) bot: PeerTarget,
    pub(crate) users: Vec<PeerTarget>,
}

/// Payload of `getTranscriptionModels`: the version of the list the caller holds, zero for none.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetTranscriptionModelsPayload {
    #[serde(default)]
    pub(crate) version: i32,
}

/// The AI compose style applied to what is written in a chat.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AiStyleSpec {
    #[serde(default)]
    pub(crate) emojify: bool,
    #[serde(default)]
    pub(crate) proofread: bool,
    /// Translate into this language code.
    pub(crate) to_lang: Option<String>,
}

/// Payload of `setChatAiStyle`: the chat and its style, or none to clear the style.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetChatAiStylePayload {
    pub(crate) peer: PeerTarget,
    pub(crate) style: Option<AiStyleSpec>,
}

/// One forum topic.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ForumTopicDto {
    pub(crate) id: i32,
    pub(crate) title: String,
    /// Epoch milliseconds the topic was created.
    pub(crate) date: i64,
    pub(crate) icon_color: i32,
    pub(crate) icon_emoji_id: Option<i64>,
    pub(crate) top_message_id: i32,
    pub(crate) read_inbox_max_id: i32,
    pub(crate) read_outbox_max_id: i32,
    pub(crate) unread_count: i32,
    pub(crate) unread_mentions_count: i32,
    pub(crate) unread_reactions_count: i32,
    pub(crate) unread_poll_votes_count: i32,
    pub(crate) mine: bool,
    pub(crate) closed: bool,
    pub(crate) pinned: bool,
    pub(crate) short: bool,
    pub(crate) hidden: bool,
    pub(crate) title_missing: bool,
}

/// A page of forum topics.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ForumTopicsDto {
    /// How many topics match, across all pages.
    pub(crate) count: i32,
    pub(crate) order_by_create_date: bool,
    /// Custom emoji ids Telegram suggests as topic icons (layer 234).
    pub(crate) top_icons: Vec<i64>,
    pub(crate) topics: Vec<ForumTopicDto>,
}

/// A speech-to-text model Telegram offers.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TranscriptionModelDto {
    pub(crate) version: i32,
    pub(crate) languages: Vec<String>,
    pub(crate) document_id: Option<i64>,
}

#[cfg_attr(not(test), allow(dead_code))]
/// Operation names routed by this module.
pub(crate) const OPERATIONS: &[&str] = &[
    "getForumTopics",
    "inviteUsersToBot",
    "getTranscriptionModels",
    "setChatAiStyle",
];

/// Routes [operation] to its handler, or returns `None` when the name is not this module's.
pub(crate) fn route(operation: &str) -> Option<Handler> {
    Some(match operation {
        "getForumTopics" => get_forum_topics,
        "inviteUsersToBot" => invite_users_to_bot,
        "getTranscriptionModels" => get_transcription_models,
        "setChatAiStyle" => set_chat_ai_style,
        _ => return None,
    })
}

/// Epoch seconds (the layer's) to epoch milliseconds.
fn millis(seconds: i32) -> i64 {
    i64::from(seconds) * 1000
}

/// Epoch milliseconds back to the layer's seconds, refusing a value that does not fit.
fn seconds(milliseconds: i64) -> Result<i32, String> {
    i32::try_from(milliseconds / 1000)
        .map_err(|_| format!("offsetDate is out of range: {milliseconds}"))
}

/// Builds `messages.getForumTopics`, validating the page size before any request is made.
pub(crate) fn forum_topics_request(
    peer: tl::enums::InputPeer,
    data: &GetForumTopicsPayload,
) -> Result<tl::functions::messages::GetForumTopics, String> {
    if !(1..=MAX_TOPICS_PER_PAGE).contains(&data.limit) {
        return Err(format!(
            "limit must be between 1 and {MAX_TOPICS_PER_PAGE}, got {}",
            data.limit
        ));
    }
    Ok(tl::functions::messages::GetForumTopics {
        peer,
        q: data.query.clone().filter(|query| !query.is_empty()),
        icon_emoji_id: data.icon_emoji_id,
        closed: data.closed,
        offset_date: seconds(data.offset_date)?,
        offset_id: data.offset_id,
        offset_topic: data.offset_topic,
        limit: data.limit,
    })
}

/// Builds `messages.inviteUsersToBot`, which needs at least one user to invite.
pub(crate) fn invite_users_to_bot_request(
    bot: tl::enums::InputUser,
    users: Vec<tl::enums::InputUser>,
) -> Result<tl::functions::messages::InviteUsersToBot, String> {
    if users.is_empty() {
        return Err("at least one user is required".to_owned());
    }
    Ok(tl::functions::messages::InviteUsersToBot { bot, users })
}

/// Builds the layer's compose style; an empty spec is a style that changes nothing.
pub(crate) fn ai_style(spec: &AiStyleSpec) -> tl::enums::InputAiComposeStyle {
    tl::enums::InputAiComposeStyle::Style(tl::types::InputAiComposeStyle {
        emojify: spec.emojify,
        proofread: spec.proofread,
        tone: None,
        to_lang: spec.to_lang.clone().filter(|lang| !lang.is_empty()),
    })
}

pub(crate) fn set_chat_style_request(
    peer: tl::enums::InputPeer,
    data: &SetChatAiStylePayload,
) -> tl::functions::aicompose::SetChatStyle {
    tl::functions::aicompose::SetChatStyle {
        peer,
        style: data.style.as_ref().map(ai_style),
    }
}

/// Projects a forum topic; a deleted topic carries nothing to show and is dropped.
pub(crate) fn forum_topic_dto(topic: &tl::enums::ForumTopic) -> Option<ForumTopicDto> {
    let tl::enums::ForumTopic::Topic(topic) = topic else {
        return None;
    };
    Some(ForumTopicDto {
        id: topic.id,
        title: topic.title.clone(),
        date: millis(topic.date),
        icon_color: topic.icon_color,
        icon_emoji_id: topic.icon_emoji_id,
        top_message_id: topic.top_message,
        read_inbox_max_id: topic.read_inbox_max_id,
        read_outbox_max_id: topic.read_outbox_max_id,
        unread_count: topic.unread_count,
        unread_mentions_count: topic.unread_mentions_count,
        unread_reactions_count: topic.unread_reactions_count,
        unread_poll_votes_count: topic.unread_poll_votes_count,
        mine: topic.my,
        closed: topic.closed,
        pinned: topic.pinned,
        short: topic.short,
        hidden: topic.hidden,
        title_missing: topic.title_missing,
    })
}

pub(crate) fn forum_topics_dto(topics: &tl::enums::messages::ForumTopics) -> ForumTopicsDto {
    let tl::enums::messages::ForumTopics::Topics(page) = topics;
    ForumTopicsDto {
        count: page.count,
        order_by_create_date: page.order_by_create_date,
        top_icons: page.top_icons.clone().unwrap_or_default(),
        topics: page.topics.iter().filter_map(forum_topic_dto).collect(),
    }
}

pub(crate) fn transcription_model_dto(model: &tl::enums::TranscriptionModel) -> TranscriptionModelDto {
    let tl::enums::TranscriptionModel::Model(model) = model;
    TranscriptionModelDto {
        version: model.version,
        languages: model.languages.clone(),
        document_id: match &model.document {
            tl::enums::Document::Document(document) => Some(document.id),
            tl::enums::Document::Empty(_) => None,
        },
    }
}

fn get_forum_topics(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: GetForumTopicsPayload = parse_payload(payload)?;
    let peer = native.runtime.block_on(resolve_peer(native, &data.peer))?;
    let request = forum_topics_request(peer.into(), &data)?;
    let page = native
        .runtime
        .block_on(native.client.invoke(&request))
        .map_err(invocation_error)?;
    json_string(forum_topics_dto(&page))
}

fn invite_users_to_bot(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: InviteUsersToBotPayload = parse_payload(payload)?;
    let bot = native.runtime.block_on(resolve_peer(native, &data.bot))?;
    let mut users = Vec::with_capacity(data.users.len());
    for target in &data.users {
        users.push(tl::enums::InputUser::from(
            native.runtime.block_on(resolve_peer(native, target))?,
        ));
    }
    let request = invite_users_to_bot_request(bot.into(), users)?;
    native
        .runtime
        .block_on(native.client.invoke(&request))
        .map_err(invocation_error)?;
    json_string(json!({ "ok": true }))
}

fn get_transcription_models(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: GetTranscriptionModelsPayload = parse_payload(payload)?;
    let models = native
        .runtime
        .block_on(
            native
                .client
                .invoke(&tl::functions::messages::GetTranscriptionModels {
                    version: data.version,
                }),
        )
        .map_err(invocation_error)?;
    json_string(models.iter().map(transcription_model_dto).collect::<Vec<_>>())
}

fn set_chat_ai_style(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: SetChatAiStylePayload = parse_payload(payload)?;
    let peer = native.runtime.block_on(resolve_peer(native, &data.peer))?;
    native
        .runtime
        .block_on(native.client.invoke(&set_chat_style_request(peer.into(), &data)))
        .map_err(invocation_error)?;
    json_string(json!({ "ok": true }))
}
