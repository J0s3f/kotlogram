package org.kotlogramme.bridge

import org.kotlogramme.Operation
import org.kotlogramme.Transport
import org.kotlogramme.protocol.AiComposeStyle
import org.kotlogramme.protocol.ForumTopicsPage
import org.kotlogramme.protocol.GetForumTopicsPayload
import org.kotlogramme.protocol.GetTranscriptionModelsPayload
import org.kotlogramme.protocol.InviteUsersToBotPayload
import org.kotlogramme.protocol.OperationResult
import org.kotlogramme.protocol.Peer
import org.kotlogramme.protocol.PeerTarget
import org.kotlogramme.protocol.SetChatAiStylePayload
import org.kotlogramme.protocol.TranscriptionModel

/**
 * Layer-234 additions: forum topic listing, bot invitations, transcription models and the per-chat
 * AI compose style. grammers has no helper for any of them, so the native side builds the layer's
 * requests itself. See `docs/layer-234-facade.md`.
 */
internal interface Layer234Bridge {
    val transport: Transport

    /**
     * Lists the topics of the forum [peer], one page at a time. Continue from the last topic of a
     * page by passing its date, id and topic id as [offsetDate], [offsetId] and [offsetTopic].
     * [limit] is between 1 and 100.
     */
    @Operation("getForumTopics")
    fun getForumTopics(
        peer: Peer,
        query: String? = null,
        iconEmojiId: Long? = null,
        closed: Boolean? = null,
        offsetDate: Long = 0,
        offsetId: Int = 0,
        offsetTopic: Int = 0,
        limit: Int = 50,
    ): ForumTopicsPage = transport.request(
        "getForumTopics",
        GetForumTopicsPayload(
            PeerTarget(peer.nativeHandle),
            query,
            iconEmojiId,
            closed,
            offsetDate,
            offsetId,
            offsetTopic,
            limit,
        ),
    )

    /** Invites [users] to talk to [bot]; at least one user is required. */
    @Operation("inviteUsersToBot")
    fun inviteUsersToBot(bot: Peer, users: List<Peer>) {
        transport.request<InviteUsersToBotPayload, OperationResult>(
            "inviteUsersToBot",
            InviteUsersToBotPayload(
                PeerTarget(bot.nativeHandle),
                users.map { PeerTarget(it.nativeHandle) },
            ),
        )
    }

    /** Lists the speech-to-text models Telegram offers; [version] is the version the caller holds. */
    @Operation("getTranscriptionModels")
    fun getTranscriptionModels(version: Int = 0): List<TranscriptionModel> =
        transport.request("getTranscriptionModels", GetTranscriptionModelsPayload(version))

    /** Sets the AI compose [style] of the chat [peer]; a null style clears it. */
    @Operation("setChatAiStyle")
    fun setChatAiStyle(peer: Peer, style: AiComposeStyle?) {
        transport.request<SetChatAiStylePayload, OperationResult>(
            "setChatAiStyle",
            SetChatAiStylePayload(PeerTarget(peer.nativeHandle), style),
        )
    }
}

/** The [Layer234Bridge] [org.kotlogramme.TelegramClient] delegates to. */
internal class Layer234Operations(override val transport: Transport) : Layer234Bridge
