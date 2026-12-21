# Layer 237 facade: design

Scope: update to the grammers revision that carries TL layer 237 and give the additions of layers 235 to
237 that suit a client library a typed Kotlin facade. grammers has no typed helpers for any of them, so
every operation is a native handler that builds the layer's own request.

The pinned revision is `b2840bdc1db78047a874ea9dab8996b566097bc4`, two commits after the one behind layer
234: the layer-237 schema and a fix for albums that contain a single media, which are now sent as an
ordinary message. The bundled raw schema is `telegram-layer-237.json`.

## In scope (19 operations)

| Kotlin | Operation | Layer request |
|---|---|---|
| `feedGetFeed` | `getFeed` | `feed.getFeed` |
| `feedReadFeed` | `readFeed` | `feed.readFeed` |
| `feedGetForYou` | `getForYouFeed` | `feed.getForYou` |
| `feedLikePost` / `feedDislikePost` | `rateFeedPost` | `feed.likePost` / `feed.dislikePost` |
| `feedGetSettings` | `getFeedSettings` | `feed.getSettings` |
| `feedSetSelectedTab` | `setFeedSelectedTab` | `feed.setSelectedTab` |
| `feedSetExpandedView` | `setFeedExpandedView` | `feed.setExpandedView` |
| `feedSetForYouSettings` | `setForYouLanguages` | `feed.setForYouSettings` |
| `feedGetInterestCategories` | `getFeedInterestCategories` | `feed.getInterestCategories` |
| `feedSetInterestCategories` | `setFeedInterestCategories` | `feed.setInterestCategories` |
| `feedGetHiddenChannels` | `getFeedHiddenChannels` | `feed.getHiddenChannels` |
| `feedSetChannelHidden` | `setFeedChannelHidden` | `feed.setChannelHidden` |
| `messagesReportNotSpam` | `reportNotSpam` | `messages.reportNotSpam` |
| `channelsEditChannelNews` | `editChannelNews` | `channels.editChannelNews` |
| `botsSetBotSettings` | `setBotSettings` | `bots.setBotSettings` |
| `botsEditProfileWidgetData` | `editProfileWidgetData` | `bots.editProfileWidgetData` |
| `botsEditProfileWidgetChatData` | `editProfileWidgetChatData` | `bots.editProfileWidgetChatData` |
| `botsGetProfileWidgetPublicData` | `getProfileWidgetPublicData` | `bots.getProfileWidgetPublicData` |
| `botsGetProfileWidgetQueryAnswer` | `getProfileWidgetQueryAnswer` | `bots.getProfileWidgetQueryAnswer` |

`TypedUpdate` gains `profileWidgetQuery` (`botProfileWidgetQuery`), `profileWidgetData`
(`botProfileWidgetData`) and `feedRead`; the raw bytes are kept next to each. `Dialog.spam` carries the new
flag of the layer's `dialog` and is filled by `messagesGetDialogsMeta`.

Rules the handlers enforce before any request:

- A page `limit` is between 1 and 100, and a feed position has a known peer kind and a date that fits the
  layer's 32-bit seconds.
- `offset` and `fromReadPosition` of `getFeed` exclude each other.
- `setBotSettings` needs at least one setting; a null one is not sent.
- The channel, bot and user arguments must be of that kind.

## Feed posts are not full messages

grammers builds its message type from a peer map that only its own requests can create, so an answer to a
request the bridge writes itself cannot become a full `Message`. A `FeedPost` therefore carries what a feed
shows (chat, id, date, text, media flag, album id, views), and `messagesGetMessages` fetches the rest.
Service and empty messages are left out.

## Out of scope

These stay behind `invokeRaw`: wallet staking and merged gift resale (money), SIM binding (`account.*SimBind*`,
which belongs to official apps on a phone), feed telemetry (`messages.reportFeedEvents`), sponsored feed
messages, `feed.translatePosts`, `messages.getVoipModels` and the `for_news` flag of `channels.joinChannel`.

## Tests

- Rust `ops/layer237_tests.rs`: payload decoding and defaults, exact request values, validation,
  projections, the three updates and routing.
- Kotlin `protocol/Layer237ProtocolTest`: exact JSON for every payload, decoding of the results.
- Kotlin `FeedCompatibilityTest`: the public feed types and the new `TypedUpdate` fields.
- Kotlin `RawTelegramApiTest`: the new methods and constructors and the changed signatures.
- The parity gates (`OperationParityTest`, Rust `ops/tests.rs`) cover the inventory.

The requests themselves need a live account and are not exercised by the automated suites.
