//! Tests for the layer-234 facade (`docs/layer-234-facade.md`).
//!
//! The handlers need a live session, so what is pinned here is the pure part of each: the payload
//! shape Kotlin sends, the exact `tl::functions` request a payload builds, the validation that
//! happens before any request, and the projection of every result.

use grammers_client::tl;
use serde_json::json;

use super::layer234::{self, *};

fn decode<T: for<'de> serde::Deserialize<'de>>(value: serde_json::Value) -> T {
    serde_json::from_value(value).expect("the payload decodes")
}

fn peer() -> tl::enums::InputPeer {
    tl::enums::InputPeer::PeerSelf
}

fn user(id: i64) -> tl::enums::InputUser {
    tl::enums::InputUser::User(tl::types::InputUser {
        user_id: id,
        access_hash: 1,
    })
}

fn topic(id: i32) -> tl::types::ForumTopic {
    tl::types::ForumTopic {
        my: false,
        closed: false,
        pinned: false,
        short: false,
        hidden: false,
        title_missing: false,
        id,
        date: 1_700_000_000,
        peer: tl::enums::Peer::Channel(tl::types::PeerChannel { channel_id: 5 }),
        title: format!("topic {id}"),
        icon_color: 7_322_096,
        icon_emoji_id: None,
        top_message: 40 + id,
        read_inbox_max_id: 1,
        read_outbox_max_id: 2,
        unread_count: 3,
        unread_mentions_count: 4,
        unread_reactions_count: 5,
        unread_poll_votes_count: 6,
        from_id: tl::enums::Peer::User(tl::types::PeerUser { user_id: 9 }),
        notify_settings: tl::enums::PeerNotifySettings::Settings(tl::types::PeerNotifySettings {
            show_previews: None,
            silent: None,
            mute_until: None,
            ios_sound: None,
            android_sound: None,
            other_sound: None,
            stories_muted: None,
            stories_hide_sender: None,
            stories_ios_sound: None,
            stories_android_sound: None,
            stories_other_sound: None,
        }),
        draft: None,
    }
}

// ---- getForumTopics -------------------------------------------------------------------------

#[test]
fn forum_topics_payload_defaults_to_the_first_page_of_fifty() {
    let data: GetForumTopicsPayload = decode(json!({"peer": {"peerHandle": 5}}));
    assert_eq!(data.limit, 50);
    assert_eq!((data.offset_date, data.offset_id, data.offset_topic), (0, 0, 0));
    assert!(data.query.is_none() && data.icon_emoji_id.is_none() && data.closed.is_none());
}

#[test]
fn forum_topics_request_threads_the_layer_234_filters() {
    let data: GetForumTopicsPayload = decode(json!({
        "peer": {"peerHandle": 5}, "query": "bugs", "iconEmojiId": 99, "closed": true,
        "offsetDate": 1_700_000_123_999_i64, "offsetId": 8, "offsetTopic": 3, "limit": 20
    }));
    let request = forum_topics_request(peer(), &data).unwrap();
    assert_eq!(request.q.as_deref(), Some("bugs"));
    assert_eq!(request.icon_emoji_id, Some(99));
    assert_eq!(request.closed, Some(true));
    assert_eq!(request.offset_date, 1_700_000_123, "milliseconds become seconds");
    assert_eq!((request.offset_id, request.offset_topic, request.limit), (8, 3, 20));
}

#[test]
fn closed_false_asks_for_open_topics_only() {
    let data: GetForumTopicsPayload =
        decode(json!({"peer": {"peerHandle": 5}, "closed": false}));
    assert_eq!(forum_topics_request(peer(), &data).unwrap().closed, Some(false));
}

#[test]
fn an_empty_query_is_not_sent() {
    let data: GetForumTopicsPayload = decode(json!({"peer": {"peerHandle": 5}, "query": ""}));
    assert_eq!(forum_topics_request(peer(), &data).unwrap().q, None);
}

#[test]
fn forum_topics_limit_must_be_between_one_and_one_hundred() {
    for limit in [0, -1, 101] {
        let data: GetForumTopicsPayload =
            decode(json!({"peer": {"peerHandle": 5}, "limit": limit}));
        assert!(forum_topics_request(peer(), &data).is_err(), "limit {limit} must be refused");
    }
    for limit in [1, 100] {
        let data: GetForumTopicsPayload =
            decode(json!({"peer": {"peerHandle": 5}, "limit": limit}));
        assert!(forum_topics_request(peer(), &data).is_ok(), "limit {limit} must be accepted");
    }
}

#[test]
fn an_offset_date_beyond_the_layers_range_is_refused() {
    let data: GetForumTopicsPayload =
        decode(json!({"peer": {"peerHandle": 5}, "offsetDate": i64::MAX}));
    assert!(forum_topics_request(peer(), &data).is_err());
}

#[test]
fn a_topic_projects_every_field_with_its_date_in_milliseconds() {
    let mut full = topic(2);
    full.my = true;
    full.pinned = true;
    full.icon_emoji_id = Some(123);
    let dto = forum_topic_dto(&tl::enums::ForumTopic::Topic(full)).expect("a live topic");
    assert_eq!(
        serde_json::to_value(dto).unwrap(),
        json!({
            "id": 2, "title": "topic 2", "date": 1_700_000_000_000_i64,
            "iconColor": 7_322_096, "iconEmojiId": 123, "topMessageId": 42,
            "readInboxMaxId": 1, "readOutboxMaxId": 2, "unreadCount": 3,
            "unreadMentionsCount": 4, "unreadReactionsCount": 5, "unreadPollVotesCount": 6,
            "mine": true, "closed": false, "pinned": true, "short": false, "hidden": false,
            "titleMissing": false
        })
    );
}

