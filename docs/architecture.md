# Architecture and interfaces

## Subsystem boundaries

[Cargo.toml](../Cargo.toml) defines the backend workspace; the frontend uses React/TypeScript/Vite. HTTP delivery calls subsystems rather than duplicating rules judgments or batch data processing.

| Owner | Responsibility and entry point |
| --- | --- |
| [config](../crates/config/src/lib.rs) | Central env/`.env` configuration |
| [domain](../crates/domain/src/lib.rs) | Shared language-neutral CardCore, localized CardLocalization and related types |
| [entity](../crates/entity/src/lib.rs), [migration](../crates/migration/src/lib.rs) | SeaORM mappings/schema migrations; repo isolates database access |
| [repo](../crates/repo/src/lib.rs) | UnitOfWork, repositories, transactions and persistence |
| [card-sync](../crates/card-sync/src/lib.rs) | Official-source discovery, parsing, source qualification, overrides, upsert/images and dump-cards |
| [search](../crates/search/src/lib.rs) | Meilisearch queries, index settings and rebuildable reindex |
| [restriction](../crates/restriction/src/lib.rs) | Official restriction snapshots, deck validation and adopted rule version |
| [deck-codec](../crates/deck-codec/src/lib.rs) | DCG deck-code encoding/decoding |
| [auth](../crates/auth/src/lib.rs) | Accounts, JWT and verification/password flows |
| [engine-core](engine-core.md) | Live rules engine and formal cards, without DB/transport |
| [live-match](../crates/live-match/src/lib.rs) | Stepping, MatchRecord, store/bus, log/replay materialization |
| [match-ai](../crates/match-ai/src/lib.rs) | Random/Heuristic/Search strategies using masked information |
| [api](../crates/api/src/router.rs) | Axum HTTP/WS, images, caching and subsystem wiring |
| [web](../web/src/App.tsx) | Search, decks, accounts, matches/replays; interactions driven by server legal actions/decisions |

Postgres is the persistent source; reindex can rebuild Meilisearch. Neutral data and localizations align by card number/printing; [card data](card-data.md) defines source/correction policy. Redis is required for matches/rooms, the live bus and card-display cache. An in-memory implementation used in tests is not an automatic production API fallback.

## Matches, persistence and presentation

The engine executes drafts of committed Game. Continuation stores committed state, the in-flight action and answers, replaying them on resume. Effects read restricted capabilities and return processing; they cannot directly mutate the board or create payment-success/physical-identity receipts. See [engine](engine-core.md).

Hotseat HTTP and online WS share live-match stepping. One authoritative flow projects events, decisions, sources and visible information. The frontend returns original legal_actions/Decision actions or answers, never approving rules actions itself. Fault recovery preserves the last legal committed board; completed steps differ from unfinished drafts.

Local [action/answer handlers](../crates/api/src/handlers/matches.rs) share API input finalization. A normal step enriches display before CAS persistence. An engine fault saves recovery first, then delivers a 500 with the board. Card-text review may degrade to empty display; ordinary display-query failures still yield a bare fault marker. CAS conflicts remain 409. Legacy replay creation is best-effort after the first saved terminal result; its replay-ID writeback does not establish reliable compensation. Explicitly recorded matches use the private archive below. Concession, GET healing and WS retain their own delivery policies.

