package com.github.badoualy.telegram.api

import org.kotlogramme.protocol.AiComposeStyle
import org.kotlogramme.protocol.ForumTopicsPage
import org.kotlogramme.protocol.TranscriptionModel

/**
 * Layer-234 additions: forum topic listing, bot invitations, transcription models and the per-chat
 * AI compose style.
 */
interface Layer234Api : BridgeApi {
    /**
     * Lists the topics of the forum [channel], one page at a time.
     *
     * [query] matches titles, [closed] keeps only closed (`true`) or open (`false`) topics and
     * [iconEmojiId] only topics using that custom emoji. To read the next page pass the last topic's
     * date, id and topic id as [offsetDate],
     * [offsetId] and [offsetTopic]. [limit] is between 1 and 100.
     */
    fun messagesGetForumTopics(
        channel: TelegramPeer,
        query: String? = null,
        iconEmojiId: Long? = null,
        closed: Boolean? = null,
        offsetDate: Long = 0,
        offsetId: Int = 0,
        offsetTopic: Int = 0,
        limit: Int = 50,
    ): ForumTopicsPage = bridge.getForumTopics(
        channel.native,
        query,
        iconEmojiId,
        closed,
        offsetDate,
        offsetId,
        offsetTopic,
        limit,
    )

    /** Invites [users] to talk to [bot]. At least one user is required. */
    fun messagesInviteUsersToBot(bot: TelegramPeer, users: List<TelegramPeer>) {
        bridge.inviteUsersToBot(bot.native, users.map { it.native })
    }

    /** Lists the speech-to-text models Telegram offers; [version] is the version you already hold. */
    fun messagesGetTranscriptionModels(version: Int = 0): List<TranscriptionModel> =
        bridge.getTranscriptionModels(version)

    /** Sets how AI compose treats text written in [peer]; a null [style] clears it. */
    fun aicomposeSetChatStyle(peer: TelegramPeer, style: AiComposeStyle?) {
        bridge.setChatAiStyle(peer.native, style)
    }
}
