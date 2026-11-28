# Domain vocabulary

This page defines adopted terminology and boundaries. Evidence for official rules, inferences and unresolved questions belongs in [rulings](rulings/README.md). [App.tsx](../web/src/App.tsx) owns website routes.

## Site pages / chrome

- **About page（關於頁, `/about`）**: The single consolidation page for everything "meta" about the site: donation links, issue reporting, future community links (Discord), and the full disclaimer text. Grows by adding sections, never by spawning sibling pages. Display name per language: About / About / 關於 / 关于 (Japanese deliberately uses "About" — このサイトについて is too long for the nav).
- **Donate section（抖內區塊）**: A section of the About page with outbound links to third-party donation platforms (currently Ko-fi; URL injected via VITE_DONATE_URL at build time) plus explanatory copy. The site never handles payment itself — no in-site checkout, no payment data touches this system. Donations are voluntary support and unlock nothing.
- **GitHub link（GitHub 連結）**: A single outbound button on the About page to the repo root (issue reporting is explained in copy — "open an Issue there"). Points at the canonical repo even while it is still private (dead for outsiders until the repo goes public — accepted). No separate header badge.

- **Play hub（對戰集線頁, `/play`）**: The landing page for everything battle-related — entry cards for starting a local match (hotseat/bot), the online lobby, and replays. Not member-gated itself; each destination keeps its own gate. The nav's battle entry points here; "線上" and "Replay" cease to exist as top-level nav items. The nav battle entry ALWAYS lands on the hub; when a match is in progress the hub shows a prominent "return to your running match" banner card (replaces the old direct-jump nav behavior).
- **Local match（本機對戰, `/play/local`）**: The canonical name for the whole local-play flow (start form AND in-match pages) — it covers both hotseat and bot games. "熱座 (hotseat)" is strictly a *mode name* inside the form's mode picker, never a page/flow title. `local` is a reserved segment declared before `/play/:matchId`.

- **Disclaimer popup（免責彈窗）**: A centred modal shown once per calendar day (first visit of the day; localStorage stores the last-shown date). Body is a short summary plus a link to the full text on the About page. Closing by any means (button / Esc / backdrop) counts as shown for the day. No version mechanism — daily cadence makes it redundant.

## Online lobby

- **Room list（房間清單, 房間清單契約）**: A paginated, POLLED projection — the client fetches pages over authenticated HTTP (`GET /v1/lobby/rooms?offset&limit&q`) and re-polls the page it is viewing; the list is allowed to be seconds stale (a stale join resolves through the existing RoomFull / RoomNotFound errors). Ordered oldest-first (longest-waiting rooms get seen; fresh-room latency is the poll interval). Searchable server-side by room name + host name substring. The list is NOT pushed: the old lobby WS broadcast (LobbySubscribe / refresh_lobby) is retired. WS remains the channel for everything AFTER entering a room (seats, ready, match start). Friend-join stays the `/lobby/:roomId` deep link, not search.

- **Room password（房間密碼, 房間密碼契約）**: A casual join-gate PIN (4-12 ASCII alphanumerics) on a lobby room — NOT a credential. It only gates joining; changing or removing it never affects already-seated members. Stored and displayed as plaintext: the host can always read it back in-room, and only the host ever receives it (guests and lobby rows see just a locked flag). Room names carry no uniqueness — duplicates are normal; identity is the room id.

- **Observability（觀測系統, 觀測契約）**: The api's three telemetry pillars — traces, metrics, logs — exported over a single OTLP endpoint, opt-in via environment variable (unset = off, identical to no telemetry at all, and a dead collector never hurts a request). Dev backend is one all-in-one Grafana container; production only ever changes the endpoint. Trace noise routes (heartbeat, static images) are excluded from traces but still counted in metrics.

## Battle terms

- **Concede（認輸）**: The player's action of voluntarily forfeiting the current match. Canonical wording in every mode (hotseat, bot, online): 認輸 / Concede / 投了 / 认输. Never 「投降」. Not an official card-text term — this is our site-wide convention. Always guarded by the same two-step confirmation in every mode.
- **Match control row（牌桌右上控制列）**: The single home for match-exit controls and the players' names ("A vs B") on every battle table (hotseat, bot, online). Owned by the match view itself; pages only wire handlers. There is no separate status banner row — turn-state hints live in the centre HUD bar, connection alerts float above the layout, and post-game actions live in the centred result overlay.

- **No effect（沒有作用）**: A legal, selectable option that will not change the board because the target is unaffected or lacks anything this effect can change. **Selectability and effect are different questions** (§15-15-5 permits selection without effect). List such options with their reasons rather than excluding them for the player.
_Avoid_: 死選項, 無效目標, 廢選項
- **Wasted（白付）**: An effect does occur, but the next rules check immediately reverses its result so the player's cost buys nothing. Unlike “no effect,” something happened before being undone. Both answer the player's question “what happens if I choose this?”, so use the same marker and distinguish reasons.
_Avoid_: futile (an internal code term, never player-facing copy)

