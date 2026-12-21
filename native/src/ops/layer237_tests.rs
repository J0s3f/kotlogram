//! Tests for the layer-237 facade (`docs/layer-237-facade.md`).
//!
//! The handlers need a live session, so what is pinned here is the pure part of each: the payload
//! shape Kotlin sends, the exact `tl::functions` request a payload builds, the validation that
//! happens before any request, and the projection of the results.

use grammers_client::tl;
use grammers_client::tl::Deserializable;
use serde_json::json;

use super::layer237::{self, *};
use crate::dto::update::typed_raw_update;

fn decode<T: for<'de> serde::Deserialize<'de>>(value: serde_json::Value) -> T {
    serde_json::from_value(value).expect("the payload decodes")
}

fn position() -> serde_json::Value {
    json!({"date": 1_700_000_123_999_i64, "peerId": 5, "peerKind": "channel", "messageId": 9})
}

fn tl_position() -> tl::enums::FeedPosition {
    tl::enums::FeedPosition::Position(tl::types::FeedPosition {
        date: 1_700_000_123,
        peer: tl::enums::Peer::Channel(tl::types::PeerChannel { channel_id: 5 }),
        id: 9,
    })
}

/// A channel post with the given text, built from its TL bytes so that only the fields that matter
/// here have to be spelled out: `message` has dozens of optional ones.
fn post(text: &str) -> tl::enums::Message {
    let empty = tl::enums::MessageMedia::Empty;
    let mut message = tl::types::Message::from_bytes(&message_bytes(text)).expect("a message");
    message.media = Some(empty);
    message.grouped_id = Some(77);
    message.views = Some(1000);
    tl::enums::Message::Message(message)
}

/// The bare body of a `message` whose optional fields are all absent: both flag words, the id, the
/// chat, the date and the text.
fn message_bytes(text: &str) -> Vec<u8> {
    use grammers_client::tl::Serializable;
    let channel = tl::enums::Peer::Channel(tl::types::PeerChannel { channel_id: 5 });
    let mut bytes = Vec::new();
    bytes.extend(0i32.to_bytes());
    bytes.extend(0i32.to_bytes());
    bytes.extend(9i32.to_bytes());
    bytes.extend(channel.to_bytes());
    bytes.extend(1_700_000_000i32.to_bytes());
    bytes.extend(text.to_owned().to_bytes());
    bytes
}

// ---- positions ------------------------------------------------------------------------------

#[test]
fn a_feed_position_becomes_the_layers_seconds_and_peer() {
    let built = feed_position(&decode(position())).unwrap();
    assert_eq!(built, tl_position());
    for (kind, peer) in [
        (
            "user",
            tl::enums::Peer::User(tl::types::PeerUser { user_id: 5 }),
        ),
        (
            "chat",
            tl::enums::Peer::Chat(tl::types::PeerChat { chat_id: 5 }),
        ),
    ] {
        let built = feed_position(&decode(
            json!({"date": 0, "peerId": 5, "peerKind": kind, "messageId": 1}),
        ))
        .unwrap();
        let tl::enums::FeedPosition::Position(built) = built;
        assert_eq!(built.peer, peer);
    }
}

#[test]
fn a_feed_position_refuses_an_unknown_kind_and_a_date_out_of_range() {
    let unknown = decode(json!({"date": 0, "peerId": 5, "peerKind": "group", "messageId": 1}));
    assert!(feed_position(&unknown).unwrap_err().contains("peerKind"));
    let late = decode(json!({"date": i64::MAX, "peerId": 5, "peerKind": "user", "messageId": 1}));
    assert!(feed_position(&late).unwrap_err().contains("out of range"));
}

// ---- getFeed / readFeed ---------------------------------------------------------------------

#[test]
fn a_feed_request_defaults_to_the_first_fifty_posts_of_all_chats() {
    let request = feed_request(&decode(json!({}))).unwrap();
    assert_eq!(
        (request.filter_id, request.add_offset, request.limit),
        (0, 0, 50)
    );
    assert!(request.offset_position.is_none() && !request.offset_to_max_read);
    assert!(request.settings.is_none());
    assert_eq!(request.hash, 0);
}

