package org.kotlogramme.protocol

import kotlinx.serialization.Serializable

/**
 * Payloads and results of the layer-234 additions: forum topic listing with the new filters, bot
 * invitations, transcription models and the per-chat AI compose style. See
 * `docs/layer-234-facade.md`.
 */

// ---- forum topics ---------------------------------------------------------------------------

/**
 * Payload of `getForumTopics`.
 *
 * [closed] filters to closed (`true`) or open (`false`) topics and [iconEmojiId] to topics using
 * one custom emoji; both are new in layer 234. [offsetDate] is epoch milliseconds.
 */
@Serializable
internal data class GetForumTopicsPayload(
    val peer: PeerTarget,
    val query: String? = null,
    val iconEmojiId: Long? = null,
    val closed: Boolean? = null,
    val offsetDate: Long = 0,
    val offsetId: Int = 0,
    val offsetTopic: Int = 0,
    val limit: Int = 50,
)

/** One topic of a forum. [date] is epoch milliseconds. */
@Serializable
data class ForumTopic(
    val id: Int,
    val title: String,
    val date: Long,
    val iconColor: Int,
    val iconEmojiId: Long? = null,
    val topMessageId: Int,
    val readInboxMaxId: Int,
    val readOutboxMaxId: Int,
    val unreadCount: Int,
    val unreadMentionsCount: Int,
    val unreadReactionsCount: Int,
    val unreadPollVotesCount: Int,
    val mine: Boolean = false,
    val closed: Boolean = false,
    val pinned: Boolean = false,
    val short: Boolean = false,
    val hidden: Boolean = false,
    val titleMissing: Boolean = false,
)

/**
 * A page of forum topics. [count] is how many topics match across all pages, [topIcons] the custom
 * emoji ids Telegram suggests as topic icons. Deleted topics are left out of [topics].
 */
@Serializable
data class ForumTopicsPage(
    val count: Int,
    val orderByCreateDate: Boolean = false,
    val topIcons: List<Long> = emptyList(),
    val topics: List<ForumTopic> = emptyList(),
)

// ---- bots -----------------------------------------------------------------------------------

/** Payload of `inviteUsersToBot`. */
@Serializable
internal data class InviteUsersToBotPayload(val bot: PeerTarget, val users: List<PeerTarget>)

// ---- transcription models -------------------------------------------------------------------

/** Payload of `getTranscriptionModels`; [version] is the version of the list the caller holds. */
@Serializable
internal data class GetTranscriptionModelsPayload(val version: Int = 0)

/** A speech-to-text model Telegram offers: the [languages] it handles and its [version]. */
@Serializable
data class TranscriptionModel(
    val version: Int,
    val languages: List<String> = emptyList(),
    val documentId: Long? = null,
)

// ---- AI compose style -----------------------------------------------------------------------

/**
 * How Telegram's AI compose treats what is written in a chat: [emojify] adds emoji, [proofread]
 * fixes mistakes and [toLang] translates into that language code.
 */
@Serializable
data class AiComposeStyle(
    val emojify: Boolean = false,
    val proofread: Boolean = false,
    val toLang: String? = null,
)

/** Payload of `setChatAiStyle`; a null [style] clears the chat's style. */
@Serializable
internal data class SetChatAiStylePayload(val peer: PeerTarget, val style: AiComposeStyle? = null)
