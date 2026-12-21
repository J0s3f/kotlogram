package com.github.badoualy.telegram.api

import org.kotlogramme.protocol.BotSettings
import org.kotlogramme.protocol.WidgetPublicData

/**
 * Layer-237 additions outside the feeds ([FeedApi]): spam corrections, the channel news flag, bot
 * settings and the widget on a bot's profile.
 */
interface Layer237Api : BridgeApi {
    /**
     * Tells Telegram that [peer] was wrongly treated as spam. [Dialog.spam] says whether a dialog is.
     */
    fun messagesReportNotSpam(peer: TelegramPeer): Boolean = bridge.reportNotSpam(peer.native)

    /** Sets or clears the news flag of [channel]. */
    fun channelsEditChannelNews(channel: TelegramPeer, news: Boolean) =
        bridge.editChannelNews(channel.native, news)

    /**
     * Changes bot settings that used to need BotFather and returns the bot as it is afterwards.
     *
     * Only the fields set in [settings] change, and at least one must be set. Leave [bot] null when
     * logged in as the bot itself.
     */
    fun botsSetBotSettings(settings: BotSettings, bot: TelegramPeer? = null): User =
        bridge.setBotSettings(bot?.native, settings).toCompatibility()

    /** As a bot: replaces the public data of the widget on your profile. */
    fun botsEditProfileWidgetData(publicData: String, cacheTimeSeconds: Int? = null): Boolean =
        bridge.editProfileWidgetData(publicData, cacheTimeSeconds)

    /** As a bot: replaces the data the widget on your profile keeps for [user]. */
    fun botsEditProfileWidgetChatData(user: TelegramPeer, chatData: String): Boolean =
        bridge.editProfileWidgetChatData(user.native, chatData)

    /**
     * Reads the public data of the widget on [bot]'s profile. Pass the [hash] of the copy you hold
     * and the answer is [WidgetPublicData.notModified] while it is current.
     */
    fun botsGetProfileWidgetPublicData(bot: TelegramPeer, hash: Long = 0): WidgetPublicData =
        bridge.getProfileWidgetPublicData(bot.native, hash)

    /**
     * Sends the query [dataBase64] to the widget on [bot]'s profile; null while the bot has not
     * answered. The bot receives it as a `botProfileWidgetQuery` update
     * ([TypedUpdate.profileWidgetQuery]).
     */
    fun botsGetProfileWidgetQueryAnswer(
        bot: TelegramPeer,
        dataBase64: String,
        withWallet: Boolean = false,
    ): String? = bridge.getProfileWidgetQueryAnswer(bot.native, dataBase64, withWallet)
}