#[test]
fn a_deleted_topic_is_dropped_from_the_page() {
    let page = tl::enums::messages::ForumTopics::Topics(tl::types::messages::ForumTopics {
        order_by_create_date: true,
        top_icons: Some(vec![11, 12]),
        count: 3,
        topics: vec![
            tl::enums::ForumTopic::Topic(topic(1)),
            tl::enums::ForumTopic::Deleted(tl::types::ForumTopicDeleted { id: 2 }),
            tl::enums::ForumTopic::Topic(topic(3)),
        ],
        messages: vec![],
        chats: vec![],
        users: vec![],
        pts: 1,
    });
    let dto = forum_topics_dto(&page);
    assert_eq!(dto.count, 3, "the count is the server's, not the number kept");
    assert!(dto.order_by_create_date);
    assert_eq!(dto.top_icons, vec![11, 12]);
    assert_eq!(dto.topics.iter().map(|topic| topic.id).collect::<Vec<_>>(), vec![1, 3]);
}

#[test]
fn a_page_without_top_icons_projects_an_empty_list() {
    let page = tl::enums::messages::ForumTopics::Topics(tl::types::messages::ForumTopics {
        order_by_create_date: false,
        top_icons: None,
        count: 0,
        topics: vec![],
        messages: vec![],
        chats: vec![],
        users: vec![],
        pts: 0,
    });
    let value = serde_json::to_value(forum_topics_dto(&page)).unwrap();
    assert_eq!(
        value,
        json!({"count": 0, "orderByCreateDate": false, "topIcons": [], "topics": []})
    );
}

// ---- inviteUsersToBot -----------------------------------------------------------------------

#[test]
fn invite_users_payload_reads_the_bot_and_its_users() {
    let data: InviteUsersToBotPayload = decode(json!({
        "bot": {"peerHandle": 1}, "users": [{"peerHandle": 2}, {"username": "ann"}]
    }));
    assert_eq!(data.bot.peer_handle, Some(1));
    assert_eq!(data.users.len(), 2);
    assert_eq!(data.users[1].username.as_deref(), Some("ann"));
}

#[test]
fn invite_users_request_carries_the_bot_and_every_user_in_order() {
    let request = invite_users_to_bot_request(user(1), vec![user(2), user(3)]).unwrap();
    assert_eq!(request.bot, user(1));
    assert_eq!(request.users, vec![user(2), user(3)]);
}

#[test]
fn inviting_nobody_is_refused_before_any_request() {
    assert!(invite_users_to_bot_request(user(1), vec![]).is_err());
}

// ---- transcription models -------------------------------------------------------------------

#[test]
fn transcription_models_payload_defaults_to_version_zero() {
    let data: GetTranscriptionModelsPayload = decode(json!({}));
    assert_eq!(data.version, 0);
    let data: GetTranscriptionModelsPayload = decode(json!({"version": 4}));
    assert_eq!(data.version, 4);
}

#[test]
fn a_transcription_model_projects_its_languages_version_and_document() {
    let model = tl::enums::TranscriptionModel::Model(tl::types::TranscriptionModel {
        document: tl::enums::Document::Empty(tl::types::DocumentEmpty { id: 0 }),
        languages: vec!["en".to_owned(), "de".to_owned()],
        version: 3,
    });
    assert_eq!(
        serde_json::to_value(transcription_model_dto(&model)).unwrap(),
        json!({"version": 3, "languages": ["en", "de"], "documentId": null})
    );
}

// ---- setChatAiStyle -------------------------------------------------------------------------

#[test]
fn chat_style_request_carries_the_style_flags_and_language() {
    let data: SetChatAiStylePayload = decode(json!({
        "peer": {"peerHandle": 5},
        "style": {"emojify": true, "proofread": true, "toLang": "de"}
    }));
    let request = set_chat_style_request(peer(), &data);
    let Some(tl::enums::InputAiComposeStyle::Style(style)) = request.style else {
        panic!("a style was requested");
    };
    assert!(style.emojify && style.proofread);
    assert_eq!(style.to_lang.as_deref(), Some("de"));
    assert!(style.tone.is_none());
}

#[test]
fn a_missing_style_clears_the_chats_style() {
    let data: SetChatAiStylePayload = decode(json!({"peer": {"peerHandle": 5}}));
    assert!(set_chat_style_request(peer(), &data).style.is_none());
}

#[test]
fn a_style_defaults_every_flag_off_and_drops_an_empty_language() {
    let data: SetChatAiStylePayload =
        decode(json!({"peer": {"peerHandle": 5}, "style": {"toLang": ""}}));
    let Some(tl::enums::InputAiComposeStyle::Style(style)) = set_chat_style_request(peer(), &data).style
    else {
        panic!("a style was requested");
    };
    assert!(!style.emojify && !style.proofread);
    assert_eq!(style.to_lang, None);
}

// ---- routing --------------------------------------------------------------------------------

#[test]
fn every_new_operation_routes_to_this_module() {
    for name in layer234::OPERATIONS {
        assert!(layer234::route(name).is_some(), "{name} is not routed");
    }
    assert!(layer234::route("toggleForum").is_none());
}