#[test]
fn a_feed_request_threads_its_offset_and_filter() {
    let request = feed_request(&decode(
        json!({"filterId": 3, "offset": position(), "addOffset": -5, "limit": 10}),
    ))
    .unwrap();
    assert_eq!(
        (request.filter_id, request.add_offset, request.limit),
        (3, -5, 10)
    );
    assert_eq!(request.offset_position, Some(tl_position()));

    let read = feed_request(&decode(json!({"fromReadPosition": true}))).unwrap();
    assert!(read.offset_to_max_read);
    assert!(feed_request(&decode(
        json!({"fromReadPosition": true, "offset": position()})
    ))
    .is_err());
}

#[test]
fn page_sizes_are_checked_before_any_request() {
    for limit in [0, -1, 101] {
        assert!(feed_request(&decode(json!({ "limit": limit }))).is_err());
        assert!(for_you_request(&decode(json!({ "limit": limit }))).is_err());
        assert!(hidden_channels_request(&decode(json!({ "limit": limit }))).is_err());
    }
    for limit in [1, 100] {
        assert_eq!(
            feed_request(&decode(json!({ "limit": limit })))
                .unwrap()
                .limit,
            limit
        );
    }
}

#[test]
fn reading_the_feed_names_the_filter_and_position() {
    let request =
        read_feed_request(&decode(json!({"filterId": 2, "position": position()}))).unwrap();
    assert_eq!(request.filter_id, 2);
    assert_eq!(request.max_position, tl_position());
}

// ---- for you --------------------------------------------------------------------------------

#[test]
fn a_for_you_request_drops_an_empty_query() {
    let request = for_you_request(&decode(json!({"query": "", "refresh": true}))).unwrap();
    assert_eq!(
        (request.query, request.refresh, request.limit),
        (None, true, 50)
    );
    let request = for_you_request(&decode(json!({"query": "cats", "limit": 5}))).unwrap();
    assert_eq!(
        (request.query.as_deref(), request.refresh),
        (Some("cats"), false)
    );
}

#[test]
fn for_you_languages_keep_an_empty_list_apart_from_an_absent_one() {
    let none = for_you_languages_request(&decode(json!({})));
    assert!(none.translate_to_lang.is_none() && none.do_not_translate_langs.is_none());
    let some =
        for_you_languages_request(&decode(json!({"translateTo": "de", "doNotTranslate": []})));
    assert_eq!(some.translate_to_lang.as_deref(), Some("de"));
    assert_eq!(some.do_not_translate_langs, Some(Vec::new()));
}

#[test]
fn for_you_items_name_their_kind_and_messages() {
    let single = tl::enums::FeedItem::Message(tl::types::FeedItemMessage { message: post("a") });
    let group = tl::enums::FeedItem::MessageGroup(tl::types::FeedItemMessageGroup {
        messages: vec![post("a"), post("b")],
    });
    assert_eq!(
        (for_you_item(&single).0, for_you_item(&single).1.len()),
        ("post", 1)
    );
    assert_eq!(
        (for_you_item(&group).0, for_you_item(&group).1.len()),
        ("album", 2)
    );
    let categories = tl::enums::FeedItem::InterestCategories;
    assert_eq!(for_you_item(&categories).0, "interestCategories");
    assert!(for_you_item(&categories).1.is_empty());
}

// ---- projections ----------------------------------------------------------------------------

#[test]
fn a_feed_post_projects_what_a_feed_shows() {
    assert_eq!(
        serde_json::to_value(feed_post_dto(&post("hello")).expect("a post")).unwrap(),
        json!({
            "peer": null, "peerId": 5, "peerKind": "channel", "messageId": 9,
            "date": 1_700_000_000_000_i64, "text": "hello", "hasMedia": true,
            "groupedId": 77, "viewCount": 1000
        })
    );
}

#[test]
fn an_empty_message_is_not_a_post() {
    let empty = tl::enums::Message::Empty(tl::types::MessageEmpty {
        id: 1,
        peer_id: None,
    });
    assert!(feed_post_dto(&empty).is_none());
}

#[test]
fn feed_settings_project_every_field() {
    let settings = tl::enums::FeedSettings::Settings(tl::types::FeedSettings {
        exclude_archive: true,
        open_added: false,
        expanded_view: true,
        filter_ids: vec![2, 3],
        for_you_translate_to_lang: Some("de".to_owned()),
        for_you_do_not_translate_langs: None,
    });
    assert_eq!(
        serde_json::to_value(feed_settings_dto(&settings)).unwrap(),
        json!({
            "excludeArchive": true, "openAdded": false, "expandedView": true, "filterIds": [2, 3],
            "forYouTranslateTo": "de", "forYouDoNotTranslate": []
        })
    );
}

