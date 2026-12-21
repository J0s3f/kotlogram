package com.github.badoualy.telegram.api

import kotlinx.serialization.json.Json
import org.kotlogramme.protocol.FeedPosition
import org.kotlogramme.protocol.FeedReadUpdate
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue
import org.kotlogramme.protocol.FeedPage as BridgeFeedPage
import org.kotlogramme.protocol.ForYouFeed as BridgeForYouFeed
import org.kotlogramme.protocol.HiddenChannelsPage as BridgeHiddenChannelsPage
import org.kotlogramme.protocol.Update as BridgeUpdate

/** Projection tests: a native feed document to the types [FeedApi] returns. */
class FeedCompatibilityTest {
    private val json = Json { ignoreUnknownKeys = true }

    @Test
    fun `a feed page keeps its settings, positions and posts`() {
        val page = json.decodeFromString<BridgeFeedPage>(
            """{"settings": $SETTINGS, "maxPosition": $POSITION, "minPosition": null,
                "readMaxPosition": $POSITION, "posts": [$POST]}""",
        ).toCompatibility()

        assertEquals(listOf(2), page.settings.filterIds)
        assertEquals(FeedPosition(1_700_000_000_000, 7, "channel", 9), page.maxPosition)
        assertEquals(page.maxPosition, page.readMaxPosition)
        assertNull(page.minPosition)
        val post = page.posts.single()
        assertEquals("A Channel", post.peer?.name)
        assertEquals("hello", post.text)
        assertTrue(post.hasMedia)
        assertEquals(77L, post.groupedId)
        assertEquals(1000, post.viewCount)
    }

    @Test
    fun `a post's position continues the feed from it`() {
        val post = FeedPost(null, 7, "channel", 9, 1_700_000_000_000, "hello")
        assertEquals(FeedPosition(1_700_000_000_000, 7, "channel", 9), post.position)
    }

    @Test
    fun `the for you feed keeps the kind of every item`() {
        val feed = json.decodeFromString<BridgeForYouFeed>(
            """{"recommendationId": 5, "items": [
                {"kind": "post", "posts": [$POST]}, {"kind": "album", "posts": [$POST, $POST]},
                {"kind": "interestCategories", "posts": []}]}""",
        ).toCompatibility()

        assertEquals(5L, feed.recommendationId)
        assertEquals(
            listOf("post" to 1, "album" to 2, "interestCategories" to 0),
            feed.items.map { it.kind to it.posts.size },
        )
    }

    @Test
    fun `hidden channels keep a peer that can be shown again`() {
        val page = json.decodeFromString<BridgeHiddenChannelsPage>(
            """{"count": 3, "nextOffset": "o",
                "channels": [{"peer": $PEER, "hiddenAt": 1700000000000}]}""",
        ).toCompatibility()

        assertEquals(3, page.count)
        assertEquals("o", page.nextOffset)
        val channel = page.channels.single()
        assertEquals("A Channel", channel.peer.name)
        assertEquals(1_700_000_000_000, channel.hiddenAt)
    }

    @Test
    fun `the new updates reach the typed update`() {
        val read = json.decodeFromString<BridgeUpdate>(
            """{"kind": "feedRead", "feedRead": {"filterId": 3, "maxPosition": $POSITION}}""",
        ).toTypedCompatibility()
        assertEquals(
            FeedReadUpdate(3, FeedPosition(1_700_000_000_000, 7, "channel", 9)),
            read.feedRead,
        )

        val query = json.decodeFromString<BridgeUpdate>(
            """{"kind": "botProfileWidgetQuery", "profileWidgetQuery":
                {"queryId": 1, "userId": 2, "queryType": "data", "dataBase64": ""}}""",
        ).toTypedCompatibility()
        assertEquals(1L, query.profileWidgetQuery?.queryId)

        val data = json.decodeFromString<BridgeUpdate>(
            """{"kind": "botProfileWidgetData", "profileWidgetData": {"botId": 4, "chatData": "c"}}""",
        ).toTypedCompatibility()
        assertEquals("c", data.profileWidgetData?.chatData)
        assertNull(data.feedRead)
    }

    private companion object {
        const val PEER = """{"nativeHandle": 12, "id": -1000007, "kind": "channel",
            "username": "channel", "name": "A Channel", "usernames": [], "isMegagroup": null,
            "hasPhoto": false, "permissions": null}"""
        const val POSITION =
            """{"date": 1700000000000, "peerId": 7, "peerKind": "channel", "messageId": 9}"""
        const val SETTINGS = """{"excludeArchive": false, "openAdded": true, "expandedView": false,
            "filterIds": [2], "forYouTranslateTo": null, "forYouDoNotTranslate": []}"""
        const val POST = """{"peer": $PEER, "peerId": 7, "peerKind": "channel", "messageId": 9,
            "date": 1700000000000, "text": "hello", "hasMedia": true, "groupedId": 77,
            "viewCount": 1000}"""
    }
}
