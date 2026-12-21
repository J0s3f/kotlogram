package org.kotlogramme.protocol

import kotlinx.serialization.Serializable

/**
 * Payloads, results and update projections of the additions of layers 235 to 237: the channel feed
 * and the "For You" feed, spam corrections, the channel news flag, bot settings and profile
 * widgets. See `docs/layer-237-facade.md`.
 */

// ---- feed -----------------------------------------------------------------------------------

/**
 * A place in the feed: a post named by its [date] (epoch milliseconds), chat and [messageId].
 * [peerId] is the bare id of the `user`, `chat` or `channel` [peerKind] names.
 */
@Serializable
data class FeedPosition(
    val date: Long,
    val peerId: Long,
    val peerKind: String,
    val messageId: Int,
)

/** Payload of `getFeed`; [offset] and [fromReadPosition] exclude each other. */
@Serializable
internal data class GetFeedPayload(
    val filterId: Int = 0,
    val offset: FeedPosition? = null,
    val fromReadPosition: Boolean = false,
    val addOffset: Int = 0,
    val limit: Int = 50,
)

/** Payload of `readFeed`. */
@Serializable
internal data class ReadFeedPayload(val filterId: Int = 0, val position: FeedPosition)

/** Payload of `getForYouFeed`. */
@Serializable
internal data class GetForYouFeedPayload(
    val query: String? = null,
    val refresh: Boolean = false,
    val limit: Int = 50,
)

/** Payload of `rateFeedPost`: like the post, or dislike it. */
@Serializable
internal data class RateFeedPostPayload(val peer: PeerTarget, val messageId: Int, val like: Boolean)

/** Payload of the operations that take one switch. */
@Serializable
internal data class EnabledPayload(val enabled: Boolean)

/** Payload of the operations that flip one switch of a channel. */
@Serializable
internal data class ChannelEnabledPayload(val channel: PeerTarget, val enabled: Boolean)

/** Payload of `setForYouLanguages`. */
@Serializable
internal data class SetForYouLanguagesPayload(
    val translateTo: String? = null,
    val doNotTranslate: List<String>? = null,
)

/** Payload of `setFeedInterestCategories`. */
@Serializable
internal data class SetFeedInterestCategoriesPayload(val categoryIds: List<Int>)

/** Payload of `getFeedHiddenChannels`. */
@Serializable
internal data class GetFeedHiddenChannelsPayload(
    val query: String? = null,
    val offset: String = "",
    val limit: Int = 50,
)

/**
 * The account's feed settings. [filterIds] are the dialog filters shown as feeds and [openAdded]
 * says which tab opens first. The `forYou` fields control the translation of the "For You" feed.
 */
@Serializable
data class FeedSettings(
    val excludeArchive: Boolean = false,
    val openAdded: Boolean = false,
    val expandedView: Boolean = false,
    val filterIds: List<Int> = emptyList(),
    val forYouTranslateTo: String? = null,
    val forYouDoNotTranslate: List<String> = emptyList(),
)

/** A post of a feed; [peer] is null when the answer did not describe the chat. */
@Serializable
internal data class FeedPost(
    val peer: Peer? = null,
    val peerId: Long,
    val peerKind: String,
    val messageId: Int,
    val date: Long,
    val text: String,
    val hasMedia: Boolean = false,
    val groupedId: Long? = null,
    val viewCount: Int? = null,
)

/** Result of `getFeed`. */
@Serializable
internal data class FeedPage(
    val settings: FeedSettings,
    val maxPosition: FeedPosition? = null,
    val minPosition: FeedPosition? = null,
    val readMaxPosition: FeedPosition? = null,
    val posts: List<FeedPost> = emptyList(),
)

/** One entry of the "For You" feed: `post`, `album` or `interestCategories`. */
@Serializable
internal data class ForYouItem(val kind: String, val posts: List<FeedPost> = emptyList())

/** Result of `getForYouFeed`. */
@Serializable
internal data class ForYouFeed(
    val recommendationId: Long? = null,
    val items: List<ForYouItem> = emptyList(),
)

