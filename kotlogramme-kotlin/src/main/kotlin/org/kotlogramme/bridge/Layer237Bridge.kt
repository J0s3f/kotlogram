package org.kotlogramme.bridge

import org.kotlogramme.Operation
import org.kotlogramme.Transport
import org.kotlogramme.protocol.BotSettings
import org.kotlogramme.protocol.BotWidgetQueryAnswer
import org.kotlogramme.protocol.ChannelEnabledPayload
import org.kotlogramme.protocol.EditProfileWidgetChatDataPayload
import org.kotlogramme.protocol.EditProfileWidgetDataPayload
import org.kotlogramme.protocol.EmptyPayload
import org.kotlogramme.protocol.EnabledPayload
import org.kotlogramme.protocol.FeedPage
import org.kotlogramme.protocol.FeedPosition
import org.kotlogramme.protocol.FeedSettings
import org.kotlogramme.protocol.ForYouFeed
import org.kotlogramme.protocol.GetFeedHiddenChannelsPayload
import org.kotlogramme.protocol.GetFeedPayload
import org.kotlogramme.protocol.GetForYouFeedPayload
import org.kotlogramme.protocol.GetProfileWidgetPublicDataPayload
import org.kotlogramme.protocol.GetProfileWidgetQueryAnswerPayload
import org.kotlogramme.protocol.HiddenChannelsPage
import org.kotlogramme.protocol.InterestCategory
import org.kotlogramme.protocol.OperationResult
import org.kotlogramme.protocol.Peer
import org.kotlogramme.protocol.PeerTarget
import org.kotlogramme.protocol.RateFeedPostPayload
import org.kotlogramme.protocol.ReadFeedPayload
import org.kotlogramme.protocol.ReportNotSpamPayload
import org.kotlogramme.protocol.SetBotSettingsPayload
import org.kotlogramme.protocol.SetFeedInterestCategoriesPayload
import org.kotlogramme.protocol.SetForYouLanguagesPayload
import org.kotlogramme.protocol.User
import org.kotlogramme.protocol.WidgetPublicData

/**
 * Additions of layers 235 to 237: the feeds, spam corrections, the channel news flag, bot settings
 * and profile widgets. grammers has no helper for any of them, so the native side builds the
 * layer's requests itself. See `docs/layer-237-facade.md`.
 */
internal interface Layer237Bridge {
    val transport: Transport

    /**
     * Reads one page of the feed of dialog filter [filterId], continuing from [offset] or, with
     * [fromReadPosition], from the last read post. [limit] is between 1 and 100.
     */
    @Operation("getFeed")
    fun getFeed(
        filterId: Int = 0,
        offset: FeedPosition? = null,
        fromReadPosition: Boolean = false,
        addOffset: Int = 0,
        limit: Int = 50,
    ): FeedPage = transport.request(
        "getFeed",
        GetFeedPayload(filterId, offset, fromReadPosition, addOffset, limit),
    )

    /** Marks the feed of [filterId] as read up to [position]. */
    @Operation("readFeed")
    fun readFeed(filterId: Int, position: FeedPosition) {
        transport.request<ReadFeedPayload, OperationResult>("readFeed", ReadFeedPayload(filterId, position))
    }

    /** Reads the "For You" feed, optionally searched by [query]. [limit] is between 1 and 100. */
    @Operation("getForYouFeed")
    fun getForYouFeed(query: String? = null, refresh: Boolean = false, limit: Int = 50): ForYouFeed =
        transport.request("getForYouFeed", GetForYouFeedPayload(query, refresh, limit))

    /** Likes a post, or dislikes it when [like] is false. */
    @Operation("rateFeedPost")
    fun rateFeedPost(peer: Peer, messageId: Int, like: Boolean): Boolean =
        transport.request<RateFeedPostPayload, OperationResult>(
            "rateFeedPost",
            RateFeedPostPayload(PeerTarget(peer.nativeHandle), messageId, like),
        ).ok

    @Operation("getFeedSettings")
    fun getFeedSettings(): FeedSettings =
        transport.request("getFeedSettings", EmptyPayload)

    /** Chooses whether the feed opens on the added channels. */
    @Operation("setFeedSelectedTab")
    fun setFeedSelectedTab(openAdded: Boolean): FeedSettings =
        transport.request("setFeedSelectedTab", EnabledPayload(openAdded))

    @Operation("setFeedExpandedView")
    fun setFeedExpandedView(expanded: Boolean): FeedSettings =
        transport.request("setFeedExpandedView", EnabledPayload(expanded))

