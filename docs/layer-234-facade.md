# Layer 234 facade: design

Scope: update to the grammers revision that carries TL layer 234 and give the layer-234 additions that
suit a client library a typed Kotlin facade. grammers has no typed helpers for any of them, so every
operation is a native handler that builds the layer's own request (`client.invoke(&tl::functions::...)`),
the way `widgets.rs` and `users.rs` do.

The pinned revision is `11e13a989a754f9cf01a798480a2e20ce9e5b1fd`, two commits after the one behind layer
233: the layer-234 schema and `TCP_NODELAY` on connections to Telegram. The bundled raw schema is
`telegram-layer-234.json`.

## What the layer changed for existing code

No bridge code needed to change. The constructor ids of `messages.getForumTopics`, the dialogs and
difference containers (they gained `topics`), `updateChannelTooLong` (`last_msg_id`, `last_msg_date`),
`peerSettings` (`bot_inviter_id`, `bot_owner_id`) and others moved, which is why the raw schema was
regenerated; grammers' own session and update code already follows them.

## In scope (4 operations)

| Operation | Layer request | Payload | Result |
|---|---|---|---|
| `getForumTopics` | `messages.getForumTopics` | `peer`, `query?`, `iconEmojiId?`, `closed?`, `offsetDate = 0` (ms), `offsetId = 0`, `offsetTopic = 0`, `limit = 50` | `ForumTopicsPage(count, orderByCreateDate, topIcons, topics)` |
| `inviteUsersToBot` | `messages.inviteUsersToBot` | `bot`, `users` | `OperationResult` |
| `getTranscriptionModels` | `messages.getTranscriptionModels` | `version = 0` | `List<TranscriptionModel(version, languages, documentId?)>` |
| `setChatAiStyle` | `aicompose.setChatStyle` | `peer`, `style?` = `AiComposeStyle(emojify, proofread, toLang?)` | `OperationResult` |

Rules the handlers enforce before any request:

- `limit` is between 1 and 100; an `offsetDate` that does not fit the layer's 32-bit seconds is refused.
- An empty `query` or `toLang` is not sent; `closed = false` asks for open topics only, `null` for both.
- `inviteUsersToBot` needs at least one user.
- `setChatAiStyle` with no style clears the chat's style. The `tone` of a style is not modelled
  (it needs the tone catalogue); it stays behind `invokeRaw`.
- Deleted topics are dropped from a page; `count` is still the server's total.

## Out of scope

The on-chain star gift trading requests (`payments.*StarGiftOnchain*`, `walletOnchainGiftAction*`) move
money and stay behind `invokeRaw`, like the wallet-carrying widget queries before them. The new
`messageActionBotInvite` and `peerSettings` fields are reachable through the raw API.

## Layering and tests

Same layering as every other domain (native `ops/layer234.rs`, Kotlin `Layer234.kt` protocol,
`Layer234Bridge`, `Layer234Api`, `native/operations.txt`). Tests written with the handlers:

- Rust `ops/layer234_tests.rs`: payload decode and defaults, exact request values for every filter,
  validation, projections (dates in milliseconds, deleted topics dropped, absent optional fields),
  routing.
- Kotlin `protocol/Layer234ProtocolTest`: exact JSON for every payload, decoding of every result.
- Kotlin `RawTelegramApiTest`: the layer-234 methods and constructors, the changed signatures and a
  request encoding.
- The parity gates (`OperationParityTest`, Rust `ops/tests.rs`) cover the inventory.
