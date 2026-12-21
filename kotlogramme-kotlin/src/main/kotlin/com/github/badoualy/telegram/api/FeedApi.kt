package com.github.badoualy.telegram.api

import org.kotlogramme.protocol.FeedPosition
import org.kotlogramme.protocol.FeedSettings
import org.kotlogramme.protocol.InterestCategory
import org.kotlogramme.protocol.FeedPage as BridgeFeedPage
import org.kotlogramme.protocol.FeedPost as BridgeFeedPost
import org.kotlogramme.protocol.ForYouFeed as BridgeForYouFeed
import org.kotlogramme.protocol.HiddenChannelsPage as BridgeHiddenChannelsPage

/**
 * The channel feed and the recommended "For You" feed (layer 237).
 *
 * Reading on another device arrives as a `feedRead` update ([TypedUpdate.feedRead]).
 */
interface FeedApi : BridgeApi {
    /**
     * Reads one page of the feed of the dialog filter [filterId] (zero for all chats).
     *
     * To read the next page pass the [FeedPost.position] of the last post as [offset]. With
     * [fromReadPosition] the page starts at the last read post instead, and [offset] must be null.
     * [addOffset] shifts the page and [limit] is between 1 and 100.
     */
    fun feedGetFeed(
        filterId: Int = 0,
        offset: FeedPosition? = null,
        fromReadPosition: Boolean = false,
        addOffset: Int = 0,
        limit: Int = 50,
    ): FeedPage = bridge.getFeed(filterId, offset, fromReadPosition, addOffset, limit).toCompatibility()

    /** Marks the feed of [filterId] as read up to [position]. */
    fun feedReadFeed(position: FeedPosition, filterId: Int = 0) = bridge.readFeed(filterId, position)

    /**
     * Reads the recommended posts, optionally only those matching [query]. [refresh] asks for new
     * recommendations and [limit] is between 1 and 100.
     */
    fun feedGetForYou(query: String? = null, refresh: Boolean = false, limit: Int = 50): ForYouFeed =
        bridge.getForYouFeed(query, refresh, limit).toCompatibility()

    /** Asks for more posts like this one. */
    fun feedLikePost(peer: TelegramPeer, messageId: Int): Boolean =
        bridge.rateFeedPost(peer.native, messageId, like = true)

    /** Asks for fewer posts like this one. */
    fun feedDislikePost(peer: TelegramPeer, messageId: Int): Boolean =
        bridge.rateFeedPost(peer.native, messageId, like = false)

    /** Reads the account's feed settings. */
    fun feedGetSettings(): FeedSettings = bridge.getFeedSettings()

    /** Chooses the tab the feed opens on ([FeedSettings.openAdded]) and returns the new settings. */
    fun feedSetSelectedTab(openAdded: Boolean): FeedSettings = bridge.setFeedSelectedTab(openAdded)

    /** Switches the expanded view and returns the new settings. */
    fun feedSetExpandedView(expanded: Boolean): FeedSettings = bridge.setFeedExpandedView(expanded)

    /**
     * Sets the language "For You" posts are translated to and the languages that are left alone,
     * and returns the new settings.
     */
    fun feedSetForYouSettings(
        translateTo: String? = null,
        doNotTranslate: List<String>? = null,
    ): FeedSettings = bridge.setForYouLanguages(translateTo, doNotTranslate)

    /** Lists the topics the "For You" feed can be tuned to and which of them are selected. */
    fun feedGetInterestCategories(): List<InterestCategory> = bridge.getFeedInterestCategories()

    /** Replaces the selected topics with [categoryIds]. */
    fun feedSetInterestCategories(categoryIds: List<Int>): Boolean =
        bridge.setFeedInterestCategories(categoryIds)

    /**
     * Lists the channels hidden from the feed. Pass [HiddenChannelsPage.nextOffset] as [offset] to
     * read the next page; [limit] is between 1 and 100.
     */
    fun feedGetHiddenChannels(
        query: String? = null,
        offset: String = "",
        limit: Int = 50,
    ): HiddenChannelsPage = bridge.getFeedHiddenChannels(query, offset, limit).toCompatibility()

    /** Hides [channel] from the feed, or shows it again. */
    fun feedSetChannelHidden(channel: TelegramPeer, hidden: Boolean): Boolean =
        bridge.setFeedChannelHidden(channel.native, hidden)
}

/**
 * A post of a feed: what a feed shows, plus the ids that fetch the full message with
 * [MessagesApi.messagesGetMessages].
 *
 * [peer] is null when Telegram did not describe the chat. [date] is epoch milliseconds and
 * [groupedId] is shared by the posts of an album.
 */
data class FeedPost(
    val peer: TelegramPeer?,
    val peerId: Long,
    val peerKind: String,
    val messageId: Int,
    val date: Long,
    val text: String,
    val hasMedia: Boolean = false,
    val groupedId: Long? = null,
    val viewCount: Int? = null,
) {
    /** Where this post sits in the feed, to continue from it or to mark it read. */
    val position: FeedPosition get() = FeedPosition(date, peerId, peerKind, messageId)
}

/** A page of the feed. [readMaxPosition] is the newest post the account has read. */
data class FeedPage(
    val settings: FeedSettings,
    val maxPosition: FeedPosition? = null,
    val minPosition: FeedPosition? = null,
    val readMaxPosition: FeedPosition? = null,
    val posts: List<FeedPost> = emptyList(),
)

/**
 * One entry of the "For You" feed. [kind] is `post`, `album` or `interestCategories`; the last has
 * no [posts] and marks where a client offers [FeedApi.feedGetInterestCategories].
 */
data class ForYouItem(val kind: String, val posts: List<FeedPost> = emptyList())

/** Recommended posts. [recommendationId] identifies this set of recommendations. */
data class ForYouFeed(val recommendationId: Long? = null, val items: List<ForYouItem> = emptyList())

/** A channel hidden from the feed. [hiddenAt] is epoch milliseconds. */
data class HiddenChannel(val peer: TelegramPeer, val hiddenAt: Long)

/** A page of hidden channels. [nextOffset] is empty on the last page. */
data class HiddenChannelsPage(
    val count: Int,
    val nextOffset: String = "",
    val channels: List<HiddenChannel> = emptyList(),
)

internal fun BridgeFeedPost.toCompatibility() = FeedPost(
    peer?.toCompatibility(), peerId, peerKind, messageId, date, text, hasMedia, groupedId, viewCount,
)

internal fun BridgeFeedPage.toCompatibility() = FeedPage(
    settings, maxPosition, minPosition, readMaxPosition, posts.map { it.toCompatibility() },
)

internal fun BridgeForYouFeed.toCompatibility() = ForYouFeed(
    recommendationId,
    items.map { item -> ForYouItem(item.kind, item.posts.map { it.toCompatibility() }) },
)

internal fun BridgeHiddenChannelsPage.toCompatibility() = HiddenChannelsPage(
    count, nextOffset, channels.map { HiddenChannel(it.peer.toCompatibility(), it.hiddenAt) },
)