#[test]
fn interest_categories_carry_their_selection() {
    let category = |id: i32| {
        tl::enums::feed::InterestCategory::Category(tl::types::feed::InterestCategory {
            id,
            title: format!("c{id}"),
            emoji: Some("x".to_owned()),
            emoji_document_id: None,
        })
    };
    let answer =
        tl::enums::feed::InterestCategories::Categories(tl::types::feed::InterestCategories {
            categories: vec![category(1), category(2)],
            selected: vec![2],
        });
    assert_eq!(
        serde_json::to_value(interest_categories_dto(&answer)).unwrap(),
        json!([
            {"id": 1, "title": "c1", "emoji": "x", "emojiDocumentId": null, "selected": false},
            {"id": 2, "title": "c2", "emoji": "x", "emojiDocumentId": null, "selected": true}
        ])
    );
    let same = tl::enums::feed::InterestCategories::NotModified;
    assert!(interest_categories_dto(&same).is_empty());
}

#[test]
fn hidden_channels_page_by_the_servers_offset() {
    let request = hidden_channels_request(&decode(json!({}))).unwrap();
    assert_eq!(
        (request.query, request.offset.as_str(), request.limit),
        (None, "", 50)
    );
    let request =
        hidden_channels_request(&decode(json!({"query": "n", "offset": "o", "limit": 7}))).unwrap();
    assert_eq!(
        (
            request.query.as_deref(),
            request.offset.as_str(),
            request.limit
        ),
        (Some("n"), "o", 7)
    );
}

// ---- remaining payloads ---------------------------------------------------------------------

#[test]
fn the_simple_payloads_decode() {
    let rate: RateFeedPostPayload =
        decode(json!({"peer": {"peerHandle": 5}, "messageId": 9, "like": false}));
    assert_eq!(
        (rate.peer.peer_handle, rate.message_id, rate.like),
        (Some(5), 9, false)
    );
    let channel: ChannelEnabledPayload =
        decode(json!({"channel": {"peerHandle": 5}, "enabled": true}));
    assert!(channel.enabled && channel.channel.peer_handle == Some(5));
    let spam: ReportNotSpamPayload = decode(json!({"peer": {"peerHandle": 6}}));
    assert_eq!(spam.peer.peer_handle, Some(6));
    assert!(decode::<EnabledPayload>(json!({"enabled": true})).enabled);
    let ids: SetFeedInterestCategoriesPayload = decode(json!({"categoryIds": [1, 2]}));
    assert_eq!(ids.category_ids, [1, 2]);
    let data: EditProfileWidgetDataPayload = decode(json!({"publicData": "p"}));
    assert_eq!(
        (data.public_data.as_str(), data.cache_time_seconds),
        ("p", None)
    );
    let chat: EditProfileWidgetChatDataPayload =
        decode(json!({"user": {"peerHandle": 7}, "chatData": "c"}));
    assert_eq!(
        (chat.user.peer_handle, chat.chat_data.as_str()),
        (Some(7), "c")
    );
    let read: GetProfileWidgetPublicDataPayload = decode(json!({"bot": {"peerHandle": 7}}));
    assert_eq!((read.bot.peer_handle, read.hash), (Some(7), 0));
}

// ---- bots -----------------------------------------------------------------------------------

#[test]
fn bot_settings_change_only_what_is_named() {
    let data: SetBotSettingsPayload = decode(
        json!({"settings": {"inlineMode": true, "noChats": false, "inlinePlaceholder": ""}}),
    );
    assert!(data.bot.is_none());
    let request = bot_settings_request(None, &data.settings).unwrap();
    assert_eq!(
        (request.inline_mode, request.nochats),
        (Some(true), Some(false))
    );
    assert_eq!(
        request.inline_placeholder.as_deref(),
        Some(""),
        "an empty text clears it"
    );
    assert!(request.bot.is_none() && request.guard.is_none() && request.callback_mode.is_none());
}

