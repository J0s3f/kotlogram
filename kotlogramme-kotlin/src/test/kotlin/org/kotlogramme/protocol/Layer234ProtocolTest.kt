package org.kotlogramme.protocol

import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

/**
 * Wire-contract tests for the layer-234 facade described in `docs/layer-234-facade.md`.
 *
 * The documents are exactly what the Rust handlers in `native/src/ops/layer234.rs` read and emit.
 */
class Layer234ProtocolTest {
    /** The wire codec, which drops a field whose value is its default. */
    private val wire = Json { ignoreUnknownKeys = true }

    // ---- getForumTopics ---------------------------------------------------------------------

    @Test
    fun `getForumTopics sends only the peer, offsets and limit by default`() {
        assertEquals(
            """{"peer":{"peerHandle":5}}""",
            wire.encodeToString(GetForumTopicsPayload(PeerTarget(5))),
        )
    }

    @Test
    fun `getForumTopics encodes the layer 234 filters`() {
        assertEquals(
            """{"peer":{"peerHandle":5},"query":"bugs","iconEmojiId":99,"closed":false,"offsetDate":1700000000000,"offsetId":8,"offsetTopic":3,"limit":20}""",
            wire.encodeToString(
                GetForumTopicsPayload(
                    PeerTarget(5),
                    query = "bugs",
                    iconEmojiId = 99,
                    closed = false,
                    offsetDate = 1_700_000_000_000,
                    offsetId = 8,
                    offsetTopic = 3,
                    limit = 20,
                ),
            ),
        )
    }

    @Test
    fun `the closed filter distinguishes closed, open and unfiltered`() {
        val encoded = listOf(true, false, null).map {
            wire.encodeToString(GetForumTopicsPayload(PeerTarget(1), closed = it))
        }
        assertTrue(""""closed":true""" in encoded[0])
        assertTrue(""""closed":false""" in encoded[1])
        assertFalse("closed" in encoded[2])
    }

    @Test
    fun `a topics page decodes its topics, count and suggested icons`() {
        val page = wire.decodeFromString<ForumTopicsPage>(
            """{"count":3,"orderByCreateDate":true,"topIcons":[11,12],"topics":[
                {"id":2,"title":"General","date":1700000000000,"iconColor":7322096,"iconEmojiId":123,
                 "topMessageId":42,"readInboxMaxId":1,"readOutboxMaxId":2,"unreadCount":3,
                 "unreadMentionsCount":4,"unreadReactionsCount":5,"unreadPollVotesCount":6,
                 "mine":true,"pinned":true}]}""",
        )
        assertEquals(3, page.count)
        assertTrue(page.orderByCreateDate)
        assertEquals(listOf(11L, 12L), page.topIcons)
        val topic = page.topics.single()
        assertEquals(2, topic.id)
        assertEquals("General", topic.title)
        assertEquals(1_700_000_000_000, topic.date)
        assertEquals(123L, topic.iconEmojiId)
        assertEquals(42, topic.topMessageId)
        assertTrue(topic.mine && topic.pinned)
        assertFalse(topic.closed || topic.hidden || topic.short || topic.titleMissing)
    }

    @Test
    fun `a topic without a custom icon decodes a null emoji id`() {
        val page = wire.decodeFromString<ForumTopicsPage>(
            """{"count":1,"topics":[{"id":1,"title":"t","date":0,"iconColor":0,"topMessageId":0,
                "readInboxMaxId":0,"readOutboxMaxId":0,"unreadCount":0,"unreadMentionsCount":0,
                "unreadReactionsCount":0,"unreadPollVotesCount":0}]}""",
        )
        assertNull(page.topics.single().iconEmojiId)
        assertTrue(page.topIcons.isEmpty())
        assertFalse(page.orderByCreateDate)
    }

    // ---- inviteUsersToBot -------------------------------------------------------------------

    @Test
    fun `inviteUsersToBot encodes the bot and every user`() {
        assertEquals(
            """{"bot":{"peerHandle":1},"users":[{"peerHandle":2},{"peerHandle":3}]}""",
            wire.encodeToString(
                InviteUsersToBotPayload(PeerTarget(1), listOf(PeerTarget(2), PeerTarget(3))),
            ),
        )
    }

    // ---- transcription models ---------------------------------------------------------------

    @Test
    fun `getTranscriptionModels defaults to version zero and encodes a held version`() {
        assertEquals("""{}""", wire.encodeToString(GetTranscriptionModelsPayload()))
        assertEquals("""{"version":4}""", wire.encodeToString(GetTranscriptionModelsPayload(4)))
    }

    @Test
    fun `a model list decodes languages, version and the optional document id`() {
        val models = wire.decodeFromString<List<TranscriptionModel>>(
            """[{"version":3,"languages":["en","de"],"documentId":77},{"version":3,"languages":[]}]""",
        )
        assertEquals(listOf("en", "de"), models[0].languages)
        assertEquals(77L, models[0].documentId)
        assertNull(models[1].documentId)
        assertTrue(models[1].languages.isEmpty())
    }

    // ---- setChatAiStyle ---------------------------------------------------------------------

    @Test
    fun `setChatAiStyle encodes the style flags and the target language`() {
        assertEquals(
            """{"peer":{"peerHandle":5},"style":{"emojify":true,"proofread":true,"toLang":"de"}}""",
            wire.encodeToString(
                SetChatAiStylePayload(
                    PeerTarget(5),
                    AiComposeStyle(emojify = true, proofread = true, toLang = "de"),
                ),
            ),
        )
    }

    @Test
    fun `a missing style is left out so the chat's style is cleared`() {
        assertEquals(
            """{"peer":{"peerHandle":5}}""",
            wire.encodeToString(SetChatAiStylePayload(PeerTarget(5), null)),
        )
    }

    @Test
    fun `a style defaults every flag off and carries no language`() {
        val style = AiComposeStyle()
        assertFalse(style.emojify)
        assertFalse(style.proofread)
        assertNull(style.toLang)
    }
}