/** A topic the "For You" feed can be tuned to; [selected] when the account chose it. */
@Serializable
data class InterestCategory(
    val id: Int,
    val title: String,
    val emoji: String? = null,
    val emojiDocumentId: Long? = null,
    val selected: Boolean = false,
)

/** A channel hidden from the feed. [hiddenAt] is epoch milliseconds. */
@Serializable
internal data class HiddenChannel(val peer: Peer, val hiddenAt: Long)

/** Result of `getFeedHiddenChannels`. */
@Serializable
internal data class HiddenChannelsPage(
    val count: Int,
    val nextOffset: String = "",
    val channels: List<HiddenChannel> = emptyList(),
)

// ---- spam -----------------------------------------------------------------------------------

/** Payload of `reportNotSpam`. */
@Serializable
internal data class ReportNotSpamPayload(val peer: PeerTarget)

// ---- bots -----------------------------------------------------------------------------------

/**
 * Bot settings to change; a field left null is not touched, and at least one must be set.
 *
 * [inlinePlaceholder] is the hint shown in inline mode (empty clears it), [inlineFeedback] how often
 * chosen inline results are reported and [noChats] keeps the bot from being added to groups. The
 * other fields carry the layer's own names; [callbackMode] is passed on as Telegram defines it.
 */
@Serializable
data class BotSettings(
    val inlineMode: Boolean? = null,
    val inlinePlaceholder: String? = null,
    val inlineGeo: Boolean? = null,
    val inlineFeedback: Int? = null,
    val noChats: Boolean? = null,
    val chatHistory: Boolean? = null,
    val business: Boolean? = null,
    val canManageBots: Boolean? = null,
    val guestChat: Boolean? = null,
    val guard: Boolean? = null,
    val forumView: Boolean? = null,
    val forumCanManageTopics: Boolean? = null,
    val forumSidebar: Boolean? = null,
    val botToBotCommunication: Boolean? = null,
    val callbackMode: String? = null,
)

/** Payload of `setBotSettings`; no [bot] means the logged-in account is the bot. */
@Serializable
internal data class SetBotSettingsPayload(val bot: PeerTarget? = null, val settings: BotSettings)

// ---- profile widgets ------------------------------------------------------------------------

/** Payload of `editProfileWidgetData`. */
@Serializable
internal data class EditProfileWidgetDataPayload(
    val publicData: String,
    val cacheTimeSeconds: Int? = null,
)

/** Payload of `editProfileWidgetChatData`. */
@Serializable
internal data class EditProfileWidgetChatDataPayload(val user: PeerTarget, val chatData: String)

/** Payload of `getProfileWidgetPublicData`; [hash] is the cached copy's hash, zero for none. */
@Serializable
internal data class GetProfileWidgetPublicDataPayload(val bot: PeerTarget, val hash: Long = 0)

/** Payload of `getProfileWidgetQueryAnswer`; [dataBase64] is the query data. */
@Serializable
internal data class GetProfileWidgetQueryAnswerPayload(
    val bot: PeerTarget,
    val dataBase64: String,
    val withWallet: Boolean = false,
)

// ---- updates --------------------------------------------------------------------------------

/**
 * `botProfileWidgetQuery`: the widget on the bot's profile asked a question for [userId].
 * [queryType] is as in [WidgetQueryUpdate].
 */
@Serializable
data class ProfileWidgetQueryUpdate(
    val queryId: Long,
    val userId: Long,
    val queryType: String,
    val dataBase64: String,
)

/** `botProfileWidgetData`: the per-chat data of the profile widget of bot [botId] changed. */
@Serializable
data class ProfileWidgetDataUpdate(val botId: Long, val chatData: String)

/** `feedRead`: the feed was read up to [maxPosition], possibly on another device. */
@Serializable
data class FeedReadUpdate(
    val filterId: Int,
    val maxPosition: FeedPosition,
    val unreadCount: Int? = null,
    val unreadMutedCount: Int? = null,
)
