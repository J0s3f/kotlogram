# Changelog

All notable changes to kotlogramme, the Kotlin/JVM facade for Telegram built on
[grammers](https://codeberg.org/Lonami/grammers) (tracked from its codeberg repository).

The release process is tag-driven: publishing a `v<version>` tag builds the bundled native
libraries, signs the artifact, creates a GitHub Release and publishes it to JitPack, and uploads to
Maven Central on a best-effort basis - Central enforces monthly publishing limits, so JitPack is the
recommended channel and Central is the fallback. See [`docs/publishing.md`](docs/publishing.md).

## Unreleased

## 0.9.20 - 2026-12-22

### Fixed

- `channelsResolvePeer` refused every monoforum (channel direct messages) id, from -4000000000000 to
  -2002147483649, because the range was written backwards.

## 0.9.19 - 2026-12-22

### Added

- **Layer 237 facade** (design in `docs/layer-237-facade.md`), nineteen new native operations:
  - Feeds: `feedGetFeed`, `feedReadFeed`, `feedGetForYou`, `feedLikePost`, `feedDislikePost`, the feed
    settings, interest categories and hidden channels.
  - `messagesReportNotSpam` and `channelsEditChannelNews`.
  - `botsSetBotSettings`, which changes inline mode, group access, business mode and other bot settings.
  - Widgets on a bot's profile: `botsEditProfileWidgetData`, `botsEditProfileWidgetChatData`,
    `botsGetProfileWidgetPublicData` and `botsGetProfileWidgetQueryAnswer`.
- `TypedUpdate` types three more updates: `profileWidgetQuery`, `profileWidgetData` and `feedRead`.
- `Dialog.spam`, filled by `messagesGetDialogsMeta`.

### Changed

- Update grammers to revision `b2840bdc1db78047a874ea9dab8996b566097bc4`. Telegram TL layer is now 237;
  the bundled raw schema was regenerated as `telegram-layer-237.json` and `Kotlogram.API_LAYER` reports 237.

### Fixed

- Sending an album that contains only one media could fail; it is now sent as a single message (from
  grammers).

## 0.9.18 - 2026-12-09

### Added

- **Layer 234 facade** (design in `docs/layer-234-facade.md`): `messagesGetForumTopics` (paged, with the
  new `closed` and `iconEmojiId` filters and the suggested `topIcons`), `messagesInviteUsersToBot`,
  `messagesGetTranscriptionModels` and `aicomposeSetChatStyle`. Four new native operations. The on-chain
  star gift requests stay behind `invokeRaw`.

### Changed

- Update grammers to revision `11e13a989a754f9cf01a798480a2e20ce9e5b1fd`. Telegram TL layer is now 234;
  the bundled raw schema was regenerated as `telegram-layer-234.json` and `Kotlogram.API_LAYER` reports
  234. Connections to Telegram now set `TCP_NODELAY`.

## 0.9.17 - 2026-11-21

### Added

- **Layer 233 facade** (design in `docs/layer-233-facade.md`): `channelsToggleForum` with the new
  `sidebar` argument; `messagesTranscribeAudioFile` and `messagesGetTranscriptionLangs`; widgets
  (`messagesSendWidget`, `messagesGetWidgetPublicData`, the three `...EditWidgetData` calls and the
  bot widget query answer calls, plus `InlineWidgetResult` for inline answers); and four newly typed
  updates on `TypedUpdate` (`forumTopicEdit`, `widgetQuery`, `widgetData`, `transcription`). Ten new
  native operations. Wallet-carrying widget query types stay behind `invokeRaw`.

### Security

- CI now refuses a JDK older than the Java4Shell fix (CVE-2026-114938: 17.0.21.1, 21.0.13.1, 25.0.5.1,
  27.0.1.1) and asks `setup-java` for the newest Temurin 17, because the runner served a cached,
  affected 17.0.21 build. The library itself bundles no JDK and is unaffected.

## 0.9.16 - 2026-11-21

### Changed

- Update grammers to 0.12.0 (revision `e61cf8585e1e9969ab81eda9fb4725a1500e2d86`). Telegram TL layer is
  now 233; the bundled raw schema was regenerated as `telegram-layer-233.json`. The layer adds bot
  widgets (`inputMediaWidget`, `messageMediaWidget`, `messages.getBotWidgetQueryAnswer` and friends),
  a forum sidebar flag on users and channels (`channels.toggleForum` takes a new `sidebar`
  argument), `updateEditForumTopic` and audio-file transcription. These are reachable through the
  raw API; no typed facade was added for them. Dependencies were refreshed with `cargo update`.

## 0.9.15 - 2026-10-29

### Added

- **Android support.** A new `kotlogramme-android` module produces an AAR with the Rust bridge
  cross-compiled for `arm64-v8a`, `armeabi-v7a`, `x86` and `x86_64`. The native libraries are
  built with the `release-shipped` profile (LTO and `codegen-units = 1`) and published beside the
  desktop jar on the GitHub Release and through JitPack as
  `com.github.J0s3f.kotlogram:kotlogram-android`. The AAR alone is enough: its POM pulls in the
  Kotlin/JVM classes artifact. `NativeLibraryLoader` already falls back to `System.loadLibrary`,
  which is how the AAR's libraries are loaded on Android. The desktop artifact is unchanged.

### Changed

- Update grammers to revision `1e31e73cd9797790905bbea82cd75adcbe6f1242`. HTML parse mode
  now accepts `<time datetime="..." data-format="...">` for Telegram formatted dates, and
  received messages and reply quotes preserve those dates in `htmlText`. Telegram TL layer is
  now 232; the bundled raw schema was regenerated.

## 0.9.11 - 2026-10-02

### Added

- **Paging cursors on the listing operations**, so a caller can walk a list page by page:
  `getDialogs`/`getDialogsMeta` take the `offsetPeer`/`offsetId`/`offsetDate` triple, and
  `getParticipants` and `iterProfilePhotos` take an index `offset`. `getHistory`, the searches,
  `getChatPhotos` and `getBlocked` already carried theirs.
- **An `all` flag on `getDialogs`, `getDialogsMeta`, `getChatPhotos`, `iterProfilePhotos` and
  `getBlocked`**, which walks the whole list in one call and wins over any cursor or limit. It exists
  because grammers exposes no cursor setter: a page beyond the first re-walks the iterator from the
  top, so paging deep is expensive and a page-by-page walk is quadratic, where `all` is one linear
  walk.

### Fixed

- **A cursor page of dialogs no longer comes back empty.** The page limit was applied to the iterator
  before the cursor was skipped, and grammers' `limit` caps the iterator's *total* yields, so the skip
  spent the page's whole budget and the next page was blank. The cursor is applied first and the page
  collected by hand, as the participant and profile-photo listings already did.

## 0.9.10 - 2026-10-02

### Fixed

- **The bundled raw-schema manifest is read as UTF-8 explicitly.** `RawTelegramApi` loaded
  `/raw/telegram-layer-229.json` through the JVM's default charset. That default is UTF-8 on JDK 18+,
  so nothing changes on a supported runtime, but the read no longer depends on `-Dfile.encoding`,
  which is the one switch that could have silently changed how the manifest was decoded.

## 0.9.9 - 2026-10-02

### Fixed

- **Emoji and other supplementary characters now survive the JNI boundary in both directions.**
  `GetStringUTFChars` hands strings over as Modified UTF-8 (CESU-8), where an astral-plane character
  is a surrogate pair spelled as two three-byte sequences that are invalid standard UTF-8. The
  conversion read those bytes through `JavaStr`'s `CStr` deref with a plain lossy decode, turning one
  emoji into six replacement characters; a live send through the CLI stored the replacements in
  Telegram and read them back mangled. Strings are now decoded with jni's own CESU-8 conversion,
  extracted into [decode_java_string] so three tests pin it: BMP text passes through unchanged, an
  astral character reassembles from its surrogate pair, and the `C0 80` spelling of the null
  character survives.

## 0.9.8 - 2026-10-02

### Added

- **Saved Messages is addressable as a peer.** Telegram's Saved Messages is not a special chat: it is
  the private chat with yourself, the peer the layer spells `inputPeerSelf`. It never appears in
  `messages.getDialogs`, so the existing dialog-scan path could not reach it, and
  `contacts.resolveUsername("me")` would look for a *user named* "me" instead. The new `getSelfPeer`
  operation returns the account's own peer, projected like any other so it registers a handle.

  A subtlety worth naming, because getting it wrong would have been silent: a peer is only spelled
  `inputPeerSelf` when it carries the `PeerId::self_user()` sentinel. Registering the account's real
  numeric id would have produced `inputPeerUser(self_id, hash)` instead - accepted by Telegram, but
  not the canonical form the spec describes. `resolve_peer` now swaps in the sentinel whenever the
  resolved peer is the account itself, and a test asserts the conversion.

## 0.9.7 - 2026-10-01

### Fixed

- **The native crate compiles without warnings.** Three distinct sources, all now silenced at the
  root rather than by blanket `allow`:

  - **19 `never used` warnings** from the operations inventory. Each `src/ops/*.rs` module declares a
    `pub(crate) const OPERATIONS` listing the operations it routes, and `ops/mod.rs` aggregates them
    into `INVENTORY` via `all_operations()`. Every reader of that chain is in `#[cfg(test)]` code, so a
    plain library build saw the whole inventory as dead. It is not dead: those tests are the drift gate
    that asserts every declared name routes, that names are unique, and that `native/operations.txt`
    matches the inventory - and `tools/generate_operations.py` scrapes the `OPERATIONS` blocks as source
    text to regenerate that shared Rust/Kotlin contract. One liveness root, not 19 defects, so the fix
    is `#[cfg_attr(not(test), allow(dead_code))]` on the three aggregating items and the 17 per-module
    constants rather than deleting any of it.

  - **21 `function pointer comparisons do not produce meaningful results`** warnings in the routing
    tests, which asserted `assert_eq!(route("x"), Some(handler as Handler))`. Portability for function
    pointers is not guaranteed by `==`, so they now use `std::ptr::fn_addr_eq`, which compares the
    addresses explicitly. The assertions were confirmed to still have teeth by mutating one to expect
    the wrong handler and checking that the test fails.

  - **One deprecation warning** surfaced only by CI's newer stable toolchain:
    `Atomic::<u64>::fetch_update` was renamed to `try_update`. The local toolchain was too old to emit
    it, which is a good argument for the `cargo test` step below.

- **The Rust unit tests now run in CI.** The `check` job built the native library and ran the JVM tests,
  but never `cargo test`, so the Rust half of the operations drift gate - the tests in
  `native/src/ops/tests.rs` that verify the inventory against the routed names and the committed
  `operations.txt` - never executed. Only the Kotlin `OperationParityTest` was enforcing the contract,
  which meant a Rust-side drift could reach `main` unflagged. `cargo test --profile release` now runs in
  `check`, on every push to `main` and every pull request, sharing the dependency build the job already
  performs.

## 0.9.6 - 2026-10-01

### Changed

- **The shipped native libraries are now built with `lto` and `codegen-units = 1`.** The six bundled
  native libraries are ~88 MiB raw and ~32 MB compressed, and they are almost the whole jar, so the
  compiler's inlining decisions are the dominant factor in the published size. Measured on the Windows
  x86_64 library these two flags shrink the compiled code by **31.9% raw and 24.2% packed**, and because
  code compresses less than symbol names do, most of that reaches the jar rather than being eaten by
  Deflate. Unlike UPX, which cannot pack the Linux or macOS libraries at all, this applies to every
  platform.

  They live in a named `release-shipped` profile rather than `[profile.release]`, so only the `native`
  job that produces the released libraries pays the cost. The `check` job runs on every push to main and
  every PR and builds the library purely so the JVM tests have something to load, and `cargo test` would
  otherwise pay it too; both stay on the default release profile.

  `strip` is deliberately not used: Cargo 1.77+ already strips debug info in release builds, and the
  shipped Windows libraries were confirmed to carry zero symbols and no `.debug_*` sections, so
  `strip --strip-all` removed exactly **0 bytes**. On Linux and macOS a symbol table does remain, but
  symbol names compress well, so stripping 22.9% of raw bytes would remove only about 8.8% of that
  library's jar contribution - while destroying stack traces for anyone diagnosing a crash inside the
  native code. `lto` and `codegen-units = 1` cost no debuggability at all: symbols and panic locations
  are unaffected and panics still unwind, so `catch_unwind` callers keep working.

  The cost is build time - clean release builds go from roughly 35 s to several minutes per target, and
  the macOS matrix entry builds two targets in one job. LTO is also memory-hungry.

## 0.9.5 - 2026-10-01

### Fixed

- **JitPack now serves a POM with its dependencies.** The POM JitPack published was generated by
  `mvn install:install-file -DgeneratePom=true`, which invents an empty POM with no `<dependencies>`
  section. A consumer resolving `com.github.J0s3f:kotlogram` therefore got the facade without
  `kotlin-stdlib` and failed at runtime with `NoClassDefFoundError: kotlin/jvm/internal/Intrinsics` -
  the same class of defect as the v0.6.0 artifact that resolved and compiled but carried no native
  libraries. The release now also attaches the POM Gradle generates from the publication, and
  `jitpack.yml` installs that instead of inventing one. Verified with a Maven consumer project in a
  clean Podman container: it resolved `com.github.J0s3f:kotlogram:0.9.5` from JitPack and ran.

- **The `publish-jitpack` step no longer fails the release when JitPack throttles it.** It polled the
  artifact path 60 times at 20-second intervals, and JitPack rate-limits repeated requests per
  repository and version, so every attempt returned `429` and the job failed for a condition its own
  loop had caused. It now requests the build once and checks six times, three minutes apart, handles
  `429` distinctly from `404`, and reports the outcome in the job summary rather than failing. JitPack
  mirrors an artifact the GitHub Release already carries in full, so a throttled mirror must not turn
  a good release red - the same reasoning that makes `publish-central` best effort.

## 0.9.4 - 2026-10-01

### Fixed

- **dtolnay/rust-toolchain is back on `@stable`.** 0.9.3 pinned it to `@v1` in the Node 24 sweep,
  which failed every job at its first step with `'toolchain' is a required input`. The reason is a
  difference between the action's branch and its release tag: on the `stable` branch the `toolchain`
  input has `default: stable`, while on the `v1` tag it is `required: true` with **no default**, so
  nothing supplies it. The action is composite (`runs.using: composite`), so it never ran on Node and
  was never affected by the Node 20 removal - the pin was both unnecessary and breaking. It is
  reverted, with a comment saying why.

### Note

- `v0.9.3` was tagged and its workflow failed before `package`, so nothing was published to Central,
  JitPack or as a GitHub Release. This release carries the same changes plus the fix above. The other
  action bumps from 0.9.3 are unchanged and still untested in a real run.

## 0.9.3 - 2026-10-01

### Changed

- **CI actions moved off Node 20**, which GitHub removed from its runners on 23 September 2026. Every
  pinned action in `.github/workflows/build.yml` is bumped to a release whose `action.yml` declares
  `runs.using: node24`: `actions/checkout` v4 to v7.0.1, `actions/setup-java` v4 to v6.0.1,
  `actions/upload-artifact` v4 to v7.0.1, `actions/download-artifact` v4 to v8.0.1, `gradle/actions`
  v4 to v6.4.0 and `Swatinem/rust-cache` v2 to v2.9.2; `dtolnay/rust-toolchain` moves from the
  `stable` branch ref to v1. `gradle/actions` and `dtolnay/rust-toolchain` are composite actions, so
  they never ran on a Node runtime. No step logic, runner label, trigger or job name changed.
- **The release pipeline is more parallel.** `publish-central` no longer waits for `package` - it reads
  only the native artifacts and builds and publishes the jar itself, so it now runs alongside packaging
  instead of after it. `github-release` no longer waits for `publish-central` at all: it reads nothing
  from that job and its failure was already tolerated, so the release is no longer serialized behind a
  best-effort step. `publish-jitpack` still waits for `github-release`, because it downloads the jar
  from that release.
- **The JitPack download retries.** A tag push triggers both the Actions run that creates the release and
  JitPack's build of that tag, so JitPack can ask for the jar before the release exists - which is what
  failed `v0.9.2`. `jitpack.yml` now waits for the asset, up to about ten minutes, instead of failing on
  the first 404. Note the packaging file is read from the tagged commit, so this applies to tags cut from
  this commit onward, not to earlier ones.

## 0.9.2 - 2026-10-01

### Fixed

- **The JitPack build works.** 0.9.1 carried a `jitpack.yml` that failed twice over: JitPack's `VERSION`
  is the whole tag, so the download URL doubled the `v` and 404'd, and JitPack's curl predates
  `--fail-with-body`, so the first request aborted before anything ran. Both are fixed, and the version
  is stripped for the download while the coordinate a consumer writes stays bare. 0.9.1 itself remains
  published on Maven Central and signed on its GitHub Release; JitPack simply never built it, which is
  why this release exists.
- The JitPack build no longer ends with `AFTER_INSTALL_CMD: unbound variable` and `Exit code: 1`.
  JitPack's own `/script/buildit.sh` reads that variable without a default; it is now defined in
  `jitpack.yml` as a no-op, so a build reports success rather than publishing artifacts under a red
  status.

### Changed

- The docs no longer claim the detached signature is served from JitPack. It is not, and the evidence is
  recorded in the 0.9.1 entry above and in [`docs/publishing.md`](docs/publishing.md). The signature is
  a GitHub Release asset; a JitPack consumer fetches it from there.
- Pre-rewrite tags (`0.0.1`-`0.0.6`, `1.0.0-RC1`-`RC3`) were deleted from the repository. They sorted
  above the `v0.x` series, so JitPack would have presented a 2017 artifact as the newest version.

## 0.9.1 - 2026-10-01

### Changed

- **JitPack is now the recommended install channel**, with Maven Central as a fallback. Central
  enforces monthly publishing limits, so a release can be refused for reasons unrelated to the release
  itself; JitPack has no such limits and always serves the latest version. The coordinates differ
  because JitPack derives them from the repository name: `com.github.J0s3f:kotlogram` against
  Central's `io.github.j0s3f:kotlogramme`. 0.9.0 itself is unchanged - this release carries no API
  change, and exists so the signed artifact and the JitPack packaging are available under a tag that
  contains them.

### Added

- The release jar is published with a **detached PGP signature**. JitPack does not sign artifacts, so
  the signature is produced by CI and shipped beside the artifact, on the GitHub Release as
  `kotlogramme-<version>.jar.asc` with the public key alongside it. The signing key is
  `D9F6 1805 A116 AB0A DB93 B750 66E5 BB1B 6FF3 C341`.

  *Corrected in 0.9.2:* this entry originally claimed the signature was also served from the JitPack
  repository at the same path. It is not. Writing the `.asc` into `~/.m2/repository` during the JitPack
  build was tried, and the build log shows JitPack's published artifact set still contained only the
  jar, the pom and the pom's md5/sha1. **JitPack cannot serve the signature for this artifact**, so it
  stays a GitHub Release asset.

## 0.9.0 - 2026-10-01

### Added

- A reply now projects the text it quotes: `Message.quote` carries the quoted `text`, the formatting
  `entities` on it, and the same text rendered as `htmlText` and `markdownText` by grammers, grouped
  into one value so a caller drawing the quoted line reads one object. It is `null` when the message
  is not a reply and when the reply header carries no quoted text - a reply to a deleted message, a
  scheduled or service reply, and a reply to a story all arrive that way - never four empty strings.
  The entities are read from the layer's `messageReplyHeader`, whose offsets already count from the
  start of the quoted text.
- `StickersApi.messagesInstallStickerSet(shortName, id, accessHash, archived)` and
  `messagesUninstallStickerSet(...)` install, archive and remove a sticker set, the last two of them
  named exactly as `messagesGetStickerSet` names a set. Archiving is the same call with
  `archived = true`, which is the layer's own toggle. The install answer is
  `StickerSetInstall(installed, archivedSets)`: this layer's success constructor is empty, so a plain
  install reports that it happened and names no set, and only an archive lists the sets it archived.
- `AccountApi.accountGetNotifySettings(scope, peer, topMsgId)` and
  `accountUpdateNotifySettings(scope, peer, topMsgId, settings)` read and write the notification
  settings of one scope. `AccountNotifyScope.Account` asks for the account-wide settings, which
  Telegram spells as the logged-in user; `Peer`, `ForumTopic` and `Community` address one chat,
  `Users`, `Chats` and `Broadcasts` need no peer. `PeerNotifySettings` carries the preview and silent
  flags, the mute expiry, the per-platform sound (Telegram's own `default`, `none`, local-file and
  ringtone constructors) and the story flags, and the answer echoes the scope because Telegram's does
  not. `NotifySettings` writes only the fields it is given, so one setting can change without
  resetting the rest.
- `UpdatesApi.startUpdateLoop(callback, pollTimeoutMillis, onError)` runs the legacy
  `UpdateCallback` on a background thread, which is what closes the one gap the facade had against
  Kotlogram's registered-handler shape. `stopUpdateLoop()` joins it and `isUpdateLoopRunning()`
  reports whether it is live; a second `startUpdateLoop` reports false instead of adding a second
  reader to the shared stream. The loop polls in a short 250 ms wait rather than the 30 s
  `dispatchNextUpdate` default, so a stop costs one poll instead of half a minute, and the thread is
  a daemon, so a forgotten loop cannot hold a host's shutdown open. A callback that throws ends the
  loop and its cause is kept in `updateLoopFailure()` and handed to `onError`, or printed by the
  thread's uncaught-exception handler when no handler was supplied. `close()` stops the loop before
  the session goes away.
- The `chatlists.*` sharing and sync surface, which grammers exposes no high-level API for: a folder
  can be exported as a joinable invite (`chatlistsExportChatlistInvite`), its invites listed, looked
  up, edited and deleted, and a joined folder's updates can be read, joined, hidden or left
  (`chatlistsGetChatlistUpdates`, `chatlistsJoinChatlistUpdates`, `chatlistsHideChatlistUpdates`,
  `chatlistsGetLeaveChatlistSuggestions`, `chatlistsLeaveChatlist`). An invite lookup keeps the
  layer's two answers apart - a still-unjoined invite carries its title and roster, one already
  joined names the folder and sorts the peers - and the `Updates`-returning calls project the chats
  they touched alongside an acknowledgement. 116 operations.

### Fixed

- An update read that times out no longer loses the update it was waiting for. grammers' update
  stream takes a batch off its channel and only then resolves the batch's peers, so a wait that
  ended in that window had already consumed the batch and dropped it for good;
  `getNextUpdate`, `getNextTypedUpdate` and `getNextRawUpdate` now read from a background pump that
  owns the stream, awaits every poll to completion and buffers the result, and a caller that gives
  up leaves the update waiting for the next call.

### Changed

- `syncUpdateState` is carried out by the pump between two polls, because grammers lends the stream
  immutably only for that call while a poll holds it mutably. It waits for the next update to arrive
  and reports an error after 30 seconds instead of blocking a JVM thread until Telegram speaks.

## 0.8.0 - 2026-10-01

### Added

- `FilesApi.uploadStream` is now genuinely incremental: the bytes cross a bounded native channel to
  grammers as they are read, instead of being collected in one `Vec<u8>` until the finish call, so
  the memory an upload holds is a few chunks whatever the file size. It takes the stream's total
  `size` and an optional `onProgress` callback, because grammers has to know the size before it can
  send the first part.
- `FilesApi.uploadProgressBegin(total)` and `FilesApi.uploadProgress(handle)` report an upload while
  it runs: bytes sent, the total, elapsed milliseconds and the average bytes per second, which is
  the shape a terminal render loop polls. `uploadFile(path)` and a path `MediaApi.mediaSend` accept
  an optional `progressHandle` from `uploadProgressBegin` and count their local file into it through
  the same counting reader, so a path upload can be observed from another thread although its own
  call blocks.

### Changed

- `FilesApi.uploadStream` takes the stream's total `size`. The previous three-argument form could
  not report progress and buffered the whole file; a caller moves by passing the size it already
  knows (a file's length, or an HTTP `Content-Length`).

## 0.7.0 - 2026-09-30

### Added

- received messages now carry their formatting entities and their rendered text: `Message.entities`
  exposes each entity's `type`, `offset`, `length` and the extra its kind carries (`url`, `userId`,
  `language` or `customEmojiId`), and `Message.htmlText` / `Message.markdownText` are the same text
  rendered by grammers. A terminal client can now tell bold from plain, and an entity read back can
  be handed straight to a send or edit.
- `UsersApi.usersGetUsers(ids)` - resolves numeric user ids to accounts, the missing half that turns
  a message's bare `viaBotId` into the bot behind it. The answer reuses the contacts projection
  (`User` plus a registered peer), deduplicates repeated ids and omits an id Telegram does not
  resolve. grammers has no typed users-by-id helper, so the operation builds the layer's
  `users.GetUsers` request directly, filling each id's access hash from the session cache. 99
  operations.

## 0.6.0 - 2026-09-30

### Changed

- `Media.kind` now names a received document by what it carries: `animation` when it is animated,
  `video` for a `video/*` MIME type, `audio` for `audio/*`, and `document` otherwise. The layer
  reports `messageMediaDocument` for all of them, so a video used to arrive as `document` and a
  terminal client could not tell a 43-minute video from a text file. The send-side kinds
  (`photo`/`document`/`file`/`video`) are unchanged.

## 0.5.0 — 2026-09-30

### Added

- `MediaKind.VIDEO` on `MediaApi.mediaSend` — sends a local file as a **streamable video**. Telegram
  plays a video in place only when the document carries a `DocumentAttributeVideo` with
  `supports_streaming`, and grammers' `photo`/`document`/`file` builders cannot add attributes, so
  the video document is always built raw. `durationSeconds`, `width` and `height` describe it, and
  default to 0 when the caller does not know them.

## 0.4.0 — 2026-09-30

### Added

- `StickersApi.messagesSendSticker(peer, shortName | id/accessHash, index, …)` — sends one sticker
  of a set. The set is fetched first and the document at `index` becomes the layer's
  `inputMediaDocument`, file reference and all, exactly as grammers' own `Media::to_raw_input_media`
  does, so the reference never crosses the JSON boundary where it would go stale. 98 operations.

## 0.3.0 — 2026-09-30

### Added

- `ChatsApi.channelsInviteToChannel(peer, user)` — adds a member to a channel, supergroup or basic
  group. The facade could join, leave, list and kick but nothing added a member, which the live-test
  client hit immediately. grammers has no invite method, so the layer's requests are written
  directly (`channels.InviteToChannel` / `messages.AddChatUser`) with the same peer-kind branching
  the banned-rights path uses. 97 operations.

### Fixed

- Dialog folders no longer fail with `CHANNEL_PRIVATE` when a folder references a channel the
  account cannot access; the projection skips the peer it cannot resolve instead of losing the whole
  listing.

## 0.2.0 — 2026-09-30

Second release. It keeps the 0.1.0 parity surface, adds the post-parity feature work below, and
aligns the raw API to Telegram TL layer 229. Ninety-six native operations, each reachable from
Kotlin.

### Bridge

- Per-domain bridge split under `org.kotlogramme` with one `@Operation`-annotated interface per
  domain, a shared `Transport`, and a drift gate that keeps `native/operations.txt`, the Rust
  dispatcher and the Kotlin annotations identical.
- The Kotlogram-shaped facade in `com.github.badoualy.telegram.api` now composes all eleven
  domains (`AuthApi`, `MessagesApi`, `ChatsApi`, `DialogsApi`, `UpdatesApi`, `MediaApi`,
  `FilesApi`, `InlineApi`, `ActionsApi`, `MarkupApi`, `RawApi`).
- Rich entity projections: `User` (27 fields), `Message` (24), `Peer` (10), `Dialog` (9),
  `Participant` (11), flat `Media` with a `kind` discriminator, `ChatPermissions`,
  `ChatRestrictions`, typed update payloads with update state and the raw TL update, reply
  markups with every button kind, and dialog metadata.
- `Transport.decode` accepts a bare JSON `null` as a document, so null results (`getPinnedMessage`,
  `getReplyMarkup`) round-trip instead of surfacing as errors.

### Auth and identity

- `authLogOut`, the full `getAccountIdentity` (account plus data centre) and `getDataCentreId`.

### Messages

- History paging and totals, search with filters, date bounds and `sentBySelf`, global search with
  totals, reply-to resolution, and chat photos via the chat-photos message filter.

### Media and files

- Typed media send (`mediaSend`, `mediaSendUrl`, `mediaCopy`) with plain/HTML/Markdown captions,
  spoiler, MIME override, self-destructing TTL, `invertMedia` and scheduling.
- `downloadMedia`, chunked `downloadMediaChunk` (with seek-by-`skipChunks`), `uploadFile` metadata
  and `getProfilePhotos`. The `html`/`markdown` grammers features are enabled and `mime_guess`
  added for the spoiler path.

### Chats and dialogs

- Participant permissions, banned/admin rights (`channelsEditBanned`, `channelsEditAdmin`),
  invite-link accept and parse, `channelsResolvePeer` by Bot API id, and participant filters with
  totals.
- Dialog metadata off the raw layer payload, dialog totals and `messagesClearMentions`.

### Updates, inline, markup and actions

- `getNextTypedUpdate` / `getNextRawUpdate` / `syncUpdateState` and the on-demand
  `dispatchNextUpdate` through the legacy `UpdateCallback`, which is now also available as a
  background loop (`startUpdateLoop` / `stopUpdateLoop`).
- `inlineQuery`, `answerCallbackQuery`, `answerInlineQuery`, `editInlineMessage`.
- The four reply-markup builders and reading a message's markup.
- Chat actions (`actionsSendChatAction`, `actionsCancelChatAction`) and the service action of a
  message.

### Reliability

- Rust wire-contract tests and Kotlin projection tests on both sides of every projection.
- The seven frozen JNI export names are regression-tested against the release DLL.
- The live integration test gained a media/file round-trip scenario (opt-in, not run in CI).

### Post-parity feature work

- **Chat rights, full round-trip.** All Layer-229 admin and ban flags are projected and written; the
  rights the grammers builders cannot set go through raw `channels.EditBanned` / `channels.EditAdmin`
  (or the basic-group `messages.EditChatAdmin` / `DeleteChatUser`), merging the current rights via
  `channels.GetParticipant`.
- **Reply markups can finally be sent.** A shared `MarkupSpec` is accepted by every send payload
  (`messagesSendMessage`, `messagesSendFile`, `mediaSend`, `mediaSendUrl`, `mediaCopy`) and both
  edits, with `ReplyMarkup.asSpec()` to send a markup read off another message.
- **Full edit parity.** `messagesEditMessage` and `editInlineMessage` carry text, parse modes,
  explicit entities, reply markup, media replacement (path / URL / copy of another message) and TTL.
- **Richer messages.** `Message` gained forward and reply headers, restriction reasons, the embedded
  service action and reply markup, and full peer/sender objects.
- **Guest chats.** The `GuestChatQuery` update is projected and `answerGuestChatQuery` answers it
  with `messages.SetBotGuestChatResult`.
- **Inline.** `sendInlineBotResult` sends a chosen result; the query page reports `switchPm`,
  `switchWebview` and the text a result would post; `answerInlineQuery` gained media results
  (photo/gif/video/voice/document) beside articles.
- **Uploads.** `uploadBytes` and the `uploadStreamBegin`/`Chunk`/`Finish` trio upload from memory or
  a stream, and every send references an upload by `fileHandle` instead of re-reading a path.
- **Typed raw families.** `ContactsApi`, `AccountApi`, `FoldersApi` and `StickersApi` expose the
  operations grammers has no high-level API for — contacts and blocking, profile/username/status,
  authorizations, password settings and privacy rules, dialog filters, and sticker-set reads — as
  typed operations over the TL layer.

### Fixes

- The raw-API contract now matches the pinned grammers revision: the bundled
  `kotlogram-raw-schema/v1` manifest is Layer 229, and `Kotlogram.API_LAYER` and
  `RawTelegramApi.LAYER` report the same value. The CI schema-drift gate now locates `api.tl`
  under the git checkout, because the old `registry/src` path no longer applies now that
  grammers is a git dependency.

### Notes and known limitations

- The bridge tracks grammers' codeberg repository rather than a crates.io version, because grammers
  is developed there and releases are cut rarely. The three grammers crates are pinned to rev
  `42d4b51059524cf7c8c9a07745a1071057fa1526` for reproducible builds.
- The historical generated Layer-66 TL API is not recreated; a versioned raw API
  (`RawTelegramApi`) is the escape hatch for methods the facade does not map.
- grammers exposes no typed contacts or account API; the `ContactsApi` and `AccountApi` families
  are hand-written over the TL layer rather than grammers client methods.
- `UpdateCallback` is delivered on demand by the caller's loop; there is no background dispatcher.
- `accept_invite_link`/`parse_invite_link` and `Client::edit_inline_message` are rebuilt on the
  same layer requests because the grammers feature is crate-private or not enabled; date-bounded
  search is back on grammers' own `SearchIter` via a `jiff::Timestamp`.