## Card text and identity

- **Printed name（卡名）**: A rule's name means the printed **Japanese** name (§2-3-1-2/§2-3-1-3; Japanese controls language disagreement). Exact/contained/alias comparisons use that name; English names are display/reading text, not identity. Japanese printed spelling is canonical, including katakana/fullwidth punctuation. Correct transcription errors through card-number-specific wrong→correct mappings.
_Avoid_: English name as identity: KendoGarurumon contains Garurumon in English, but ガルムモン does not contain ガルルモン.
- **Exact name（名稱恰為, bare-bracket name / `name_is`）**: Bare brackets such as Japanese 「X」 or English `[X]` mean a card named exactly X (§2-3-1-2). “Also treated as X” aliases count, ACE suffixes do not (§2-3-1-4), and “also treated as having X in its name” does not establish equality (Q1848). 「ガンマモン」 does not include ExGammamon.
_Avoid_: “name contains X,” which is the next definition.
- **Name contains（名稱含有 / `name_contains`）**: 「名称に「X」を含む」 / “with [X] in its name” means the name contains that text (§2-3-1-3); 「名称に「ガンマモン」を含む」 includes ExGammamon. Exact name, name containment and text mention are separate queries determined by Japanese wording, not English guesses. **Japanese substring alone is not the final answer:** the official [language standardization rules](https://digimoncard.com/rule/lang-standardization-rules/) (2026/05/29) provide a closed exclusion table: ベルスターモン/ベルスターモンX抗体 exclude スターモン, シーチューモン excludes チューモン, and フレアモン excludes レアモン. Exclusions affect printed names, including the matching ACE base name. An explicit printed Rule treating a name as containing the text takes priority over exclusions.
_Avoid_: Unqualified Japanese substring matching.
- **Exact trait（特徵恰為 / `has_trait`）**: 「特徴に「X」を持つ」 / “with the [X] trait” requires the whole trait token (§2-3-2). 「特徴に「竜型」を持つ」 excludes 角竜型. Traits added by Rule clauses or official rulings, such as BT7-005's X抗体, also count.
_Avoid_: Substring matching, which is the next definition.
- **Trait contains（特徵含有 / `trait_fragments`）**: 「特徴に「X」を含む」 / “with [X] in any trait” matches a substring in one trait token (Q3377). 「特徴に「竜」を含む」 includes 竜型, 角竜型 and 恐竜型. English faces enumerate that family ([Dragon], [saur], or [Ceratopsian]); Japanese prints the one fragment.
_Avoid_: Simulating containment by enumerating whole traits, which misses new traits on new cards.
- **Form/attribute cells are traits（形態與屬性欄也是特徵）**: Printed form (成熟期/究極体/ハイブリッド体) and attribute (ワクチン種/データ種/フリー) are traits just like the type cell (§2-3-2). 「特徴に「ワクチン種」を持つ」 reads the attribute cell. Appmon form 並/アプモン contains two tokens, 並 and アプモン; wording refers to the latter through 「特徴に「アプモン」を持つ」 and to the former as a grade.
_Avoid_: Storing an attribute token in the type cell; guards reject it.
- **Name identity（名稱身分）**: Same-name comparison uses the Japanese printed name. Only collisions specified in the official “完全同一名称” table (ハックモン/カリスモン) additionally carry **family** (presence of the アプモン trait); equal text in different families is a different name (PDF-02, 2026/05/29). Named references carry the **referencing card**, resolving only its own family. Same/different-name comparisons use identity, not strings. Other names identify themselves; there is no pool-wide name-ID scheme.
_Avoid_: Pool-wide name IDs or card numbers as name identity.
- **Text mention（記述 / in its text）**: 「「X」の記述がある」 is not a name query. A **card's** text includes its name, traits, main/inherited/Rule/security wording and the complete wording of all requirement lines: digivolution, DNA, DigiXros, Burst, App Fusion, Link and Assembly (Q5846/Q6379/Q5822), not only effect boxes. Official terms: in its text / の記述がある / 有記載 / 记述有. A card has the same printed text in every zone.
  - **Two printed-text exclusions:** reminder text inside keyword parentheses (`≪X≫（…）`) is excluded (§4-23-5). `≪マテリアルセーブN≫` is a different icon from `≪セーブ≫` (§4-23-4). Conversely, an icon in a requirement line or effect condition counts without needing to be an activatable effect (§4-23-3; owner decision 2026-09-18, A−).
  - **A field Digimon reads what its own top card prints** (§4-23-1/§4-23-3). Underneath digivolution cards own their own text, not the host's. Text from acquired effects, including inherited/granted effects, does not count: §4-23-2 explicitly says 「効果を得ても、その記述を得たことにはなりません」 and illustrates the inherited 「このデジモンに≪セーブ≫の記述がある間、DP+2000」. A top card renamed under §15-12-2 uses its current name (Q2080). A−; see [identity/text](rulings/identity-and-text.md).
- **Reveal-scoped identity（翻開期間的身分）**: Some cards gain an additional level/name while revealed from the deck (BT17-068 Mephistomon also Lv.6; BT15-060 Omekamon also named Omnimon). Identity is **additive**, retaining the original level/name, and **scoped**, ending when revelation ends rather than continuing in battle, hand or trash. Unlike printed text, it depends on location/context.

## Pending activation sources

- **Zone anchor（區域錨點）**: A pending source's current seat/zone/position. Position is not card identity. CardInstance distinguishes copies through physical Cid/rules generation; the shared zone owner updates ZoneAnchor on same-zone reordering. Cross-zone invalidation never reconnects old pending work or substitutes another same-number card (§3-1-3-1, §15-4-4, Q6819). Activation separately checks effect ownership, facing and other eligibility. [ADR-0009](architecture.md#architecture-decisions)
- **Zone owner/exit（區域 owner／離區出口）**: state/game privately owns card containers. Movement, reordering, lifecycle and anchor updates use one controlled capability. Rust visibility prevents external writes; the earlier architecture of public containers guarded by source scanning is not current.

## Battle presentation

- **Authoritative view（權威盤面）**: the newest board the engine has committed. It is the truth for what is legal and what the player may do, and it is never what the player looks at directly.
- **Presented view（呈現盤面）**: the board the player is looking at. It never shows the consequence of an event whose presentation has not been played yet, so it may lag the authoritative view; it catches up once the current batch of presentation finishes. Every renderer reads the presented view — a renderer that reads the authoritative view is a bug.
- **Presentation cue（演出提示）**: one unit of narration for one engine event — a cut-in, a moving card, an attack line, a spotlight. Cues carry their own ordering (what must finish first, which visual lane they occupy); nothing about a cue is expressed as a duration.
- **Board-bound input（盤面相關輸入）**: any input whose meaning depends on the board the player is looking at — dragging a card onto a target, clicking a board card for its actions, answering a decision about board objects. Unavailable while the presented view lags, because the player would be aiming at a board that no longer exists.
- **Board-free input（盤面無關輸入）**: input that cannot be invalidated by the board moving on — sorting one's own hand, inspecting a card, conceding, leaving the match. Always available, including while the presented view lags.
- **Spotlight（聚光說明）**: the presentation that explains a change the player did not command and that no other animation already explains — an effect resolving, a card being taken from them, a Digimon deleted by a rule. A battle deletion is not spotlighted: the attack presentation has already told that story.
- **Cause chain（因果鏈）**: the ordered explanation the player is given for why something is happening to them — the originating effect, the change it produced, and the box now acting. A single card is never the whole answer; "cause" unqualified means the chain, not its last link.

## Replay visibility

- **Replay list（Replay 列表）**: member-scoped — shows only the logged-in member's own replays.
- **Individual replay（單場 replay）**: link-public — anyone with the URL can watch. This is the foundation of the post-match share-link feature and must stay public.

- **Recorded prefix（已確認錄製前綴）**: contiguous private frames adopted with an authoritative match version. A prepared candidate alone is not accepted gameplay.
- **Replay readiness（重播準備狀態）**: pending, ready or unavailable, separate from the saved result. Pending/unavailable summaries are participant-only and cannot be played or shared.

## Card data provenance

- **Alternate art（`Alternative Art` / `パラレル` / 異圖卡 / `_Pn`）**: A later printing of the same card number, marked by the official site next to its name (the Traditional-Chinese search calls it 異圖卡). Promotional, event and collaboration printings are usually alternate art. **Their data may differ from the base and may be wrong**; they do not define a card's language-neutral data.
_Avoid_: 版塊, 促銷版塊, parallel, 平行卡
- **Unmarked base face（原版卡面）**: The same-number printing without an alternate-art marker is the default source of neutral colors, level, DP, costs and evolution requirements. This is project terminology, not an official name. **Correctness is a default, not an axiom:** corresponding neutral facts should agree, so disagreement identifies an official-site error. Often the alternate page has a typo; sometimes errata/new printing is correct while the older page was not updated. Report disagreements for human judgment rather than having the pipeline choose a side.
_Avoid_: 基礎版塊, base print, 主版本
