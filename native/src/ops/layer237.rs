//! Additions of layers 235 to 237: the channel feed and the "For You" feed, spam corrections, the
//! channel news flag, bot settings and profile widgets. See `docs/layer-237-facade.md`.
//!
//! grammers has no helper for any of these, so every operation builds the layer's request itself,
//! like `layer234.rs` does. Request builders and projections are pure functions so the unit tests
//! in [`super::layer237_tests`] can pin them without a session.

use grammers_client::peer::User as ClientUser;
use grammers_client::tl;
use grammers_session::types::{PeerKind, PeerRef};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::widgets::public_data_dto;
use super::Handler;
use crate::client::{resolve_peer, NativeClient};
use crate::dto::chatlists::peers_dto;
use crate::dto::files::decode_base64;
use crate::dto::peer::PeerDto;
use crate::dto::update::{feed_position_dto, peer_parts, FeedPositionDto};
use crate::dto::user::user_dto;
use crate::error::{invocation_error, json_string, parse_payload};
use crate::payload::PeerTarget;

/// The most rows one feed page may ask for.
const MAX_FEED_PAGE: i32 = 100;

fn default_limit() -> i32 {
    50
}

// ---- payloads -------------------------------------------------------------------------------

/// A place in the feed: the date, chat and id of a post. [Self::date] is epoch milliseconds and
/// [Self::peer_id] the bare id of the `user`, `chat` or `channel` [Self::peer_kind] names.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FeedPositionPayload {
    pub(crate) date: i64,
    pub(crate) peer_id: i64,
    pub(crate) peer_kind: String,
    pub(crate) message_id: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetFeedPayload {
    /// The dialog filter whose channels make up the feed, zero for all chats.
    #[serde(default)]
    pub(crate) filter_id: i32,
    /// Where to continue from; absent for the start of the feed.
    pub(crate) offset: Option<FeedPositionPayload>,
    /// Start at the newest post the account has read instead of at [Self::offset].
    #[serde(default)]
    pub(crate) from_read_position: bool,
    #[serde(default)]
    pub(crate) add_offset: i32,
    #[serde(default = "default_limit")]
    pub(crate) limit: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReadFeedPayload {
    #[serde(default)]
    pub(crate) filter_id: i32,
    pub(crate) position: FeedPositionPayload,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetForYouFeedPayload {
    pub(crate) query: Option<String>,
    #[serde(default)]
    pub(crate) refresh: bool,
    #[serde(default = "default_limit")]
    pub(crate) limit: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RateFeedPostPayload {
    pub(crate) peer: PeerTarget,
    pub(crate) message_id: i32,
    /// `true` to like the post, `false` to dislike it.
    pub(crate) like: bool,
}

/// Payload of the operations that take one switch.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EnabledPayload {
    pub(crate) enabled: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetForYouLanguagesPayload {
    pub(crate) translate_to: Option<String>,
    pub(crate) do_not_translate: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetFeedInterestCategoriesPayload {
    pub(crate) category_ids: Vec<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetFeedHiddenChannelsPayload {
    pub(crate) query: Option<String>,
    /// `nextOffset` of the previous page, empty for the first one.
    #[serde(default)]
    pub(crate) offset: String,
    #[serde(default = "default_limit")]
    pub(crate) limit: i32,
}

/// Payload of the operations that flip one switch of a channel.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChannelEnabledPayload {
    pub(crate) channel: PeerTarget,
    pub(crate) enabled: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportNotSpamPayload {
    pub(crate) peer: PeerTarget,
}

/// The bot settings to change; every absent field is left as it is.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BotSettingsSpec {
    pub(crate) inline_mode: Option<bool>,
    pub(crate) inline_placeholder: Option<String>,
    pub(crate) inline_geo: Option<bool>,
    pub(crate) inline_feedback: Option<i32>,
    pub(crate) no_chats: Option<bool>,
    pub(crate) chat_history: Option<bool>,
    pub(crate) business: Option<bool>,
    pub(crate) can_manage_bots: Option<bool>,
    pub(crate) guest_chat: Option<bool>,
    pub(crate) guard: Option<bool>,
    pub(crate) forum_view: Option<bool>,
    pub(crate) forum_can_manage_topics: Option<bool>,
    pub(crate) forum_sidebar: Option<bool>,
    pub(crate) bot_to_bot_communication: Option<bool>,
    pub(crate) callback_mode: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetBotSettingsPayload {
    /// The bot to change; absent when the logged-in account is the bot.
    pub(crate) bot: Option<PeerTarget>,
    pub(crate) settings: BotSettingsSpec,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EditProfileWidgetDataPayload {
    pub(crate) public_data: String,
    pub(crate) cache_time_seconds: Option<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EditProfileWidgetChatDataPayload {
    pub(crate) user: PeerTarget,
    pub(crate) chat_data: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetProfileWidgetPublicDataPayload {
    pub(crate) bot: PeerTarget,
    /// The hash of the copy the caller holds; zero asks for the data unconditionally.
    #[serde(default)]
    pub(crate) hash: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetProfileWidgetQueryAnswerPayload {
    pub(crate) bot: PeerTarget,
    /// The query data, base64 because JSON has no byte string.
    pub(crate) data_base64: String,
    #[serde(default)]
    pub(crate) with_wallet: bool,
}

// ---- results --------------------------------------------------------------------------------

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FeedSettingsDto {
    pub(crate) exclude_archive: bool,
    pub(crate) open_added: bool,
    pub(crate) expanded_view: bool,
    pub(crate) filter_ids: Vec<i32>,
    pub(crate) for_you_translate_to: Option<String>,
    pub(crate) for_you_do_not_translate: Vec<String>,
}

/// A post of a feed.
///
/// grammers can only build its message type from peers it fetched itself, so a post carries what a
/// feed shows and the ids that fetch the full message.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FeedPostDto {
    /// The chat of the post, `None` when the answer did not describe it.
    pub(crate) peer: Option<PeerDto>,
    pub(crate) peer_id: i64,
    pub(crate) peer_kind: &'static str,
    pub(crate) message_id: i32,
    /// Epoch milliseconds.
    pub(crate) date: i64,
    pub(crate) text: String,
    pub(crate) has_media: bool,
    pub(crate) grouped_id: Option<i64>,
    pub(crate) view_count: Option<i32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FeedPageDto {
    pub(crate) settings: FeedSettingsDto,
    pub(crate) max_position: Option<FeedPositionDto>,
    pub(crate) min_position: Option<FeedPositionDto>,
    pub(crate) read_max_position: Option<FeedPositionDto>,
    pub(crate) posts: Vec<FeedPostDto>,
}

/// One entry of the "For You" feed: `post`, `album` or `interestCategories`, the last of which asks
/// the client to show the category picker and has no posts.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ForYouItemDto {
    pub(crate) kind: &'static str,
    pub(crate) posts: Vec<FeedPostDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ForYouFeedDto {
    pub(crate) recommendation_id: Option<i64>,
    pub(crate) items: Vec<ForYouItemDto>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InterestCategoryDto {
    pub(crate) id: i32,
    pub(crate) title: String,
    pub(crate) emoji: Option<String>,
    pub(crate) emoji_document_id: Option<i64>,
    pub(crate) selected: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HiddenChannelDto {
    pub(crate) peer: PeerDto,
    /// Epoch milliseconds.
    pub(crate) hidden_at: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HiddenChannelsDto {
    pub(crate) count: i32,
    /// Pass as `offset` to read the next page; empty on the last one.
    pub(crate) next_offset: String,
    pub(crate) channels: Vec<HiddenChannelDto>,
}

// ---- routing --------------------------------------------------------------------------------

#[cfg_attr(not(test), allow(dead_code))]
/// Operation names routed by this module.
pub(crate) const OPERATIONS: &[&str] = &[
    "getFeed",
    "readFeed",
    "getForYouFeed",
    "rateFeedPost",
    "getFeedSettings",
    "setFeedSelectedTab",
    "setFeedExpandedView",
    "setForYouLanguages",
    "getFeedInterestCategories",
    "setFeedInterestCategories",
    "getFeedHiddenChannels",
    "setFeedChannelHidden",
    "reportNotSpam",
    "editChannelNews",
    "setBotSettings",
    "editProfileWidgetData",
    "editProfileWidgetChatData",
    "getProfileWidgetPublicData",
    "getProfileWidgetQueryAnswer",
];

/// Routes [operation] to its handler, or returns `None` when the name is not this module's.
pub(crate) fn route(operation: &str) -> Option<Handler> {
    Some(match operation {
        "getFeed" => get_feed,
        "readFeed" => read_feed,
        "getForYouFeed" => get_for_you_feed,
        "rateFeedPost" => rate_feed_post,
        "getFeedSettings" => get_feed_settings,
        "setFeedSelectedTab" => set_feed_selected_tab,
        "setFeedExpandedView" => set_feed_expanded_view,
        "setForYouLanguages" => set_for_you_languages,
        "getFeedInterestCategories" => get_feed_interest_categories,
        "setFeedInterestCategories" => set_feed_interest_categories,
        "getFeedHiddenChannels" => get_feed_hidden_channels,
        "setFeedChannelHidden" => set_feed_channel_hidden,
        "reportNotSpam" => report_not_spam,
        "editChannelNews" => edit_channel_news,
        "setBotSettings" => set_bot_settings,
        "editProfileWidgetData" => edit_profile_widget_data,
        "editProfileWidgetChatData" => edit_profile_widget_chat_data,
        "getProfileWidgetPublicData" => get_profile_widget_public_data,
        "getProfileWidgetQueryAnswer" => get_profile_widget_query_answer,
        _ => return None,
    })
}

// ---- request builders -----------------------------------------------------------------------

fn page_size(limit: i32) -> Result<i32, String> {
    if (1..=MAX_FEED_PAGE).contains(&limit) {
        Ok(limit)
    } else {
        Err(format!(
            "limit must be between 1 and {MAX_FEED_PAGE}, got {limit}"
        ))
    }
}

fn non_empty(text: &Option<String>) -> Option<String> {
    text.clone().filter(|text| !text.is_empty())
}

/// Builds the layer's feed position, refusing a date or a peer kind the layer has no form for.
pub(crate) fn feed_position(
    position: &FeedPositionPayload,
) -> Result<tl::enums::FeedPosition, String> {
    let id = position.peer_id;
    Ok(tl::enums::FeedPosition::Position(tl::types::FeedPosition {
        date: i32::try_from(position.date / 1000)
            .map_err(|_| format!("date is out of range: {}", position.date))?,
        peer: match position.peer_kind.as_str() {
            "user" => tl::enums::Peer::User(tl::types::PeerUser { user_id: id }),
            "chat" => tl::enums::Peer::Chat(tl::types::PeerChat { chat_id: id }),
            "channel" => tl::enums::Peer::Channel(tl::types::PeerChannel { channel_id: id }),
            other => return Err(format!("unknown peerKind: {other}")),
        },
        id: position.message_id,
    }))
}

pub(crate) fn feed_request(data: &GetFeedPayload) -> Result<tl::functions::feed::GetFeed, String> {
    if data.from_read_position && data.offset.is_some() {
        return Err("offset and fromReadPosition exclude each other".to_owned());
    }
    Ok(tl::functions::feed::GetFeed {
        offset_to_max_read: data.from_read_position,
        filter_id: data.filter_id,
        settings: None,
        offset_position: data.offset.as_ref().map(feed_position).transpose()?,
        add_offset: data.add_offset,
        limit: page_size(data.limit)?,
        max_position: None,
        min_position: None,
        hash: 0,
    })
}

pub(crate) fn read_feed_request(
    data: &ReadFeedPayload,
) -> Result<tl::functions::feed::ReadFeed, String> {
    Ok(tl::functions::feed::ReadFeed {
        filter_id: data.filter_id,
        max_position: feed_position(&data.position)?,
    })
}

pub(crate) fn for_you_request(
    data: &GetForYouFeedPayload,
) -> Result<tl::functions::feed::GetForYou, String> {
    Ok(tl::functions::feed::GetForYou {
        refresh: data.refresh,
        query: non_empty(&data.query),
        limit: page_size(data.limit)?,
    })
}

pub(crate) fn for_you_languages_request(
    data: &SetForYouLanguagesPayload,
) -> tl::functions::feed::SetForYouSettings {
    tl::functions::feed::SetForYouSettings {
        translate_to_lang: non_empty(&data.translate_to),
        do_not_translate_langs: data.do_not_translate.clone(),
    }
}

pub(crate) fn hidden_channels_request(
    data: &GetFeedHiddenChannelsPayload,
) -> Result<tl::functions::feed::GetHiddenChannels, String> {
    Ok(tl::functions::feed::GetHiddenChannels {
        query: non_empty(&data.query),
        offset: data.offset.clone(),
        limit: page_size(data.limit)?,
    })
}

/// Builds `bots.setBotSettings`, which is pointless without at least one setting to change.
pub(crate) fn bot_settings_request(
    bot: Option<tl::enums::InputUser>,
    spec: &BotSettingsSpec,
) -> Result<tl::functions::bots::SetBotSettings, String> {
    let request = tl::functions::bots::SetBotSettings {
        bot: None,
        inline_mode: spec.inline_mode,
        inline_placeholder: spec.inline_placeholder.clone(),
        inline_geo: spec.inline_geo,
        inline_feedback: spec.inline_feedback,
        nochats: spec.no_chats,
        chat_history: spec.chat_history,
        business: spec.business,
        can_manage_bots: spec.can_manage_bots,
        guestchat: spec.guest_chat,
        guard: spec.guard,
        forum_view: spec.forum_view,
        forum_can_manage_topics: spec.forum_can_manage_topics,
        forum_sidebar: spec.forum_sidebar,
        bot_to_bot_communication_mode: spec.bot_to_bot_communication,
        callback_mode: spec.callback_mode.clone(),
    };
    let nothing = tl::functions::bots::SetBotSettings {
        bot: None,
        inline_mode: None,
        inline_placeholder: None,
        inline_geo: None,
        inline_feedback: None,
        nochats: None,
        chat_history: None,
        business: None,
        can_manage_bots: None,
        guestchat: None,
        guard: None,
        forum_view: None,
        forum_can_manage_topics: None,
        forum_sidebar: None,
        bot_to_bot_communication_mode: None,
        callback_mode: None,
    };
    if request == nothing {
        return Err("at least one bot setting is required".to_owned());
    }
    Ok(tl::functions::bots::SetBotSettings { bot, ..request })
}

pub(crate) fn profile_widget_answer_request(
    bot: tl::enums::InputUser,
    data: &GetProfileWidgetQueryAnswerPayload,
) -> Result<tl::functions::bots::GetProfileWidgetQueryAnswer, String> {
    Ok(tl::functions::bots::GetProfileWidgetQueryAnswer {
        bot,
        query_type: tl::enums::WidgetQueryType::Data(tl::types::WidgetQueryTypeData {
            with_wallet: data.with_wallet,
        }),
        data: decode_base64(&data.data_base64)?,
    })
}

// ---- projections ----------------------------------------------------------------------------

fn millis(seconds: i32) -> i64 {
    i64::from(seconds) * 1000
}

pub(crate) fn feed_settings_dto(settings: &tl::enums::FeedSettings) -> FeedSettingsDto {
    let tl::enums::FeedSettings::Settings(settings) = settings;
    FeedSettingsDto {
        exclude_archive: settings.exclude_archive,
        open_added: settings.open_added,
        expanded_view: settings.expanded_view,
        filter_ids: settings.filter_ids.clone(),
        for_you_translate_to: settings.for_you_translate_to_lang.clone(),
        for_you_do_not_translate: settings
            .for_you_do_not_translate_langs
            .clone()
            .unwrap_or_default(),
    }
}

/// Projects a feed message without its chat, which [`posts_dto`] attaches. An empty or a service
/// message has nothing a feed could show and is dropped.
pub(crate) fn feed_post_dto(message: &tl::enums::Message) -> Option<FeedPostDto> {
    let tl::enums::Message::Message(message) = message else {
        return None;
    };
    let (peer_id, peer_kind) = peer_parts(&message.peer_id);
    Some(FeedPostDto {
        peer: None,
        peer_id,
        peer_kind,
        message_id: message.id,
        date: millis(message.date),
        text: message.message.clone(),
        has_media: message.media.is_some(),
        grouped_id: message.grouped_id,
        view_count: message.views,
    })
}

/// Projects feed messages, each with its chat resolved against the same answer.
fn posts_dto(
    native: &NativeClient,
    messages: &[tl::enums::Message],
    chats: &[tl::enums::Chat],
    users: &[tl::enums::User],
) -> Result<Vec<FeedPostDto>, String> {
    let mut posts = Vec::with_capacity(messages.len());
    for message in messages {
        let Some(mut post) = feed_post_dto(message) else {
            continue;
        };
        if let tl::enums::Message::Message(message) = message {
            post.peer =
                peers_dto(native, std::slice::from_ref(&message.peer_id), chats, users)?.pop();
        }
        posts.push(post);
    }
    Ok(posts)
}

/// The kind of a "For You" item and the messages it shows.
pub(crate) fn for_you_item(item: &tl::enums::FeedItem) -> (&'static str, &[tl::enums::Message]) {
    match item {
        tl::enums::FeedItem::Message(item) => ("post", std::slice::from_ref(&item.message)),
        tl::enums::FeedItem::MessageGroup(item) => ("album", &item.messages),
        tl::enums::FeedItem::InterestCategories => ("interestCategories", &[]),
    }
}

/// Projects the categories, folding the separate selection into each row.
pub(crate) fn interest_categories_dto(
    categories: &tl::enums::feed::InterestCategories,
) -> Vec<InterestCategoryDto> {
    // The request always sends a zero hash, so there is no copy an unchanged answer could mean.
    let tl::enums::feed::InterestCategories::Categories(answer) = categories else {
        return Vec::new();
    };
    answer
        .categories
        .iter()
        .map(|category| {
            let tl::enums::feed::InterestCategory::Category(category) = category;
            InterestCategoryDto {
                id: category.id,
                title: category.title.clone(),
                emoji: category.emoji.clone(),
                emoji_document_id: category.emoji_document_id,
                selected: answer.selected.contains(&category.id),
            }
        })
        .collect()
}

// ---- handlers -------------------------------------------------------------------------------

/// Sends [request] and waits for its answer.
fn invoke<R: tl::RemoteCall>(native: &NativeClient, request: &R) -> Result<R::Return, String> {
    native
        .runtime
        .block_on(native.client.invoke(request))
        .map_err(invocation_error)
}

fn resolve(native: &NativeClient, target: &PeerTarget) -> Result<PeerRef, String> {
    native.runtime.block_on(resolve_peer(native, target))
}

/// The input channel a payload names, refusing any other peer before a request is made.
fn input_channel(
    native: &NativeClient,
    target: &PeerTarget,
) -> Result<tl::enums::InputChannel, String> {
    let peer = resolve(native, target)?;
    if !matches!(peer.id.kind(), PeerKind::Channel) {
        return Err("the peer is not a channel".to_owned());
    }
    Ok(peer.into())
}

/// The input user a payload names, refusing any other peer before a request is made.
fn input_user(native: &NativeClient, target: &PeerTarget) -> Result<tl::enums::InputUser, String> {
    let peer = resolve(native, target)?;
    if !matches!(peer.id.kind(), PeerKind::User) {
        return Err("the peer is not a user or a bot".to_owned());
    }
    Ok(peer.into())
}

fn acknowledge(ok: bool) -> Result<String, String> {
    json_string(json!({ "ok": ok }))
}

fn get_feed(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: GetFeedPayload = parse_payload(payload)?;
    let page = match invoke(native, &feed_request(&data)?)? {
        tl::enums::feed::FeedMessages::Messages(page) => FeedPageDto {
            settings: feed_settings_dto(&page.settings),
            max_position: page.max_position.as_ref().map(feed_position_dto),
            min_position: page.min_position.as_ref().map(feed_position_dto),
            read_max_position: page.read_max_position.as_ref().map(feed_position_dto),
            posts: posts_dto(native, &page.messages, &page.chats, &page.users)?,
        },
        // Not reachable with the zero hash the request sends, and an empty page if it ever is.
        tl::enums::feed::FeedMessages::NotModified(same) => FeedPageDto {
            settings: feed_settings_dto(&same.settings),
            max_position: None,
            min_position: None,
            read_max_position: None,
            posts: Vec::new(),
        },
    };
    json_string(page)
}

fn read_feed(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: ReadFeedPayload = parse_payload(payload)?;
    invoke(native, &read_feed_request(&data)?)?;
    acknowledge(true)
}

fn get_for_you_feed(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: GetForYouFeedPayload = parse_payload(payload)?;
    let tl::enums::feed::ForYouFeed::Feed(feed) = invoke(native, &for_you_request(&data)?)?;
    let mut items = Vec::with_capacity(feed.items.len());
    for item in &feed.items {
        let (kind, messages) = for_you_item(item);
        items.push(ForYouItemDto {
            kind,
            posts: posts_dto(native, messages, &feed.chats, &feed.users)?,
        });
    }
    json_string(ForYouFeedDto {
        recommendation_id: feed.recommendation_id,
        items,
    })
}

fn rate_feed_post(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: RateFeedPostPayload = parse_payload(payload)?;
    let peer: tl::enums::InputPeer = resolve(native, &data.peer)?.into();
    let msg_id = data.message_id;
    acknowledge(if data.like {
        invoke(native, &tl::functions::feed::LikePost { peer, msg_id })?
    } else {
        invoke(native, &tl::functions::feed::DislikePost { peer, msg_id })?
    })
}

fn get_feed_settings(native: &NativeClient, _payload: &str) -> Result<String, String> {
    let settings = invoke(native, &tl::functions::feed::GetSettings {})?;
    json_string(feed_settings_dto(&settings))
}

fn set_feed_selected_tab(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: EnabledPayload = parse_payload(payload)?;
    let settings = invoke(
        native,
        &tl::functions::feed::SetSelectedTab {
            open_added: data.enabled,
        },
    )?;
    json_string(feed_settings_dto(&settings))
}

fn set_feed_expanded_view(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: EnabledPayload = parse_payload(payload)?;
    let settings = invoke(
        native,
        &tl::functions::feed::SetExpandedView {
            expanded_view: data.enabled,
        },
    )?;
    json_string(feed_settings_dto(&settings))
}

fn set_for_you_languages(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: SetForYouLanguagesPayload = parse_payload(payload)?;
    let settings = invoke(native, &for_you_languages_request(&data))?;
    json_string(feed_settings_dto(&settings))
}

fn get_feed_interest_categories(native: &NativeClient, _payload: &str) -> Result<String, String> {
    let categories = invoke(
        native,
        &tl::functions::feed::GetInterestCategories { hash: 0 },
    )?;
    json_string(interest_categories_dto(&categories))
}

fn set_feed_interest_categories(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: SetFeedInterestCategoriesPayload = parse_payload(payload)?;
    acknowledge(invoke(
        native,
        &tl::functions::feed::SetInterestCategories {
            category_ids: data.category_ids,
        },
    )?)
}

fn get_feed_hidden_channels(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: GetFeedHiddenChannelsPayload = parse_payload(payload)?;
    let tl::enums::feed::HiddenChannels::Channels(page) =
        invoke(native, &hidden_channels_request(&data)?)?;
    let mut channels = Vec::with_capacity(page.items.len());
    for item in &page.items {
        let tl::enums::feed::HiddenChannel::Channel(item) = item;
        let peer = peers_dto(
            native,
            std::slice::from_ref(&item.peer),
            &page.chats,
            &page.users,
        )?
        .pop();
        // A channel the answer does not describe has no access hash, so it could not be unhidden.
        if let Some(peer) = peer {
            channels.push(HiddenChannelDto {
                peer,
                hidden_at: millis(item.hidden_at),
            });
        }
    }
    json_string(HiddenChannelsDto {
        count: page.count,
        next_offset: page.next_offset,
        channels,
    })
}

fn set_feed_channel_hidden(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: ChannelEnabledPayload = parse_payload(payload)?;
    let channel = input_channel(native, &data.channel)?;
    acknowledge(invoke(
        native,
        &tl::functions::feed::SetChannelHidden {
            channel,
            hidden: data.enabled,
        },
    )?)
}

fn report_not_spam(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: ReportNotSpamPayload = parse_payload(payload)?;
    let peer = resolve(native, &data.peer)?.into();
    acknowledge(invoke(
        native,
        &tl::functions::messages::ReportNotSpam { peer },
    )?)
}

fn edit_channel_news(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: ChannelEnabledPayload = parse_payload(payload)?;
    let channel = input_channel(native, &data.channel)?;
    invoke(
        native,
        &tl::functions::channels::EditChannelNews {
            channel,
            news: data.enabled,
        },
    )?;
    acknowledge(true)
}

fn set_bot_settings(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: SetBotSettingsPayload = parse_payload(payload)?;
    let bot = data
        .bot
        .as_ref()
        .map(|bot| input_user(native, bot))
        .transpose()?;
    let user = invoke(native, &bot_settings_request(bot, &data.settings)?)?;
    json_string(user_dto(&ClientUser::from_raw(&native.client, user)))
}

fn edit_profile_widget_data(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: EditProfileWidgetDataPayload = parse_payload(payload)?;
    acknowledge(invoke(
        native,
        &tl::functions::bots::EditProfileWidgetData {
            cache_time: data.cache_time_seconds,
            public_data: data.public_data,
        },
    )?)
}

fn edit_profile_widget_chat_data(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: EditProfileWidgetChatDataPayload = parse_payload(payload)?;
    let user_id = input_user(native, &data.user)?;
    acknowledge(invoke(
        native,
        &tl::functions::bots::EditProfileWidgetChatData {
            user_id,
            chat_data: data.chat_data,
        },
    )?)
}

fn get_profile_widget_public_data(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: GetProfileWidgetPublicDataPayload = parse_payload(payload)?;
    let bot = input_user(native, &data.bot)?;
    let answer = invoke(
        native,
        &tl::functions::bots::GetProfileWidgetPublicData {
            bot,
            hash: data.hash,
        },
    )?;
    json_string(public_data_dto(&answer))
}

fn get_profile_widget_query_answer(native: &NativeClient, payload: &str) -> Result<String, String> {
    let data: GetProfileWidgetQueryAnswerPayload = parse_payload(payload)?;
    let bot = input_user(native, &data.bot)?;
    let tl::enums::messages::BotWidgetQueryAnswer::Answer(answer) =
        invoke(native, &profile_widget_answer_request(bot, &data)?)?;
    json_string(json!({ "result": answer.result }))
}