#[test]
fn every_bot_setting_reaches_its_own_field() {
    let spec: BotSettingsSpec = decode(json!({
        "inlineGeo": true, "inlineFeedback": 10, "chatHistory": true, "business": true,
        "canManageBots": true, "guestChat": true, "guard": true, "forumView": true,
        "forumCanManageTopics": true, "forumSidebar": true, "botToBotCommunication": true,
        "callbackMode": "m"
    }));
    let request = bot_settings_request(Some(tl::enums::InputUser::UserSelf), &spec).unwrap();
    assert_eq!(
        request,
        tl::functions::bots::SetBotSettings {
            bot: Some(tl::enums::InputUser::UserSelf),
            inline_mode: None,
            inline_placeholder: None,
            inline_geo: Some(true),
            inline_feedback: Some(10),
            nochats: None,
            chat_history: Some(true),
            business: Some(true),
            can_manage_bots: Some(true),
            guestchat: Some(true),
            guard: Some(true),
            forum_view: Some(true),
            forum_can_manage_topics: Some(true),
            forum_sidebar: Some(true),
            bot_to_bot_communication_mode: Some(true),
            callback_mode: Some("m".to_owned()),
        }
    );
}

#[test]
fn bot_settings_need_something_to_change() {
    let error = bot_settings_request(
        Some(tl::enums::InputUser::UserSelf),
        &BotSettingsSpec::default(),
    );
    assert!(error.unwrap_err().contains("at least one"));
}

#[test]
fn a_profile_widget_query_decodes_its_data() {
    let data = decode(json!({"bot": {"peerHandle": 1}, "dataBase64": "AQID", "withWallet": true}));
    let request = profile_widget_answer_request(tl::enums::InputUser::UserSelf, &data).unwrap();
    assert_eq!(request.data, [1, 2, 3]);
    assert_eq!(
        request.query_type,
        tl::enums::WidgetQueryType::Data(tl::types::WidgetQueryTypeData { with_wallet: true })
    );
    let bad = decode(json!({"bot": {"peerHandle": 1}, "dataBase64": "*"}));
    assert!(profile_widget_answer_request(tl::enums::InputUser::UserSelf, &bad).is_err());
}

// ---- updates --------------------------------------------------------------------------------

#[test]
fn a_profile_widget_query_and_its_data_project() {
    let query = tl::enums::Update::BotProfileWidgetQuery(tl::types::UpdateBotProfileWidgetQuery {
        query_id: 1,
        query_type: tl::enums::WidgetQueryType::Data(tl::types::WidgetQueryTypeData {
            with_wallet: false,
        }),
        user_id: 2,
        data: vec![1, 2, 3],
        wallet_card: None,
    });
    let dto = typed_raw_update(&query).expect("a typed update");
    assert_eq!(dto.kind, "botProfileWidgetQuery");
    assert!(dto.raw_update.is_some(), "the raw bytes are kept");
    assert_eq!(
        serde_json::to_value(dto.profile_widget_query.expect("projected")).unwrap(),
        json!({"queryId": 1, "userId": 2, "queryType": "data", "dataBase64": "AQID"})
    );

    let data = tl::enums::Update::BotProfileWidgetData(tl::types::UpdateBotProfileWidgetData {
        bot_id: 4,
        chat_data: "c".to_owned(),
    });
    let dto = typed_raw_update(&data).expect("a typed update");
    assert_eq!(dto.kind, "botProfileWidgetData");
    assert_eq!(
        serde_json::to_value(dto.profile_widget_data.expect("projected")).unwrap(),
        json!({"botId": 4, "chatData": "c"})
    );
}

#[test]
fn a_feed_read_update_projects_its_position_and_counts() {
    let read = tl::enums::Update::ReadFeed(tl::types::UpdateReadFeed {
        filter_id: 3,
        max_position: tl_position(),
        unread_count: Some(8),
        unread_muted_count: None,
    });
    let dto = typed_raw_update(&read).expect("a typed update");
    assert_eq!(dto.kind, "feedRead");
    assert_eq!(
        serde_json::to_value(dto.feed_read.expect("projected")).unwrap(),
        json!({
            "filterId": 3,
            "maxPosition": {
                "date": 1_700_000_123_000_i64, "peerId": 5, "peerKind": "channel", "messageId": 9
            },
            "unreadCount": 8, "unreadMutedCount": null
        })
    );
}

// ---- routing --------------------------------------------------------------------------------

#[test]
fn every_operation_routes_to_this_module() {
    for name in layer237::OPERATIONS {
        assert!(layer237::route(name).is_some(), "{name} is not routed");
    }
    assert!(layer237::route("getForumTopics").is_none());
}