Presentation may lag authority; renderers read the presented board. Board-bound input waits for it to catch up while board-independent inspection/concession remains available. Current replays can contain within-step frames; the early no-per-event-frames proposal was not a permanent interface prohibition. [Presentation decision](architecture.md#architecture-decisions)

Random/Heuristic bots read only their seat's masked view. Search determinizes masked information before using a continuation. Seeds and fixed replay-count budgets make untimed searches reproducible. Production also has a cooperative drive deadline, so explored work and selected moves can vary with host speed. Replays consume recorded inputs rather than ask the bot to choose again. [match-ai](../crates/match-ai/src/lib.rs) · [response budgets](#bounded-ai-operations)

### Incremental replay recording

[Recorded projection](../crates/live-match/src/engine_step.rs) captures private replay
frames from the same execution as masked live delivery. Only completed engine
commits enter the archive, including intermediate boards and multiple commits in
one request. Pending answers and acknowledgements do not create a second copy of
an already committed frame. BOT capture failure rejects the unsaved operation
instead of saving a partially driven turn.

The [commit protocol](../crates/live-match/src/store/redis/recording.rs) first prepares
an immutable PostgreSQL batch, then atomically writes the Redis match, version and
receipt with one final `MSET`. PostgreSQL confirms its contiguous prefix before
an input is acknowledged. A pre-publication failure retains the prior game; an
uncertain reply leaves durable evidence and requires synchronization. It is not
a distributed transaction, and recovery never resubmits a player action.

Pending receipts and their match inputs have no TTL. Confirmation and exact
generation/version acknowledgement restore normal retention. Online delivery
retains its receipt until notification succeeds; recovery requests a snapshot
without replaying animations. A new-format concession/forfeit also retains its
winner, room and match inputs until the terminal save and delivery finish.

[PostgreSQL recording storage](../crates/repo/src/recording.rs) owns participant and
deck metadata. Redis keeps gameplay inputs and a recording cursor; creation
identities and captured batches are not serialized into that cursor. Preparation,
confirmation, publication and erasure share the privacy lock. Local/AI erasure
removes private work; shared erasure anonymizes the deleted participant while
preserving the opponent's captured replay and unresolved receipt.

The [recovery worker](../crates/api/src/recording.rs) assembles stored frames into
the existing frozen replay without the card registry or a whole-tape rerun.
Pending, ready and unavailable member summaries retain one publication ID and
first terminal timestamp. Only ready payloads enter the public replay table;
pending and unavailable detail URLs return not found. The list polls while work
is pending, and finished-game state exposes its existing watch link once
publication is ready. Old frozen replay JSON remains unchanged.

Capacity maintenance runs separately from publication eligibility. It freezes
abandoned recording generations, protects earlier prepared work in other games,
then obtains atomic Redis absence/fence evidence before releasing PG payloads.
Any room still referencing the missing match retains that evidence; the reaper
cannot infer a legacy forfeit from missing state. Ready/unavailable records keep
the saved result, date and privacy flags. Outstanding receipts keep their current
confirmation metadata until ACK. Descriptor tombstones prevent late work from
obtaining a fresh identity after old commit metadata is compacted.

Admission and recovery require durable Redis AOF, `appendfsync always`, no fsync
suppression during rewrite and `noeviction`. Missing configuration blocks
activation. Operator cutover drains
legacy games rather than reconstructing them. Replay restart recovery does not
establish host-loss recovery or decide whether an interrupted game may resume.

## HTTP and WebSocket

These are entry points, not another schema that changes the server automatically. Exact methods, request types and permissions belong to [router](../crates/api/src/router.rs) and [handlers](../crates/api/src/handlers/).

| Interface | Contract |
| --- | --- |
| `GET /healthz`, `GET /v1/meta/rules` | Health and formal rules/restriction data |
| `GET /v1/cards/search` | Language-independent query; each result includes langs. Parameters: q, color, type, attribute, rarity, level, cost, sort, page, limit. |
| `GET /v1/cards/{card_number}` | Card details and localizations; base parallel index is 0 |
| `/v1/decks/decode`, `/encode` | POST codec operations; `/v1/decks` and `/{id}` provide member deck CRUD |
| `/v1/auth/*`, `/v1/me` | Registration/login, verification, reset and account profile |
| `/v1/matches`, `/{id}`, `/{id}/action`, `/answer`, `/concede`, `/log` | Create/read local matches, legal actions, decisions, concession and logs |
| `GET /v1/lobby/rooms` | Authenticated HTTP room listing, paginated/searched/polled; WS handles state after joining |
| `GET /v1/ws` | Online room/match WebSocket channel |
| `GET /v1/replays`, `/{id}` | Member-only listing; individual replay public by URL for sharing |
| `/images/cards/{language}/{filename}` | Card images below STORAGE_DIR/cards; unrelated data and path escapes are rejected |
| `POST /internal/playground/matches`, `GET /internal/playground/matches/{id}/review` | Development-only Playground tools |

## Architecture decisions

- **ADR-0001.** Render the presented board; validate actions against the committed board. Board-bound input waits for presentation, while inspection and concession remain available. A moving card has one renderer owner. Replays retain intermediate frames.
- **ADR-0002.** Pass the complete cause set through shared execution. Use rules provenance for attribution and separate display sources for presentation.
- **ADR-0003 / ADR-0006.** Use [formal card sources](card-data.md) at authoring time. Only a confirmed unmarked print supplies the neutral row. Resolve transcription errors with reviewed corrections.
- **ADR-0004 / ADR-0005.** Seal capabilities with types first. Source guards must scan the full population, with nonempty controls and narrow exceptions. Verify original rules, faces and Q&A before adopting a conclusion and record its [evidence grade](rulings/README.md).
- **ADR-0007 / ADR-0008.** Shared execution reports actual prevention and carries the resulting capability. Legal, ineffective targets remain selectable. Optional costs use their own fulfillability rules. See [protection and sources](rulings/protection-and-sources.md).
- **ADR-0009.** Keep printed number, physical copy, rules generation, stack ID and position distinct. Shared movement remaps anchors. Cross-zone movement ends old rules identity and pending work under the [zone rules](rulings/zones-and-visibility.md).
- **ADR-0010 / ADR-0011.** Printed type and field identity are separate. Rule observers can see simultaneous Digimon and Tamer identities without duplicating the move. The [identity ruling](rulings/identity-and-text.md) records the exact evidence and limits.
- **ADR-0012.** Compare one-card thresholds and extrema using current information. Use printed values for multi-card total budgets. Payment is a separate operation. See [numbers and costs](rulings/numbers-and-costs.md).
- **ADR-0013 / ADR-0014.** An inherited box has Digimon effect classification from its role, with source identity preserved. Classifications form a set; a DUAL Option box is Option. Read the [identity ruling](rulings/identity-and-text.md) for timing and exceptions.
- **ADR-0015.** Compare names, traits and text in Japanese under the [identity rules](rulings/identity-and-text.md), including official exclusions and aliases. Translate the displayed face independently.

## Bounded AI operations

The API [AI operation owner](../crates/api/src/ai_work.rs) admits a whole player
input plus automatic BOT response, then owns it independently of the HTTP caller.
CPU stepping, local replay materialization and local replay serialization run
off async request workers. Each offloaded closure retains a bounded engine-work
permit even when its caller is cancelled. Shared account/match ownership,
per-instance permits and the Redis service ceiling bound concurrent work. A slow
or closed browser does not release still-running computation or discard its save.
Concessions use match ownership without consuming AI computation capacity.

Receipt-bearing local mutations carry a timestamped `Idempotency-Key` and, for existing matches,
`X-Match-Revision`. Normal local snapshots/step replies include an optional storage
`revision`; stored continuations and replay inputs retain their formats. The
matching frontend sends these fields; old BOT pages must reload after deployment.
BOT requests require these fields; updated hotseat callers reuse the same receipts
without consuming AI slots. Legacy headerless hotseat requests retain their
existing flow. Hotseat/online ownership and legal-action validation remain in their existing
flows. Duplicate operation identities cannot change payload or starting revision.
New-game refusal does not concede the previous game. After a confirmed creation,
the client retains the new resume pointer before attempting prior-game retirement;
an uncertain retirement keeps both game links available.
The existing storage CAS now also checks an admitted operation's publication fence
atomically, including account erasure and new-match initialization.

`/v1/ai/operations/{id}` exposes only the authorized account's receipt; `current`
finds the latest operation, including a creation whose original response was lost.
A running operation is observed rather than resubmitted; a different new command
for that match is explicitly refused. The service owns an acknowledged seed
before attempting shared admission and retains abort responsibility on a lost
acknowledgement or partial Lua failure. Deleting that seed fences late admission. Resolving a fresh unseen
identity atomically seals it against a delayed original request. An expired missing
receipt is uncertain, not proof of rejection. Completion recovery reads an
existing authoritative board and does not execute the original input again.
Generic server failures after admission remain uncertain, including a successful
storage commit whose acknowledgement was lost. Finalization revokes publication
before releasing ownership. An uncertain move delivers its recovered board with
an explicit outcome notice; a confirmed creation resumes the known saved match.
Incomplete error bodies use the same receipt recovery as lost success bodies.
Concession projection completes before its authoritative save, so CPU saturation
cannot report a busy refusal after recording a winner.

Shared reservations are not automatically recycled when a publication lease
expires: the old CPU work may still be running. Live workers retain bounded
cleanup ownership until Redis acknowledges release. Account/match claims include
the unique owner token, so receipt expiry cannot lose cleanup identity or allow
another token to release the claim. Stale workers cannot publish.
Managed service recovery can release reservations with a proven stopped owner.
Other claims remain quarantined until their owner can be established.

### Search budget and reproducibility

The [brain factory](../crates/match-ai/src/config.rs) constructs one brain for each
uninterrupted automatic response. Every bot action and answer in that response
shares its replay-count budget and deadline. Control returns when the human can
choose or the game ends. A new decision inside the same response does not restart
the clock.

Expert keeps own-action depth 3, four requested hidden-world samples, the existing
branch widths and replay budgets. At response start, five or more publicly visible
battle-area entries, including Tamers, select an eight-second search budget;
smaller boards select four seconds. This engineering classification uses no hidden
card identities. It stays fixed even if more cards enter during the response.
Hard retains its existing thirty-second ceiling; Easy and Medium do not simulate.

Deadlines are cooperative checks between simulations. After exhaustion, remaining
choices use the legal heuristic fallback; engine resolution and API projection
still finish. The adopted latency policy accepts this earlier fallback and its
possible playing-strength cost. These are thinking budgets, not hard HTTP deadlines. The response
acceptance targets are five seconds for ordinary cases and ten for complex cases,
excluding animation. Concurrent execution and uncertain-operation recovery
follow the admission contract above. These controls are local.

### Correctness boundaries

Search determinizes hidden zones before simulating. Query caches borrow one
immutable Game and Registry, key settled reads by entity/information/depth, retain
faults and bypass observed or traced settlement reuse. Static source lists do not
cache dynamic conditions or immunity decisions. Caches are never serialized or
shared across game changes, players' observation sessions or sampled worlds.

Fixed-work, fixed-seed comparisons can require identical choices, RNG, continuations,
views and legal actions. Production deadlines can reduce explored work on a slow
host, so time-limited choices may differ. Replays use recorded inputs and never
ask the bot to reconstruct a timed decision.

## Online synchronization and recovery

[Subscription supervision](../crates/live-match/src/bus.rs), [seat synchronization](../crates/live-match/src/service.rs), [socket delivery](../crates/api/src/handlers/live.rs) and [frontend state](../web/src/features/online/OnlineProvider.tsx) share existing room binding, seat projection and log deduplication. Subscription interruption/local receiver lag revokes socket input eligibility. Recovery sends `SyncStatus(synchronizing)`; the frontend uses existing `Resync` for the complete board. `Synchronized` carries room binding and a one-use-generation `sync_token`. Room/match mutations remain blocked until success and must carry the current token afterward. Missing/old tokens are rejected with another sync request. Tokens identify transport state, not membership/seat authorization, which the server still checks.

Synchronization never resends player operations, repays costs or guesses missed presentation. Still-connected original members can retrieve a missed terminal result; a Finished room synchronizes only after the match's formal result is persisted. Clear only the requester's disconnect deadline, never extend the opponent's. A room-binding change during room switching invalidates that attempt for retry. Full terminal snapshots retain original seat-hidden-information policy.

Frontend/backend must run matching protocol versions; reload old pages after deployment. There is no mixed-version rolling compatibility promise. Persistent records, Redis keys and original ClientMsg operation fields are not migrated. Recovery protects boards rather than providing durable message delivery. Operational counts use the sampler below; board recovery does not prove precise metrics.

### Service restart and match interruption

The managed single-host API holds the retained-volume owner lock for its
process lifetime. Startup checks Redis durability, reapplies account erasures
and reconciles persisted matches before opening sockets or starting workers.
It rotates the service epoch in Redis before reading boards to fence delayed
board and room writes from a previous process. Retained matches qualify through their exact Redis
version and board digest, recording head and PostgreSQL committed prefix. A
matching pending receipt can confirm its existing
publication through the normal archive protocol. A backup is a capture point, so
its active matches end neutrally unless later evidence establishes continuity.

An eligible human room enters `Recovering`. The five-minute window starts when
the server reopens. Both seats must be connected and synchronized at the same
time and acknowledge applying the current snapshot, with their original room
bindings, before the room becomes `InGame` again. The service epoch also prevents
a browser from carrying a buffered opening choice across a restart.
The expiry and resume transitions share the room's atomic store boundary. A
disconnect during recovery removes that socket's readiness. Ordinary forfeits
use the existing disconnect deadlines after play resumes.

An unverified or expired match becomes `Interrupted`. Confirmed outcomes are
retained. Recovery keeps legacy replays already saved to PostgreSQL. A legacy
terminal match without a room or replay backlink cannot be matched reliably to
saved history. Recovery retires that Redis snapshot and leaves PostgreSQL
history intact to avoid a duplicate entry. Drain legacy matches before activating
the managed recovery profile. The member history shows a neutral summary for
verified identities.
Interrupted records contain no playable replay and carry no game-rule verdict.
An original match link can retrieve the interruption reason for a participant
after the room record expires.
The archive transition shares the account-erasure lock and discards the private
recording payloads. Retried cleanup keeps one summary and one terminal room state.

## Active-match monitoring

With OTLP configured, the [API sampler](../crates/api/src/active_match_metrics.rs) samples immediately, then reads active rooms from [RoomStore](../crates/live-match/src/room.rs) every 10s, skipping missed ticks. Mem counts under its existing mutex. Redis counts existing room hashes with `status=in_game` through SCAN/TYPE hash, deduplication and batched HGET, not the lobby index of joinable rooms. Sampling creates no index, changes no room format and refreshes no TTL. It no longer increments/decrements from notifications.

Redis observation creates a short-lived independent connection from the existing Client settings, explicitly disabling inner connection/reply deadlines and applying one 2s round deadline. Cancellation closes its own driver/socket without changing player-manager policy. Only a completely successful round adjusts the existing UpDownCounter by the difference. Read failure, timeout or overflow warns and retains the last successful value; no series may exist before initial success. ACLs must allow SCAN and room-status reads. Separate sockets isolate client cancellation, not Redis CPU/memory resources.

SCAN is not atomic; COUNT is a hint. Deduplication memory grows with matched rooms, and the cooperative 2s deadline is not a hard CPU/RSS cap. With stable state and a round completing before its deadline, the in-API instrument converges within 12s. OTLP/backend scraping adds further delay, so there is no 12s end-to-end guarantee. Churn, overload and failures may temporarily reduce accuracy. Metrics do not determine game results, authorization or player input.

Keep `matches.active`, its i64 nonmonotonic Sum, description, unit, labels and temporality. The old description text `drifts on restart` is retained for observability-schema compatibility; this section defines behavior. Every API watching one Redis dataset sees a global total: do not sum them. Distinguish producers and take max only within one environment. Query the maximum per logical Redis dataset.

[Native dual-API/collector controls](../crates/api/src/active_match_metrics_tests.rs) cover existing rooms at startup, missed/duplicate/delayed notifications, restarts, subscription replacement and store-failure recovery. [Real Redis controls](../crates/live-match/tests/redis_active_count.rs) check old hashes, multiple pages, TTLs, deletion, terminal races and cancellation without leaked connections. Local receiver Lagged is checked through the real sampler and an independent SDK exporter. [HTTP/WS recovery controls](../crates/api/src/live_recovery_tests.rs) separately verify seats, hidden information and rejected old operations. These are not production load measurements or all-platform validation.