    /** Sets the language "For You" posts are translated to and the languages left alone. */
    @Operation("setForYouLanguages")
    fun setForYouLanguages(translateTo: String?, doNotTranslate: List<String>?): FeedSettings =
        transport.request("setForYouLanguages", SetForYouLanguagesPayload(translateTo, doNotTranslate))

    @Operation("getFeedInterestCategories")
    fun getFeedInterestCategories(): List<InterestCategory> =
        transport.request("getFeedInterestCategories", EmptyPayload)

    /** Replaces the selected interest categories. */
    @Operation("setFeedInterestCategories")
    fun setFeedInterestCategories(categoryIds: List<Int>): Boolean =
        transport.request<SetFeedInterestCategoriesPayload, OperationResult>(
            "setFeedInterestCategories",
            SetFeedInterestCategoriesPayload(categoryIds),
        ).ok

    /** Lists the channels hidden from the feed; [offset] is the previous page's `nextOffset`. */
    @Operation("getFeedHiddenChannels")
    fun getFeedHiddenChannels(
        query: String? = null,
        offset: String = "",
        limit: Int = 50,
    ): HiddenChannelsPage =
        transport.request("getFeedHiddenChannels", GetFeedHiddenChannelsPayload(query, offset, limit))

    /** Hides [channel] from the feed or shows it again. */
    @Operation("setFeedChannelHidden")
    fun setFeedChannelHidden(channel: Peer, hidden: Boolean): Boolean =
        transport.request<ChannelEnabledPayload, OperationResult>(
            "setFeedChannelHidden",
            ChannelEnabledPayload(PeerTarget(channel.nativeHandle), hidden),
        ).ok

    /** Tells Telegram that [peer] was wrongly treated as spam. */
    @Operation("reportNotSpam")
    fun reportNotSpam(peer: Peer): Boolean =
        transport.request<ReportNotSpamPayload, OperationResult>(
            "reportNotSpam",
            ReportNotSpamPayload(PeerTarget(peer.nativeHandle)),
        ).ok

    /** Sets the news flag of [channel]. */
    @Operation("editChannelNews")
    fun editChannelNews(channel: Peer, news: Boolean) {
        transport.request<ChannelEnabledPayload, OperationResult>(
            "editChannelNews",
            ChannelEnabledPayload(PeerTarget(channel.nativeHandle), news),
        )
    }

    /** Changes the settings of [bot], or of the logged-in bot when it is null. */
    @Operation("setBotSettings")
    fun setBotSettings(bot: Peer?, settings: BotSettings): User = transport.request(
        "setBotSettings",
        SetBotSettingsPayload(bot?.let { PeerTarget(it.nativeHandle) }, settings),
    )

    /** Replaces the public data of the logged-in bot's profile widget. */
    @Operation("editProfileWidgetData")
    fun editProfileWidgetData(publicData: String, cacheTimeSeconds: Int? = null): Boolean =
        transport.request<EditProfileWidgetDataPayload, OperationResult>(
            "editProfileWidgetData",
            EditProfileWidgetDataPayload(publicData, cacheTimeSeconds),
        ).ok

    /** Replaces the data the logged-in bot's profile widget keeps for [user]. */
    @Operation("editProfileWidgetChatData")
    fun editProfileWidgetChatData(user: Peer, chatData: String): Boolean =
        transport.request<EditProfileWidgetChatDataPayload, OperationResult>(
            "editProfileWidgetChatData",
            EditProfileWidgetChatDataPayload(PeerTarget(user.nativeHandle), chatData),
        ).ok

    /** Reads the public data of [bot]'s profile widget; [hash] is the hash of the copy held. */
    @Operation("getProfileWidgetPublicData")
    fun getProfileWidgetPublicData(bot: Peer, hash: Long = 0): WidgetPublicData =
        transport.request(
            "getProfileWidgetPublicData",
            GetProfileWidgetPublicDataPayload(PeerTarget(bot.nativeHandle), hash),
        )

    /** Asks [bot]'s profile widget [dataBase64]; null while the bot has not answered. */
    @Operation("getProfileWidgetQueryAnswer")
    fun getProfileWidgetQueryAnswer(bot: Peer, dataBase64: String, withWallet: Boolean = false): String? =
        transport.request<GetProfileWidgetQueryAnswerPayload, BotWidgetQueryAnswer>(
            "getProfileWidgetQueryAnswer",
            GetProfileWidgetQueryAnswerPayload(PeerTarget(bot.nativeHandle), dataBase64, withWallet),
        ).result
}

/** The [Layer237Bridge] [org.kotlogramme.TelegramClient] delegates to. */
internal class Layer237Operations(override val transport: Transport) : Layer237Bridge
