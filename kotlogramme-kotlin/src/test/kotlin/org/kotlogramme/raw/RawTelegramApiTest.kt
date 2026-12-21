package org.kotlogramme.raw

import com.github.badoualy.telegram.api.Kotlogram
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertTrue

class RawTelegramApiTest {
    @Test
    fun `bundled schema matches the advertised layer and contains core requests`() {
        val schema = RawTelegramApi.schema()

        assertEquals(RawTelegramApi.FORMAT, schema.format)
        assertEquals(Kotlogram.API_LAYER, schema.layer)
        assertEquals(RawTelegramApi.LAYER, schema.layer)
        assertTrue(schema.functions.size > 500)
        assertTrue(schema.constructors.size > 1_000)
        assertTrue(assertNotNull(RawTelegramApi.constructor("inputPeerUser")).constructorId != 0)
        assertTrue(assertNotNull(RawTelegramApi.method("messages.sendMessage")).constructorId != 0)
        assertTrue(assertNotNull(RawTelegramApi.method("auth.sendCode")).constructorId != 0)
    }

    @Test
    fun `raw requests retain their binary payload and optional data center`() {
        val request = RawRequest(byteArrayOf(1, 2, 3, 4), dataCenterId = 2)

        assertEquals(2, request.dataCenterId)
        assertTrue(request.body.contentEquals(byteArrayOf(1, 2, 3, 4)))
    }

    @Test
    fun `no argument requests use the constructor declared by the bundled schema`() {
        val method = assertNotNull(RawTelegramApi.method("help.getNearestDc"))
        val reader = TlReader(RawTelegramApi.encodeNoArgumentRequest(method.name))

        reader.constructor(method.constructorId)
        reader.requireFullyRead()
    }

    @Test
    fun `TL primitive codec preserves little endian values and byte-array framing`() {
        val encoded = TlWriter()
            .int(0x78563412)
            .long(0x0807060504030201)
            .boolean(true)
            .boolean(false)
            .string("raw")
            .vector(listOf(1, 2, 3)) { int(it) }
            .bytes(ByteArray(254) { it.toByte() })
            .toByteArray()
        val reader = TlReader(encoded)

        assertEquals(0x78563412, reader.int())
        assertEquals(0x0807060504030201, reader.long())
        assertTrue(reader.boolean())
        assertTrue(!reader.boolean())
        assertEquals("raw", reader.string())
        assertEquals(listOf(1, 2, 3), reader.vector { int() })
        assertTrue(reader.bytes().contentEquals(ByteArray(254) { it.toByte() }))
        reader.requireFullyRead()
    }

    @Test
    fun `dynamic raw codec derives flags and decodes schema declared responses`() {
        val request = RawTelegramApi.encodeRequest(
            "auth.sendCode",
            mapOf(
                "phone_number" to RawValue.StringValue("+12025550123"),
                "api_id" to RawValue.IntValue(1),
                "api_hash" to RawValue.StringValue("test-hash"),
                "settings" to RawValue.Object(
                    "codeSettings",
                    mapOf("allow_flashcall" to RawValue.BooleanValue(true)),
                ),
            ),
        )
        val requestReader = TlReader(request)
        requestReader.constructor(assertNotNull(RawTelegramApi.method("auth.sendCode")).constructorId)
        assertEquals("+12025550123", requestReader.string())
        assertEquals(1, requestReader.int())
        assertEquals("test-hash", requestReader.string())
        requestReader.constructor(assertNotNull(RawTelegramApi.constructor("codeSettings")).constructorId)
        assertEquals(1, requestReader.int())
        requestReader.requireFullyRead()

        val response = TlWriter()
            .constructor(assertNotNull(RawTelegramApi.constructor("nearestDc")).constructorId)
            .string("AT")
            .int(2)
            .int(1)
            .toByteArray()
        assertEquals(
            RawValue.Object(
                "nearestDc",
                mapOf(
                    "country" to RawValue.StringValue("AT"),
                    "this_dc" to RawValue.IntValue(2),
                    "nearest_dc" to RawValue.IntValue(1),
                ),
            ),
            RawTelegramApi.decodeResponse("help.getNearestDc", response),
        )
    }

    @Test
    fun `the bundled manifest and the facade report layer 237`() {
        assertEquals(237, RawTelegramApi.LAYER)
        assertEquals(237, Kotlogram.API_LAYER)
    }

    @Test
    fun `layer 237 adds feeds, spam corrections, channel news, bot settings and profile widgets`() {
        listOf(
            "feed.getFeed",
            "feed.readFeed",
            "feed.getForYou",
            "feed.likePost",
            "feed.dislikePost",
            "feed.getSettings",
            "feed.setForYouSettings",
            "feed.getInterestCategories",
            "feed.getHiddenChannels",
            "feed.setChannelHidden",
            "messages.reportNotSpam",
            "channels.editChannelNews",
            "bots.setBotSettings",
            "bots.editProfileWidgetData",
            "bots.editProfileWidgetChatData",
            "bots.getProfileWidgetPublicData",
            "bots.getProfileWidgetQueryAnswer",
        ).forEach { assertNotNull(RawTelegramApi.method(it), "missing Layer-237 method $it") }
        listOf(
            "feedPosition",
            "feedSettings",
            "feed.feedMessages",
            "feed.forYouFeed",
            "feed.hiddenChannels",
            "updateReadFeed",
            "updateBotProfileWidgetQuery",
            "updateBotProfileWidgetData",
        ).forEach { assertNotNull(RawTelegramApi.constructor(it), "missing Layer-237 constructor $it") }

        // Signatures that changed with the layer.
        assertTrue("for_news:flags.0?true" in assertNotNull(RawTelegramApi.method("channels.joinChannel")).parameters)
        assertTrue("spam:flags.7?true" in assertNotNull(RawTelegramApi.constructor("dialog")).parameters)

        // The optional flag of channels.joinChannel leaves a zero flags word when it is absent.
        val request = TlReader(
            RawTelegramApi.encodeRequest(
                "channels.joinChannel",
                mapOf("channel" to RawValue.Object("inputChannelEmpty", emptyMap())),
            ),
        )
        request.constructor(assertNotNull(RawTelegramApi.method("channels.joinChannel")).constructorId)
        assertEquals(0, request.int())
        request.constructor(assertNotNull(RawTelegramApi.constructor("inputChannelEmpty")).constructorId)
        request.requireFullyRead()
    }

