package org.kotlogramme.protocol

import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

/**
 * Wire-contract tests for the layer-237 facade described in `docs/layer-237-facade.md`.
 *
 * The documents are exactly what the Rust handlers in `native/src/ops/layer237.rs` read and emit.
 */
class Layer237ProtocolTest {
    /** The wire codec, which drops a field whose value is its default. */
    private val wire = Json { ignoreUnknownKeys = true }

    private val position = FeedPosition(1_700_000_000_000, 5, "channel", 9)
    private val positionJson =
        """{"date":1700000000000,"peerId":5,"peerKind":"channel","messageId":9}"""

    // ---- feed -------------------------------------------------------------------------------

    @Test
    fun `getFeed leaves its defaults to the native side`() {
        assertEquals("{}", wire.encodeToString(GetFeedPayload()))
        assertEquals(
            """{"filterId":3,"offset":$positionJson,"addOffset":-5,"limit":10}""",
            wire.encodeToString(GetFeedPayload(3, position, addOffset = -5, limit = 10)),
        )
        assertEquals(
            """{"fromReadPosition":true}""",
            wire.encodeToString(GetFeedPayload(fromReadPosition = true)),
        )
    }

    @Test
    fun `readFeed, getForYouFeed and rateFeedPost encode their arguments`() {
        assertEquals(
            """{"filterId":2,"position":$positionJson}""",
            wire.encodeToString(ReadFeedPayload(2, position)),
        )
        assertEquals("{}", wire.encodeToString(GetForYouFeedPayload()))
        assertEquals(
            """{"query":"cats","refresh":true,"limit":5}""",
            wire.encodeToString(GetForYouFeedPayload("cats", true, 5)),
        )
        assertEquals(
            """{"peer":{"peerHandle":5},"messageId":9,"like":false}""",
            wire.encodeToString(RateFeedPostPayload(PeerTarget(5), 9, false)),
        )
    }

    @Test
    fun `the feed setting payloads encode`() {
        assertEquals("""{"enabled":false}""", wire.encodeToString(EnabledPayload(false)))
        assertEquals("{}", wire.encodeToString(SetForYouLanguagesPayload()))
        // An empty list clears the languages, so it must not be dropped like an absent one.
        assertEquals(
            """{"translateTo":"de","doNotTranslate":[]}""",
            wire.encodeToString(SetForYouLanguagesPayload("de", emptyList())),
        )
        assertEquals(
            """{"categoryIds":[1,2]}""",
            wire.encodeToString(SetFeedInterestCategoriesPayload(listOf(1, 2))),
        )
        assertEquals("{}", wire.encodeToString(GetFeedHiddenChannelsPayload()))
        assertEquals(
            """{"query":"n","offset":"o","limit":7}""",
            wire.encodeToString(GetFeedHiddenChannelsPayload("n", "o", 7)),
        )
        assertEquals(
            """{"channel":{"peerHandle":5},"enabled":true}""",
            wire.encodeToString(ChannelEnabledPayload(PeerTarget(5), true)),
        )
    }

    @Test
    fun `feed settings and interest categories decode`() {
        val settings = wire.decodeFromString<FeedSettings>(
            """{"excludeArchive":true,"openAdded":false,"expandedView":true,"filterIds":[2,3],
                "forYouTranslateTo":"de","forYouDoNotTranslate":["en"]}""",
        )
        assertEquals(FeedSettings(true, false, true, listOf(2, 3), "de", listOf("en")), settings)

        val categories = wire.decodeFromString<List<InterestCategory>>(
            """[{"id":1,"title":"News","emoji":null,"emojiDocumentId":7,"selected":true}]""",
        )
        assertEquals(listOf(InterestCategory(1, "News", null, 7, true)), categories)
    }

    // ---- spam and bots ----------------------------------------------------------------------

    @Test
    fun `reportNotSpam names the peer`() {
        assertEquals(
            """{"peer":{"peerHandle":6}}""",
            wire.encodeToString(ReportNotSpamPayload(PeerTarget(6))),
        )
    }

    @Test
    fun `setBotSettings sends only the settings that change`() {
        assertEquals(
            """{"settings":{"inlineMode":true,"inlinePlaceholder":"","noChats":false}}""",
            wire.encodeToString(
                SetBotSettingsPayload(
                    settings = BotSettings(inlineMode = true, inlinePlaceholder = "", noChats = false),
                ),
            ),
        )
    }

    @Test
    fun `every bot setting has the name the native side reads`() {
        val all = BotSettings(
            true, "p", true, 10, true, true, true, true, true, true, true, true, true, true, "m",
        )
        assertEquals(
            """{"bot":{"peerHandle":1},"settings":{"inlineMode":true,"inlinePlaceholder":"p",""" +
                """"inlineGeo":true,"inlineFeedback":10,"noChats":true,"chatHistory":true,""" +
                """"business":true,"canManageBots":true,"guestChat":true,"guard":true,""" +
                """"forumView":true,"forumCanManageTopics":true,"forumSidebar":true,""" +
                """"botToBotCommunication":true,"callbackMode":"m"}}""",
            wire.encodeToString(SetBotSettingsPayload(PeerTarget(1), all)),
        )
    }

    @Test
    fun `the profile widget payloads encode`() {
        assertEquals(
            """{"publicData":"p"}""",
            wire.encodeToString(EditProfileWidgetDataPayload("p")),
        )
        assertEquals(
            """{"publicData":"p","cacheTimeSeconds":60}""",
            wire.encodeToString(EditProfileWidgetDataPayload("p", 60)),
        )
        assertEquals(
            """{"user":{"peerHandle":7},"chatData":"c"}""",
            wire.encodeToString(EditProfileWidgetChatDataPayload(PeerTarget(7), "c")),
        )
        assertEquals(
            """{"bot":{"peerHandle":7},"hash":3}""",
            wire.encodeToString(GetProfileWidgetPublicDataPayload(PeerTarget(7), 3)),
        )
        assertEquals(
            """{"bot":{"peerHandle":7},"dataBase64":"AQID","withWallet":true}""",
            wire.encodeToString(GetProfileWidgetQueryAnswerPayload(PeerTarget(7), "AQID", true)),
        )
    }

    // ---- updates ----------------------------------------------------------------------------

    @Test
    fun `the profile widget updates decode`() {
        val query = wire.decodeFromString<Update>(
            """{"kind":"botProfileWidgetQuery","profileWidgetQuery":
                {"queryId":1,"userId":2,"queryType":"data","dataBase64":"AQID"}}""",
        )
        assertEquals(ProfileWidgetQueryUpdate(1, 2, "data", "AQID"), query.profileWidgetQuery)

        val data = wire.decodeFromString<Update>(
            """{"kind":"botProfileWidgetData","profileWidgetData":{"botId":4,"chatData":"c"}}""",
        )
        assertEquals(ProfileWidgetDataUpdate(4, "c"), data.profileWidgetData)
        assertNull(data.profileWidgetQuery)
    }

    @Test
    fun `a feed read update decodes its position and the counts it carries`() {
        val update = wire.decodeFromString<Update>(
            """{"kind":"feedRead","feedRead":{"filterId":3,"maxPosition":$positionJson,
                "unreadCount":8,"unreadMutedCount":null}}""",
        )
        val read = assertNotNull(update.feedRead)
        assertEquals(position, read.maxPosition)
        assertEquals(8, read.unreadCount)
        assertNull(read.unreadMutedCount)
        assertTrue(read.filterId == 3)
    }
}