    @Test
    fun `layer 234 adds forum topic filters, bot invitations, transcription models and compose styles`() {
        listOf(
            "messages.inviteUsersToBot",
            "messages.getTranscriptionModels",
            "aicompose.setChatStyle",
            "payments.buyStarGiftOnchain",
            "payments.sendStarGiftOnchainOffer",
        ).forEach { assertNotNull(RawTelegramApi.method(it), "missing Layer-234 method $it") }

        // messages.getForumTopics changed its constructor id and gained two filters.
        val topics = assertNotNull(RawTelegramApi.method("messages.getForumTopics"))
        assertTrue("icon_emoji_id:flags.1?long" in topics.parameters)
        assertTrue("closed:flags.2?Bool" in topics.parameters)

        listOf(
            "inputAiComposeStyle",
            "transcriptionModel",
            "messageActionBotInvite",
            "messageActionStarGiftOnchainOffer",
            "walletOnchainGiftActionBuy",
            "payments.starGiftOnchainOfferTx",
        ).forEach { assertNotNull(RawTelegramApi.constructor(it), "missing Layer-234 constructor $it") }

        // Constructors whose ids moved with the layer.
        assertTrue("topics:flags.0?Vector<ForumTopic>" in assertNotNull(RawTelegramApi.constructor("messages.dialogs")).parameters)
        assertTrue("last_msg_id:flags.1?int" in assertNotNull(RawTelegramApi.constructor("updateChannelTooLong")).parameters)
        assertTrue("bot_inviter_id:flags.19?long" in assertNotNull(RawTelegramApi.constructor("peerSettings")).parameters)
        assertTrue("top_icons:flags.1?Vector<long>" in assertNotNull(RawTelegramApi.constructor("messages.forumTopics")).parameters)

        // A request whose only argument is a plain int encodes it right after the constructor id.
        val request = TlReader(RawTelegramApi.encodeRequest("messages.getTranscriptionModels", mapOf("version" to RawValue.IntValue(5))))
        request.constructor(assertNotNull(RawTelegramApi.method("messages.getTranscriptionModels")).constructorId)
        assertEquals(5, request.int())
        request.requireFullyRead()
    }

    @Test
    fun `layer 233 from grammers 0_12_0 adds bot widgets, forum sidebar and audio transcription`() {
        // The bundled manifest is a later layer; everything layer 233 introduced is still in it.

        // New requests and the changed channels.toggleForum signature.
        listOf(
            "messages.getBotWidgetQueryAnswer",
            "messages.setBotWidgetQueryAnswer",
            "messages.editMessageWidgetData",
            "messages.editInlineBotMessageWidgetData",
            "messages.editWidgetData",
            "messages.getWidgetPublicData",
            "messages.transcribeAudioFile",
            "messages.getTranscriptionLangs",
        ).forEach { assertNotNull(RawTelegramApi.method(it), "missing Layer-233 method $it") }
        assertTrue("sidebar:Bool" in assertNotNull(RawTelegramApi.method("channels.toggleForum")).parameters)

        // New constructors: widget media/updates, the forum sidebar flag and the user wallet.
        listOf(
            "inputMediaWidget",
            "inputMediaWidgetId",
            "messageMediaWidget",
            "updateEditForumTopic",
            "updateBotWidgetQuery",
            "updateMessageWidgetData",
            "updateTranscribedAudioFile",
            "inputBotInlineMessageWidget",
            "botInlineMessageWidget",
            "widgetQueryTypeData",
            "userWallet",
            "messages.botWidgetQueryAnswer",
            "messages.widgetPublicData",
        ).forEach { assertNotNull(RawTelegramApi.constructor(it), "missing Layer-233 constructor $it") }
        assertTrue("forum_sidebar:flags2.22?true" in assertNotNull(RawTelegramApi.constructor("user")).parameters)
        assertTrue("forum_sidebar:flags2.23?true" in assertNotNull(RawTelegramApi.constructor("channel")).parameters)

        // A request with only optional parameters encodes its flags word as zero...
        val request = TlReader(RawTelegramApi.encodeRequest("messages.getTranscriptionLangs", emptyMap()))
        request.constructor(assertNotNull(RawTelegramApi.method("messages.getTranscriptionLangs")).constructorId)
        assertEquals(0, request.int())
        request.requireFullyRead()

        // ...and a new Layer-233 response type decodes through the dynamic codec.
        val body = TlWriter()
            .constructor(assertNotNull(RawTelegramApi.constructor("messages.widgetPublicDataNotModified")).constructorId)
            .int(60)
            .toByteArray()
        assertEquals(
            RawValue.Object("messages.widgetPublicDataNotModified", mapOf("period" to RawValue.IntValue(60))),
            RawTelegramApi.decodeResponse("messages.getWidgetPublicData", body),
        )
    }
}
