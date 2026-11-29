use super::*;

// ───────────────────────────── the one unified effect ─────────────────────────────

/// The event an effect reacts to — spans the FULL event space, including the
/// pre-commit `WouldBe*` interception points. This is the only "timing" concept.
///
/// Each `When` belongs to one of the three §15-8 non-persistent effect
/// **categories** (returned by [`When::category`]), which decides HOW the engine
/// fires it — see [`Category`]. (Persistent §15-8-2 effects are NOT events; they
/// live in [`CardDef::persistent`] and are recomputed on read.)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum When {
    /// Generic destination-area placement, including deemed token arrivals.
    CardPlacedInZone,
    /// At least one card outside a deck was placed into it.
    DeckIncreased,
    /// Trash-to-deck returns, including deemed returns under §15-1-9.
    TrashToDeck,
    /// A stored card under any Tamer was explicitly trashed.
    AnyUnderTamerTrashed,
    // ── trigger-type (§15-8-3): trigger → pending → activate in §15-4-3 order ──
    OnPlay,
    WhenDigivolving,
    WhenAttacking,
    WhenBlocked,
    /// `[On Deletion]` (§15-8-3-5): THIS card was deleted (battle / effect / DP→0). Fires on
    /// the deleted card's own effects (self-trigger).
    OnDeletion,
    /// A worded "when a Digimon **is deleted**" trigger on a SURVIVING instance reacting
    /// to ANOTHER Digimon's deletion (≠ `[On Deletion]`, which is self). The `run` reads
    /// the [`Event::Deleted`] `owner`/`cause` to scope it (e.g. "when an opponent's
    /// Digimon is deleted by dropping to 0 DP"). M1.
    OnAnyDeletion,
    /// M-B: a worded "when this Digimon **deletes an opponent's Digimon in battle and
    /// survives**" trigger on the SURVIVING winner of a §14 battle (self-trigger, scanned
    /// Top + Inherited). Fires only from a Digimon-vs-Digimon battle (never a §13-1-8-3
    /// Security-Digimon battle, §14-2-3 / §16-7) and only if the winner is still on the
    /// field after §16-13 `<Retaliation>`. The `run` scopes it (`[Your Turn]`, etc.) — e.g.
    /// ST4-11 MegaKabuterimon "trash the top card of your opponent's security stack".
    WhenWinningBattle,
    /// This Digimon actually deleted another by battle or its effect, excluding rule deletion.
    WhenDeletesDigimon,
    /// NEW-9 (BT3-094 Ken Ichijoji): a worded "when **one of your Digimon** deletes an
    /// opponent's Digimon in battle and survives" trigger on a SEPARATE instance (e.g. a Tamer)
    /// observing an ALLY's battle win — distinct from [`When::WhenWinningBattle`], which is
    /// subject-keyed to the surviving winner itself ([`Event::WonBattle`] `subject` = `winner`,
    /// so `collect_responders` never reaches another instance). Delivered by the bespoke
    /// broadcast sweep [`crate::Sim::enqueue_won_battle_observers`] to the winner controller's
    /// OWN battle instances (Top + Inherited + installed), right after the self-trigger emit. The
    /// `run` reads the [`Event::WonBattle`] `winner` to scope it (e.g. "one of your green or blue
    /// Digimon" — checks the winner's effective colour).
    WhenAllyWinsBattle,
    /// D1 (Q6282/Q6283/Q6286): the official "when this Digimon **wins a battle**"
    /// trigger — fires at the WIN DETERMINATION, not the actual deletion. Distinct from
    /// [`When::WhenWinningBattle`] ("deletes an opponent's Digimon in battle"), which stays
    /// actual-deletion gated for the older card family: this one ALSO fires when the loser's
    /// deletion is PREVENTED (Q6286) and when the win is a §13-1-8-3 battle against a Security
    /// Digimon (Q6283). Still a self-trigger on the winner ([`crate::Event::BattleWinDetermined`]
    /// `subject` = `winner`), and the winner must still be on the field when the event is
    /// emitted (Q6337 stays: a simultaneous winner deletion — e.g. ＜Retaliation＞ — never fires
    /// it). E.g. BT25-048/051 inherited "[All Turns][Once Per Turn] When this Digimon wins a
    /// battle, ＜Draw 1＞", BT25-054's top "wins a battle → may digivolve" box.
    WhenBattleWinDetermined,
    /// D1 (BT25-020): a worded "when **any of your [X] Digimon** win a battle" trigger
    /// on a SEPARATE instance observing an ALLY's win DETERMINATION — the win-determination
    /// counterpart of [`When::WhenAllyWinsBattle`] (which stays on the actual-deletion
    /// [`crate::Event::WonBattle`] for pre-BT25 cards). Delivered by the bespoke broadcast sweep
    /// [`crate::Sim::enqueue_battle_win_determined_observers`] to the winner controller's OWN
    /// battle instances — INCLUDING the winner itself, so one box covers "any of your …"
    /// (BT25-020 Marsmon's own win included). The `run` reads the event's `winner` to scope it.
    WhenAllyBattleWinDetermined,
    EndOfAttack,
    StartOf(Phase),
    /// M2 (EX3-024 Slayerdramon): `[Start of Opponent's Main Phase]` — fires for the
    /// NON-turn player at the start of their opponent's Main phase (matches
    /// [`crate::Event::OpponentMainPhaseStarted`], emitted only to the non-turn player). Kept
    /// DISTINCT from `StartOf(Phase::Main)` (the turn player's own Main-start) so a card printing
    /// both never cross-fires — the Unsuspend/Main separation rationale.
    StartOfOpponentMainPhase,
    /// NEW (EX5-065 Sayo & Koh): `[Start of Opponent's Turn]` — fires for the NON-turn
    /// player at the very start of their opponent's turn (the opponent's Unsuspend-phase start,
    /// BEFORE that player unsuspends; matches [`crate::Event::OpponentTurnStarted`], emitted only to
    /// the non-turn player, §6-2-1-1). The exact mirror of [`When::StartOfOpponentMainPhase`] one
    /// phase earlier; kept DISTINCT from `StartOf(Phase::Unsuspend)` (the turn player's own
    /// `[Start of Your Turn]`) so neither cross-fires. `Category::Trigger`.
    StartOfOpponentTurn,
    EndOfTurn,
    /// M-E: a worded "when a Digimon **becomes suspended**" trigger (§4-13). Broadcast
    /// (`Event::subject` is `None`) so a card in play reacts to ANOTHER instance's suspend;
    /// the `run` reads the [`Event::Suspended`] `owner` to scope it (e.g. ST4-14 Izzy:
    /// "when one of your opponent's Digimon becomes suspended"). Emitted ONCE per actual
    /// unsuspended→suspended transition (§1-3-3) by the single `Sim::suspend`.
    WhenSuspended,
    /// V4 (ST18-12 Zephagamon): a worded "when any Digimon unsuspend" trigger (§4-13). Broadcast
    /// (`Event::subject` is `None`) so a card in play reacts to ANY instance's unsuspend; the `run`
    /// reads the [`Event::Unsuspended`] `owner` to scope it if needed. Emitted ONCE per actual
    /// suspended→unsuspended transition in the BATTLE area by the single `Sim::unsuspend` (the
    /// turn-player unsuspend sweep + ＜Reboot＞ + `Op::Unsuspend`); a breeding-area Digi-Egg is not a
    /// §4-3-1 field Digimon, so a breeding unsuspend does NOT emit. ST18-12 throttles via [Once Per
    /// Turn], so §6-2-1 simultaneous unsuspends collapse to one observable trigger.
    WhenUnsuspended,
    /// N3: a worded "when **you use ＜Blocker＞ to block**" trigger (§16-5 / §12-1). Fires for
    /// the BLOCKING player the moment one of their Digimon is declared a blocker (the
    /// §12-1-7 block-cost suspend) — distinct from the generic [`When::WhenSuspended`] (which
    /// fires on ANY suspend, so it would over-trigger on e.g. an opponent's effect suspending
    /// your Digimon). Broadcast (`Event::subject` is `None`); the `run` reads the
    /// [`Event::Blocking`] `owner` to scope it to "YOU use Blocker" (e.g. ST5-14 Tai Kamiya).
    WhenBlocking,
    /// M1 (EX4-032/033/034 Terriermon/Lopmon inherited): a worded "when ＜Alliance＞
    /// suspends one of your Digimon" trigger (§16-24). Fires only when the ＜Alliance＞ suspend
    /// COST is paid — distinct from the generic [`When::WhenSuspended`] (which fires on the
    /// attack-declaration / block / effect suspend too, all `by_effect:false`, so it would
    /// over-trigger on every attack). Broadcast (`Event::subject` is `None`); the `run` reads the
    /// [`Event::AllianceSuspended`] `owner` to scope "one of YOUR Digimon". Emitted by the single
    /// `alliance_pump_once` right after the §16-24 ally suspend (mirror of `Event::Blocking`).
    WhenAllianceSuspends,
    /// `[Security]` (§15-16): a trigger-type effect that activates **immediately
    /// without pending**, taking precedence on a simultaneous trigger.
    Security,
    /// M7 (BT6-056 Chikurimon / BT6-111 Alphamon): a `[Security]` effect worded
    /// "**at the end of the battle**, …" — it resolves AFTER the §13-1-8-3 Security-Digimon
    /// battle, not at reveal (Q1449/Q1495). `Sim::security_check` runs `When::Security` effects
    /// at reveal (before the battle) and `When::SecurityEndOfBattle` effects after the battle
    /// (before the next check / the §13-1-8-4 trash), so their ops (＜De-Digivolve＞, the
    /// restriction) and self-fate (`Op::ReturnThisSecurityCard` add-to-hand) land post-battle.
    /// A Digimon carrying this still fights its Security-Digimon battle (e.g. Alphamon's 11000
    /// DP can delete the checker) before the effect resolves. Same `ActiveAt::Security` slot.
    SecurityEndOfBattle,
    /// A4 (BT13-007 King Drasil_7D6 inherited): a worded "when an Option card with the
    /// [Royal Knight] trait **is placed in the battle area**, …" trigger (§16-17 ＜Delay＞ place /
    /// `Op::PlaceThisOptionInBattle` / a place-from-trash). Broadcast ([`Event::OptionPlacedInBattle`]
    /// `subject` is `None`); the `run` reads the event's `iid`/`owner` to scope it (the trait of the
    /// placed Option, "your" Option via `owner`). Emitted ONCE per Option entering the battle area at
    /// the single `Sim::enter_option_in_battle` choke (the ONLY place an Option becomes a battle
    /// instance). Distinct from `When::WhenPlayed` (Digimon/Tamer plays, §7-1) — placing a ＜Delay＞
    /// Option in the battle area is NOT a "play". King Drasil's reactor sits in the BREEDING area, so
    /// the broadcast responder sweep also scans breeding (`collect_responders`).
    OptionPlacedInBattle,
    /// Options were trashed from battle (Q3166); trash-side boxes belong to the actual arrivals.
    OptionTrashedFromBattle,
    /// N2: `[End of Opponent's Turn]` (§6-6) — the opponent's turn (i.e. the turn player's
    /// turn, from the non-turn player's view) ends. Emitted alongside [`When::EndOfTurn`]
    /// (`[End of Your Turn]`) at the turn's end but dispatched ONLY to the NON-turn player,
    /// so it never disturbs existing `[End of Your Turn]` effects. The `run` may read
    /// `Game::digimon_attacked_this_turn` (e.g. ST5-04 ToyAgumon: "if your opponent didn't
    /// attack with a Digimon this turn, Draw 1").
    EndOfOpponentTurn,
    /// Digimon entries by effects, carried together in Event::CardsPlayed.
    WhenPlayedByEffect,
    /// All Digimon entries, regardless of the playing method.
    WhenPlayed,
    /// All Tamer entries, including treated-as-Tamer cards.
    WhenTamerPlayed,
    /// A single condition across Digimon and Tamer entries in the same batch.
    WhenAnyCardPlayed,
    /// M3 (BT5-056 Rafflesimon): a worded "when your Digimon activate ＜Digi-Burst＞"
    /// trigger (§16-14) on a SURVIVING field instance. Broadcast ([`Event::DigiBurstActivated`]
    /// `subject` is `None`); the `run` reads the event's `owner` to scope it ("YOUR Digimon",
    /// `owner == controller`). Emitted ONCE per ＜Digi-Burst＞ activation — the single choke is the
    /// `Op::TrashChosenDigivolution { digiburst: true }` handler (one such op = one activation),
    /// distinct from the per-trashed-card [`When::TrashedAsDigiBurstCost`] (M4-BT4, which fires once
    /// per trashed under-card). Enqueued as PENDING (§15-8-3).
    WhenDigiBurstActivated,
    /// M4 (BT4-008/021/052/064/077): a worded "[Inherited] when this card is trashed by
    /// your ＜Digi-Burst＞ effect, return it to your hand" trigger (§16-14 cost trash). A
    /// SELF-IN-TRASH reactor: scanned NOT on a field instance but on the JUST-TRASHED digivolution
    /// card itself (`ActiveAt::Inherited`, dispatched by `Sim::enqueue_digiburst_trash_triggers`
    /// over the cards trashed as the ＜Digi-Burst＞ cost), enqueued as PENDING (§15-8-3) with
    /// `iid: None` so the Digi-Burst effect resolves FIRST (Q1155/1178/1212/1220/1228) and only then
    /// the card returns. The `run` reads the [`Event::TrashedAsDigiBurstCost`] `owner`/`card` and
    /// returns that exact card from the trash to the hand. Emitted ONLY by a ＜Digi-Burst＞-cost
    /// trash (`Op::TrashChosenDigivolution { digiburst: true }`), never any other digivolution-trash.
    TrashedAsDigiBurstCost,
    /// M-B (ST13 Legend-Arms): a worded "[Your Turn] when a digivolution card is placed under
    /// this Digimon by your effect" trigger (§15-8-3 / §15-5-3) on the HOST. A SELF-trigger
    /// (subject = the host, scanned Top + Inherited); the `run` gates `[Your Turn]` / `[Once Per
    /// Turn]` / "by you" via the [`Event::UnderPlaced`] `by`. Emitted only by a placement
    /// (`Op::PlaceUnderAsDigivolution`), never a digivolution (§8-1-2-7). E.g. ST13-04 Duramon.
    WhenUnderPlaced,
    /// N3 (BT17-090 Tomonori Ryusenji): a worded "[Your Turn] when an effect places a
    /// **Tamer** card in one of your Digimon's digivolution cards" trigger on a SEPARATE BOARD
    /// observer (a Tamer watching the controller's whole field) — distinct from the host-keyed
    /// [`When::WhenUnderPlaced`] (the egg evolutions BT17-003/006 scope "in THIS Digimon's
    /// digivolution cards" via the subject-keyed self-trigger + the `Event::UnderPlaced.tamer` flag).
    /// Broadcast: delivered by the bespoke [`crate::Sim::enqueue_tamer_under_placed_observers`] to the
    /// HOST OWNER's own battle instances right after the under-Tamer placement, reading the event's
    /// `by` to gate "by your effect". Fired ONLY when the placed card is a Tamer.
    TamerUnderPlaced,
    /// N3 (BT21-080 Hiro / BT21-090 The Strongest of Brothers): a worded "when effects
    /// place digivolution cards under ANY of your Digimon" trigger on a SEPARATE BOARD observer
    /// (a Tamer OR an Option-in-battle watching the controller's whole field) — the GENERAL form
    /// of [`When::TamerUnderPlaced`] (which fires only for a Tamer placement). Distinct from the
    /// host-keyed [`When::WhenUnderPlaced`] (subject = the host itself). Broadcast: delivered by the
    /// bespoke [`crate::Sim::enqueue_under_placed_observers`] to the HOST OWNER's own battle instances
    /// (Top + Inherited + installed + Options-in-battle) right after EVERY under-placement, reading the
    /// [`crate::Event::UnderPlaced`] `host`/`by` so the `run` can gate own-side host filter + "by your
    /// effect" (`by == controller`) + (Hiro) the host's [Gammamon]-text/[Hero]. Reuses
    /// `Event::UnderPlaced` (no new event) — the SAME single choke `Sim::emit_under_placed_typed`.
    AnyUnderPlaced,
    /// N4 (BT21-094 Armor Digivolution): a worded "[All Turns] when the top stacked card of
    /// any of your [Armor Form] Digimon is trashed" trigger on a SEPARATE BOARD observer (an
    /// Option-in-battle watching the controller's field). The active-TOP-card-trashed mirror — distinct
    /// from [`When::DigivolutionCardTrashed`] (a §4-3-2 UNDER-card peel). Broadcast: delivered by the
    /// bespoke [`crate::Sim::enqueue_top_card_trashed_observers`] to the OWNER's own battle instances
    /// (Top + Inherited + installed + Options-in-battle) right after the single `Op::TrashTopOfStack`
    /// choke trashes the top; the `run` reads the [`crate::Event::TopCardTrashed`] `card` to gate "the
    /// trashed card had the [Armor Form] trait" (the host has already de-formed).
    TopCardTrashed,
    /// N7: a worded "[Your Turn] when your/this Digimon gets linked" trigger on a HOST or
    /// BOARD observer — distinct from the link-card-keyed [`When::WhenLinking`] (which fires the JUST-
    /// LINKED card's own `[When Linking]`, `ActiveAt::Link`, from `complete_link`'s bespoke enqueue). The
    /// host/board side ("when THIS Digimon gets linked" / "when YOUR Digimon get linked") had no observer
    /// before. Broadcast: delivered by [`crate::Sim::enqueue_any_linked_observers`] to the LINKING
    /// player's battle instances (Top + Inherited + installed + Options-in-battle) right after the single
    /// `complete_link` choke attaches a link, reading the SAME [`crate::Event::Linked`] `host`/`card` (no
    /// new event). The `run` gates: a "this Digimon" observer checks `host == ctx.self_iid` (009/018/023/
    /// 073, 005's inherited box); a board "your Digimon" observer (084 Haru, 101 Gaiamon) needs no host
    /// gate — the sweep only scans the linking player's own board, so any link there is "yours".
    AnyLinked,
    /// NEW-1 (EX10 Appmon): a SELF/HOST-keyed "when effects trash any of THIS Digimon's
    /// link cards" trigger (EX10-030 Cometmon / EX10-043 Sakusimon / EX10-073 Deusmon printed boxes;
    /// EX10-001 Flickmon's inherited box). Delivered subject-keyed to the host (Top + Inherited) off
    /// the single [`crate::Event::LinkCardsTrashed`], emitted once per trashing op from the
    /// [`crate::Op::TrashLinks`]/[`crate::Op::TrashLinkAt`] choke (only when ≥1 link reached the
    /// trash). Does NOT fire on a link-swap or the §17 excess-link trim (neither routes through that
    /// choke) — Q5088/Q5124/Q5188. The `run` needs no host gate (subject-keyed = already this host).
    LinkCardsTrashed,
    /// NEW-1 (EX10): the BOARD-observer half of [`When::LinkCardsTrashed`] — "when effects
    /// trash any of YOUR Digimon's link cards" on a non-host observer (EX10-062 Yujin Ozora Tamer /
    /// EX10-070 God Grade Unleashed Option-in-battle). Broadcast by the bespoke
    /// [`crate::Sim::enqueue_link_cards_trashed_observers`] sweep over the link owner's battle
    /// instances (Top + Inherited + installed + Options-in-battle), reading the SAME
    /// `Event::LinkCardsTrashed` (no host gate — the sweep already scopes to the owner's own board).
    AnyLinkCardsTrashed,
    /// (BT17-093 Tai & Kari): a worded "[All Turns] when your breeding area is hatched
    /// in" trigger (§6-4 hatch — an egg moved EggDeck→Breeding). Broadcast ([`crate::Event::Hatched`]
    /// `subject` is `None`); the `run` reads the event's `player` to scope it ("YOUR breeding area").
    /// Emitted ONCE per successful hatch at the single hatch choke (`Sim::try_hatch`, shared by the
    /// breeding phase and `Op::HatchDigiEgg`). Distinct from `When::WhenMoving` /
    /// `Event::MovedToBattle` (which is the Breeding→Battle promotion, §6-4 move, a different step).
    WhenHatched,
    /// M-C (ST13 RagnaLoardmon): a worded "[All Turns][Once Per Turn] when a card is removed from
    /// either player's security stack" trigger (§13-1-6 / §15-14-5) on a SURVIVING field instance.
    /// Broadcast (`Event::subject` is `None`); the `run` reads the [`Event::SecurityRemoved`]
    /// `player` if it needs to scope (RagnaLoardmon reacts to EITHER side). Resolved as a PENDING
    /// trigger at the next §15-4 stable point — never synchronously re-entering the check loop.
    WhenSecurityRemoved,
    /// M1 (ST14 Beelzemon trash-mill): a worded "when a card is trashed from your deck" trigger
    /// (§4-16 deck→trash). Two shapes share the one [`Event::DeckTrashed`], dispatched by
    /// `Sim::enqueue_deck_trashed_triggers`:
    /// * `ActiveAt::{Top,Inherited}` on a SURVIVING field instance of the trashing player —
    ///   broadcast reactor (e.g. ST14-08 Beelzemon "gain 1 memory for every 10 cards in your
    ///   trash"); the `run` gates `[Your Turn]`/`[All Turns]`/OPT and reads `ctx.game` for the
    ///   live trash count.
    /// * `ActiveAt::Deck` on the JUST-TRASHED card itself — a self-in-deck reactor (e.g. ST14-10
    ///   Beelzemon: Blast Mode "When this card is trashed from your deck, delete …"), enqueued
    ///   once per trashed copy with `iid: None`.
    ///
    /// Emitted ONLY by the deck→trash transition (`Op::TrashTopDeck`), never `[On Deletion]`.
    WhenTrashedFromDeck,
    /// G4 (BT14-077 SkullSatamon): a worded "[Your Turn][Once Per Turn] when a card in your
    /// OPPONENT's deck is trashed, …" trigger — the OPPONENT-SIDE mirror of
    /// [`When::WhenTrashedFromDeck`] (which reacts to YOUR OWN deck being milled). Both react to the
    /// SAME [`crate::Event::DeckTrashed`], but they are delivered to DIFFERENT fields by the bespoke
    /// `Sim::enqueue_deck_trashed_triggers`: the own-side `WhenTrashedFromDeck` is scanned on the
    /// deck-owner's field; THIS is scanned on the deck-owner's OPPONENT's field (the exact mirror of
    /// M8 `OpponentCardAddedToHand`). Two distinct `When`s (not one event-`player` check in the `run`)
    /// keep the ST14/BT card own-side reactors enqueued EXACTLY as before. The `run` gates
    /// `[Your Turn]` + its `[Once Per Turn]` key. Enqueued as PENDING (§15-8-3). No `ActiveAt::Deck`
    /// self shape (a card in the OPPONENT's deck has no controller-side observer).
    OpponentDeckTrashed,
    /// M2 (BT8-090 Garurumon: Black Tiger): a worded "[All Turns] when a card is added to
    /// your security stack, …" trigger (§16-6 / §3-7). The ADD mirror of
    /// [`When::WhenSecurityRemoved`]: a BROADCAST trigger ([`crate::Event::CardAddedToSecurity`]
    /// `subject` is `None`) on a SURVIVING field instance; the `run` scopes "your security" via the
    /// event's `player`. Emitted ONCE PER security-ADD op whenever ≥1 card actually entered `player`'s
    /// security stack — at every add site (`Op::ToSecurityFromDeck` ＜Recovery＞, `Op::ToSecurityFromTrash`,
    /// the to-security branch of the owned reveal batch, `Op::FieldToSecurity`, the
    /// `Op::PlaceThisCardFaceUpOnSecurity{,Bottom}` markers). A §13 check / shuffle is NOT an add, so
    /// it never emits this. Enqueued as PENDING (§15-8-3) via `emit_trigger`, resolved at the next
    /// §15-4 stable point — like `WhenSecurityRemoved`.
    CardAddedToSecurity,
    /// NEW-11 (EX11-004 Kapurimon Q5789): a worded "when face-up cards are added …, …"
    /// trigger fired specifically by a security card being FLIPPED face up (`Op::FlipSecurityFaceUp` →
    /// [`crate::Event::SecurityFlippedFaceUp`], `subject` `None` → broadcast). SEPARATE from
    /// [`Self::CardAddedToSecurity`] so only the "added ... face up" family (EX11-004, Q5789 = fires)
    /// reacts to a flip, never the "placed" family (EX11-003, Q5788 = does not). The `run` scopes the
    /// side ("your opponent's security") via the event's `player`. Enqueued PENDING like the add mirror.
    WhenSecurityFlippedFaceUp,
    /// M4 (ST14-09 BeelStarmon): a worded "[Opponent's Turn] when an opponent's Digimon attacks"
    /// trigger (§11-2) on a SURVIVING instance. Broadcast (the attacker's own `[When Attacking]`
    /// is the separate self-trigger `When::WhenAttacking`); enqueued by `Sim::emit_attacking` to
    /// the NON-attacking player's field, so the `run` already knows the attacker is the opponent.
    WhenOpponentAttacks,
    /// V5 (ST18-14 Shoto Kazama): a worded "[Your Turn] when any of your Digimon attack your
    /// opponent's Digimon" trigger (§11-2) on a SURVIVING instance of the ATTACKER'S side (e.g. a
    /// Tamer). Broadcast (the attacker's own `[When Attacking]` is the separate self-trigger
    /// `When::WhenAttacking`); enqueued by `Sim::emit_attacking` to the ATTACKING player's field —
    /// the same-side mirror of `WhenOpponentAttacks`. The `run` reads the [`Event::Attacking`]
    /// `target` (a Digimon, not the player) and may `Op::SwitchAttackTarget` to re-aim the attack.
    WhenYouAttack,
    /// NEW-5 (EX12-028 Gusokumon): a worded "[All Turns] when a Digimon attacks" trigger
    /// (§11-2) — EITHER player's attack declaration — on a SURVIVING instance. ONE printed box
    /// under a single §15-14-1 `[Once Per Turn]` key: registering the two side-specific halves
    /// (`WhenYouAttack` + `WhenOpponentAttacks`) as separate effects would mint two OPT keys and
    /// wrongly allow two activations per turn. Enqueued by the bespoke BOTH-boards sweep in
    /// `Sim::emit_attacking` (exact-`When` scan on every instance of both sides, the
    /// `AnyPlayedOrAnyDigivolved` digivolve-half discipline). The `run` reads the
    /// [`Event::Attacking`] `iid`/`target` for scoping.
    WhenAnyDigimonAttacks,
    /// M5 (ST14-11 Ai & Mako): a worded "[Your Turn] when one of your Digimon digivolves into a
    /// [purple] Digimon" trigger (§8-1) on a SURVIVING instance (e.g. a Tamer). Broadcast (the
    /// digivolving card's own `[When Digivolving]` is the separate self-trigger
    /// `When::WhenDigivolving`); enqueued by `Sim::emit_digivolved` to the digivolving player's
    /// OTHER instances. The `run` reads the [`Event::Digivolved`] `iid` to check the new top's
    /// color and gates `[Your Turn]`.
    WhenYouDigivolve,
    WhenYourTamerDigivolves,
    WhenYourDigimonOrTamerDigivolves,
    WhenOpponentDigimonOrTamerDigivolvesOrStackAdded,
    AnyCardPlayedOrAnyDigimonOrTamerDigivolved,
    OnPlayOrDigivolving,

    /// A0 (ST15): a worded "[All Turns] when an attack target is switched" trigger (§11-2-7-2/3) on
    /// a SURVIVING field instance. Fires ONLY on an ACTUAL switch of an already-declared target —
    /// the ＜Raid＞ §16-23 re-target and the §12-1-1 block switch — NOT the initial declaration.
    /// Broadcast (`Event::subject` is `None`) so a card in play reacts to the switch board-wide;
    /// the `run` scopes via the carrying instance / `[Once Per Turn]`. Emitted by the two
    /// target-mutation sites in `Sim::attack` (the only places `target` changes after declaration).
    TargetSwitched,
    /// A1 (ST16 friendship trash-mill): a worded "when one of your effects trashes a card in your
    /// hand" trigger (§4-16-2). TWO shapes share the one [`Event::HandTrashedByEffect`], gated by
    /// `ActiveAt` and dispatched by `Sim::enqueue_hand_trashed_triggers`:
    /// * `ActiveAt::{Top,Inherited}` (+ installed) on a SURVIVING field instance of the TRASHING
    ///   player — the broadcast reactor (`Event::subject` is `None`) so a Tamer / Digimon in play
    ///   reacts to a hand→trash caused by ANY of that player's effects (incl. a "by trashing N cards
    ///   in your hand" cost, §15-7 + §4-16-2); the `run` scopes via its carrying instance / OPT. Per
    ///   §4-27 / §15-5-2 a single op's batch trash ("trash up to N cards" = "a card") fires this ONCE
    ///   (not per card). E.g. ST16-13 SkullMammothmon, ST16-14 Matt Ishida.
    /// * M5 (BT6-078 SkullGreymon) — `ActiveAt::Hand` on the JUST-TRASHED card itself, a
    ///   self-in-trash reactor ("when you trash THIS card in your hand by effect …"), enqueued once
    ///   per trashed copy with `iid: None` (the card is in the trash, not on the field). The mirror of
    ///   `When::WhenTrashedFromDeck`'s `ActiveAt::Deck` self shape.
    ///
    /// Emitted ONLY by the single hand→trash choke (`Op::TrashFromHand`), which threads the
    /// just-trashed cards to the dispatcher.
    HandTrashedByEffect,
    /// (EX6-059 Barbamon): a worded "[All Turns][Once Per Turn] when your OPPONENT's hand is
    /// trashed from, …" trigger — the OPPONENT-SIDE mirror of [`When::HandTrashedByEffect`] (which
    /// reacts to YOUR OWN hand being trashed). Both react to the SAME [`crate::Event::HandTrashedByEffect`],
    /// but are delivered to DIFFERENT fields by the bespoke `Sim::enqueue_hand_trashed_triggers`: the
    /// own-side `HandTrashedByEffect` is scanned on the hand-loser's field; THIS is scanned on the
    /// hand-loser's OPPONENT's (the trashing player's) field. Two distinct `When`s (not one event-
    /// `player` check in the `run`) keep the ST16/BT24 own-side reactors enqueued EXACTLY as before — a
    /// card on the trashing player's field never sees an own-hand-trash event, because it declares
    /// `HandTrashedByEffect`, not this. The `run` reads the opponent's current hand count (Q3800 cap =
    /// 10 − that count) and gates `[All Turns]` + its `[Once Per Turn]` key (§4-27 batch: one op's
    /// batch trash fires it ONCE, not per card). Enqueued as PENDING (§15-8-3).
    OpponentHandTrashedByEffect,
    /// M10 (BT7-029/087): a worded "[Your Turn][Once Per Turn] when an effect adds a card
    /// to your hand, …" trigger (the mirror of [`When::HandTrashedByEffect`]). A BROADCAST reactor
    /// on a SURVIVING field instance of the player whose hand grew ([`crate::Event::CardAddedToHand`]
    /// `subject` is `None`), scanned Top + Inherited + installed via the bespoke
    /// `Sim::enqueue_card_added_to_hand_triggers`; the `run` scopes "your hand" via the event's
    /// `player` / its `[Once Per Turn]` key. Fired ONCE per EFFECT-driven hand-add op (§4-27 batch:
    /// an op that adds N cards fires it once, like `HandTrashedByEffect`), NOT per card.
    ///
    /// Emitted only at the EFFECT-driven hand-add chokes — `Op::MoveToHand` (trash/deck/security →
    /// hand), `Op::ReturnToHand` (field → hand), the reveal-add-to-hand path
    /// (`RevealRoute::Hand`), an EFFECT `Op::Draw`,
    /// `Op::ReturnDigivolutionCardToHand` (BT1-084 Omnimon — an under-card → hand by effect), and
    /// the `Op::ReturnThisSecurityCard` `[Security]` add (the revealed security card → the
    /// defender's hand). The distinction "effect vs rule" rides the `source: Option<&str>` already
    /// threaded into `apply_op` (`Some` = an effect produced the op, `None` = engine/rule
    /// processing): the §-rule turn-draw / the §8-1-3 digivolve draw / mulligan & opening deals are
    /// all `source == None` and do NOT fire this (they are not "an effect adds a card", Q1658). The
    /// §8-3-1 Burst-digivolve Tamer-return (`Sim::burst_digivolve`) is likewise EXCLUDED — it is a
    /// digivolution REQUIREMENT (returning the Tamer pays for the burst), not a card effect adding
    /// a card to hand, parallel to the excluded rule draw.
    CardAddedToHand,
    /// Field cards returned to hand by effects or rules; listeners filter the frozen members.
    WhenCardReturnedToHand,
    /// M8 (BT10-077 MadLeomon): a worded "[Opponent's Turn][Once Per Turn] when an effect
    /// adds cards to your OPPONENT's hand, …" trigger — the OPPONENT-SIDE mirror of
    /// [`When::CardAddedToHand`] (which reacts to YOUR OWN hand growing). Both react to the SAME
    /// [`crate::Event::CardAddedToHand`], but they are delivered to DIFFERENT fields by the bespoke
    /// `Sim::enqueue_card_added_to_hand_triggers`: the own-side `CardAddedToHand` is scanned on the
    /// hand-grower's field; THIS is scanned on the hand-grower's OPPONENT's field. Two distinct
    /// `When`s (not one event-`player` check in the `run`) keep the BT7 own-side reactors enqueued
    /// EXACTLY as before — a BT7 card on the opponent's field never sees an opponent-hand-grew event,
    /// because it declares `CardAddedToHand`, not this. The `run` reads the event's `count` (how many
    /// the one effect added) to act "that many" times (Q1999: a net-zero draw-then-trash still fires,
    /// trashing the number ADDED) and gates `[Opponent's Turn]` + its `[Once Per Turn]` key (Q1998:
    /// one effect at a time — per-op enqueue + OPT). Enqueued as PENDING (§15-8-3).
    OpponentCardAddedToHand,
    /// N7 (BT17-028 AncientGarurumon): a worded "[Your Turn][Once Per Turn] when an effect
    /// adds cards to your OR your opponent's hand, …" trigger — ONE printed box listening to BOTH
    /// hand-grow directions under a single §15-14-1 `[Once Per Turn]` key (splitting it into a
    /// `CardAddedToHand` + `OpponentCardAddedToHand` pair would mint two `(iid, source, effect_idx)`
    /// keys and wrongly allow two activations per turn, the `WhenPlayedOrYouDigivolve` precedent).
    /// Both halves react to the SAME [`crate::Event::CardAddedToHand`]; the bespoke
    /// `Sim::enqueue_card_added_to_hand_triggers` scans this `When` on BOTH the hand-grower's field
    /// (own-hand-grew) AND the grower's opponent's field (opp-hand-grew), so the carrier sees either
    /// direction with `controller` = the reacting player. The `run` scopes "your turn" / "your
    /// opponent adds …" itself.
    CardAddedToEitherHand,
    WhenPlayedOrYouDigivolve,
    /// N4 (ST22-01/06): a worded "when you use an Option card" trigger (§9-1) on a SURVIVING
    /// field instance. Broadcast (`Event::subject` is `None`); the `run` reads the
    /// [`Event::OptionUsed`] `player`/`card` to scope it (own side / the used card's colour).
    /// Emitted ONLY by the single option-USE core (`Sim::use_option_card` — the action use AND
    /// every effect-driven use via `Op::UseOptionFree`); a `[Security]` Option resolution and a
    /// ＜Delay＞ `ActivateMain` are NOT uses (§9-1 "using" vs §4-22 "activating without using"),
    /// so they never emit it.
    WhenOptionUsed,
    /// N4 (ST22-01): ONE printed box listening to BOTH "when you use an Option card" AND "when
    /// a card is removed from a security stack" under a single `[Once Per Turn]` key — the M4
    /// dual-event pattern (`WhenPlayedOrYouDigivolve`): splitting it into two effects would mint
    /// two §15-14-1 keys and wrongly allow two activations per turn. [`When::responds_to`] makes
    /// it match both the `Event::OptionUsed` and `Event::SecurityRemoved` broadcasts wherever
    /// either half is dispatched (all sites go through `collect_responders`). The `run` branches
    /// on the carried [`Event`] if the halves differ.
    WhenOptionUsedOrSecurityRemoved,
    /// N5 (ST22-05): ONE printed box listening to this card's own `[On Play]`, `[When
    /// Digivolving]` AND `[When Attacking]` self-triggers under a single `[Once Per Turn]` key
    /// (M4 pattern — three separate effects would mint three §15-14-1 keys and allow e.g. a
    /// play→attack double fire in one turn). [`When::responds_to`] matches all three self-trigger
    /// events; every emit site (`Event::Played` / `Event::Digivolved` via `emit_digivolved`'s
    /// `emit_trigger` half / `Event::Attacking` via `emit_attacking`) dispatches through
    /// `collect_responders`, so no bespoke sweep change is needed. The `run` may branch on the
    /// carried [`Event`].
    WhenPlayedDigivolvingOrAttacking,
    /// N1 (ST22-02/03): `[When Moving]` (Appendix A) — a self-trigger that fires when THIS
    /// Digimon **moves** from the breeding area to the battle area (§4-17-1, the §6-4
    /// breeding-phase move; the only move the engine performs). Emitted by the single move site
    /// (`Sim::breeding_phase` mode 2) via [`Event::MovedToBattle`]; a normal play is NOT a move,
    /// so it never fires this.
    WhenMoving,
    /// M2 (BT5-044 Sakuyamon): a worded "when a Digimon **moves** from the breeding area
    /// to the battle area" trigger (§4-17-1) on a SEPARATE instance observing ANOTHER Digimon's
    /// move — distinct from [`When::WhenMoving`], which is subject-keyed to the moved Digimon itself
    /// ([`Event::MovedToBattle`] `subject() == iid`, so `collect_responders` never reaches another
    /// instance). Delivered by the bespoke broadcast sweep [`crate::Sim::enqueue_moved_observers`]
    /// to BOTH players' OTHER battle instances (Top + Inherited + installed), right after the
    /// self-trigger emit; the move fires during the §6-4 BREEDING phase (Q1328), so the observer
    /// reacts then. The `run` reads the [`Event::MovedToBattle`] `owner` to scope it (e.g.
    /// "[Opponent's Turn] when your opponent's Digimon moves to the battle area" → `owner != controller`).
    WhenDigimonMovesToBattle,
    /// L1-5 (ST22): `[When Linking]` (Appendix A: "the card with the effect **becomes a link
    /// card**") — a self-trigger on the LINK CARD, authored `ActiveAt::Link` and resolved with
    /// the HOST as the acting instance (`iid = host`, so §15-4-4 drops it if the host leaves).
    /// Enqueued ONLY by the single link-completion choke (`Sim::complete_link`), which reads the
    /// effects off the JUST-linked card's def directly — never via the broadcast responder sweep,
    /// where a host's PRE-EXISTING link card's `[When Linking]` would wrongly re-fire.
    WhenLinking,
    /// A2 (ST23-13/14): a worded "when a face-down card stored under THIS Tamer is trashed
    /// (to pay a cost)" trigger — the ST23 storage-economy reactor. A SELF-trigger on the
    /// Tamer ([`crate::Event::UnderTamerTrashed`] `subject` = the Tamer, scanned Top +
    /// Inherited), so a listener on another Tamer never fires. Emitted ONLY by
    /// [`crate::Op::TrashUnderTamerFacedownBottom`] (the explicit cost/effect trash); the
    /// §4-7-8 leave-dump of stored cards does NOT emit it (the Tamer is gone). §15-8-3:
    /// enqueued as pending, resolved at the next §15-4 stable point.
    UnderTamerTrashed,
    /// A7 (ST23-05/09): ONE printed box listening to this card's own `[When Digivolving]`
    /// AND `[When Attacking]` self-triggers under a single `[Once Per Turn]` key — the M4
    /// dual-event pattern (`WhenPlayedOrYouDigivolve`): two separate effects would mint two
    /// §15-14-1 keys and wrongly allow a digivolve→attack double fire in one turn.
    /// Deliberately does NOT include `[On Play]` (that triple is the separate
    /// `WhenPlayedDigivolvingOrAttacking`, ST22-05): a hard-play must NOT fire this box.
    /// [`When::responds_to`] matches both self-trigger events; both emit sites
    /// (`emit_digivolved`'s `emit_trigger` half for `Event::Digivolved`, `emit_attacking`'s
    /// `emit_trigger` for `Event::Attacking`) dispatch through `collect_responders`, so no
    /// bespoke sweep change is needed. The `run` may branch on the carried [`crate::Event`].
    WhenDigivolvingOrAttacking,
    /// M5 (BT24-013/026): ONE printed box listening to this card's own `[On Play]`
    /// AND `[When Attacking]` self-triggers under a single `[Once Per Turn]` key — the M4
    /// dual-event pattern (`WhenPlayedOrYouDigivolve`): two separate effects would mint two
    /// §15-14-1 keys and wrongly allow a play→attack double fire in one turn. Deliberately
    /// does NOT include `[When Digivolving]` (that triple is `WhenPlayedDigivolvingOrAttacking`,
    /// ST22-05): a digivolve must NOT fire this box. [`When::responds_to`] matches both
    /// self-trigger events; both emit sites (`Event::Played` via the play chokes,
    /// `Event::Attacking` via `emit_attacking`) dispatch through `collect_responders`, so no
    /// bespoke sweep change is needed. The `run` may branch on the carried [`crate::Event`].
    WhenPlayedOrAttacking,
    /// M9 (BT24-062): ONE printed box listening to this card's own `[End of Attack]`
    /// AND the broadcast `[End of Opponent's Turn]` under a single `[Once Per Turn]` key — the
    /// M4 dual-event pattern (two effects would mint two §15-14-1 keys and wrongly allow e.g.
    /// an end-of-opponent-turn attack's `[End of Attack]` plus the turn-end half to double-fire
    /// in one turn). [`When::responds_to`] matches both halves: [`crate::Event::AttackEnded`]
    /// is subject-keyed to the attacker (`Sim::attack`'s §11-6 emit), and
    /// [`crate::Event::OpponentTurnEnded`] arrives via `emit_non_turn_player_trigger` — both
    /// dispatch through `collect_responders`, so no bespoke sweep change is needed.
    EndOfAttackOrEndOfOpponentTurn,
    /// M-A (ST24-11 Rosemon): ONE printed box listening to BOTH "when any of your opponent's
    /// Digimon or Tamers suspend" AND "when effects trash cards from under your Tamers" under
    /// a single `[Once Per Turn]` key — the M4 dual-event pattern (§15-14-1 keys per effect:
    /// two effects would mint two keys and wrongly allow two activations per turn).
    /// [`When::responds_to`] matches both halves:
    /// * the [`crate::Event::Suspended`] half is a broadcast (`subject` is `None`), so
    ///   `collect_responders` delivers it board-wide (`Sim::suspend` emits for Tamers too —
    ///   no card-type gate); the `run` scopes "your opponent's" via the event's `owner`.
    /// * the [`crate::Event::UnderTamerTrashed`] half is subject-keyed to the paying Tamer
    ///   (the A2 self-trigger semantics ST23-13/14 rely on — unchanged), so the responder
    ///   sweep never reaches another instance; the bespoke
    ///   `Sim::enqueue_under_tamer_trashed_observers` sweep (at the single
    ///   [`crate::Op::TrashUnderTamerFacedownBottom`] emit choke) delivers it to the Tamer
    ///   OWNER's other battle instances. The `run` scopes "your Tamers" via the event's
    ///   `player`.
    WhenSuspendedOrUnderTamerTrashed,
    /// N2 (BT2-085 Joe Kido): a worded "when one of your[/your opponent's]
    /// **digivolution cards is trashed**" trigger (§4-3-2 — a card BENEATH a stack's active
    /// top, i.e. a true digivolution card; NOT the active top, NOT a link card). A BROADCAST
    /// trigger ([`crate::Event::DigivolutionCardTrashed`] `subject` is `None`), scanned Top +
    /// Inherited + installed via `collect_responders`; the `run` scopes "your[/opponent's]" via
    /// the event's `owner`. Emitted ONCE per trashing event whenever ≥1 digivolution under-card
    /// of a Digimon reaches the trash — at the single under-count choke
    /// (`Sim::note_digivolution_cards_trashed`), called from every whole-stack-leave /
    /// explicit-trash-digivolution site. Falls in the `_ => Category::Trigger` arm.
    DigivolutionCardTrashed,
    /// M1 (BT10-006/072/073/075/076): a worded "[Opponent's Turn] when an effect trashes
    /// **this digivolution card**, …" trigger — the SELF-IN-TRASH mirror of the BROADCAST
    /// [`When::DigivolutionCardTrashed`] (BT2-085, which reacts on SURVIVING field instances).
    /// Scanned NOT on a field instance but on the JUST-TRASHED digivolution card itself
    /// (`ActiveAt::Inherited` — a digivolution card is an inherited-box source), dispatched by the
    /// same single under-count choke (`Sim::note_digivolution_cards_trashed`) over the cards it
    /// trashed, enqueued as PENDING (§15-8-3) with `iid: None` (the card no longer has a board
    /// instance). Fires ONLY when an EFFECT did the trashing (Q1931: whether YOUR or OPPONENT's
    /// effect — gated by the choke's `by_effect`, true for the explicit trash ops / a top-moved-away
    /// residue / an effect deletion, false for a §14 battle / §17 / DpZero leave). The `run`
    /// reads the [`crate::Event::ThisDigivolutionCardTrashed`] `owner`/`card` (e.g. ＜Draw 1＞ / gain
    /// 1 memory) and gates `[Opponent's Turn]`. Mirrors [`When::TrashedAsDigiBurstCost`]'s self shape.
    ThisDigivolutionCardTrashed,
    /// One or more cards were placed under this Tamer (§4-4-2, §15-5-2).
    PlacedUnderTamer,
    /// M2 (BT10-009/013/024/066/111): a worded "[All Turns] when this Digimon would be
    /// deleted, …" self-trigger that runs its ops but does NOT prevent the deletion (the Digimon
    /// still leaves — contrast [`When::WouldBeDeleted`], a `Category::Immediate` returning
    /// [`CardOutcome::Prevent`]). A `Category::Trigger` self-reaction (subject = the leaving instance,
    /// scanned Top + Inherited) ordered with preventing reactions by `Sim::delete` (Q2212),
    /// BEFORE the stack scatters, so the `run` can
    /// still read its OWN about-to-leave digivolution stack (＜Material Save N＞ / DarkKnightmon's
    /// return-and-play). The engine applies its `CardOutcome::Sequence` then proceeds with the deletion.
    /// `[All Turns]` per the printed cards; the `run` may gate via the carrying instance.
    WouldBeDeletedSelf,
    /// Non-replacing self observer of an attempted leave, carried by `Event::WouldLeave`.
    /// Ordered with prevention before removal, including Top, Inherited, Link and installed
    /// effects. Prevention does not cancel a still-live observer (Q3681). Its Ops/Then/Paid
    /// completes before the next reaction; a terminal Prevent is ignored. The separate timing
    /// keeps it out of the subject-keyed replacement and definite-leave observer scans.
    WouldLeaveSelf,
    /// A card actually left the battle area; facts describe it immediately before departure.
    AnyLeftBattle,
    // ── activation-type (§15-8-4): player declares in their Main phase ──
    Main,
    /// `[Counter]` (§11-3): a special activation-type at counter timing.
    Counter,
    // Immediate effects interrupt before the cause; Prevent replaces it (§15-8-5).
    WouldBeDeleted,
    WouldLeave,
    WouldBePlayed,
    /// G6 (BT12-102 Great Maelstrom): the §9-1 OPTION-USE mirror of [`When::WouldBePlayed`]
    /// — "when you would USE this card …, by [paying X], reduce the use cost by N". A
    /// `Category::Immediate` self-card window opened by the option-USE path (`Sim::poll_would_be_used`)
    /// just before the §9-1-9 use cost is paid. The `run` returns [`CardOutcome::Prevent`] with
    /// [`Replace::ReduceUseCost`] and a `cost` (the "by placing 1 …" payment); reductions SUM across
    /// willing responders (§16-10), floored at 0 (§1-3-9). Distinct from `WouldBePlayed` (a PLAY, never
    /// a use) — an Option is USED, never played, so the play path never opens this and vice-versa.
    WouldBeUsed,
    /// A3 (ST23-03/11): the §16-10 ＜Digisorption＞ shape applied to a DIGIVOLUTION — "when
    /// this Digimon would digivolve into [predicate], by [paying X], reduce the digivolve
    /// cost by N". A SELF-keyed immediate ([`crate::Event::WouldDigivolve`] `subject` = the
    /// digivolving instance), polled by `Sim::poll_would_digivolve` AFTER the §8-1-2-1 line
    /// choice and BEFORE the cost is paid (§8-1-2-4: "when digivolution would occur"
    /// immediates trigger right after reveal & source-card choice). Returns
    /// [`CardOutcome::Prevent`] with [`Replace::ReduceDigivolveCost`]; reductions SUM across
    /// willing responders (§16-10 "multiple instances overlap"), floored at 0 (§1-3-9).
    /// Opened ONLY by the standard `Sim::digivolve` hand-digivolve — the card text reads
    /// "when this Digimon would digivolve into a … card", i.e. the normal §8-1 digivolution;
    /// DNA / burst / app-fusion / ＜Blast Digivolve＞ never open the window.
    WouldDigivolve,
    /// Change the subject of a Digisorption suspension to an opponent's Digimon.
    WouldSuspendForDigisorption,
    /// Immediate effects observing attempted leaves anywhere on the controller's board.
    /// Preventing and non-preventing effects share the same activation window.
    WouldLeaveBoard,
    /// B1 (BT25-004 Tapmon inherited / BT25-045 Onmon): the §10-1-2-3 "when linking
    /// would occur" immediate — "when a [predicate] card would link to this Digimon, you may
    /// reduce the cost by N". HOST-keyed ([`crate::Event::WouldLink`] `subject` = the Digimon
    /// being linked TO — the card text is "link to THIS Digimon"), so the standard responder
    /// sweep reaches the host's Top + Inherited (Tapmon's buried box) + Link + installed boxes.
    /// Polled by `Sim::poll_would_link` at BOTH link-cost pay sites — the player `Action::Link`
    /// path and the effect-driven `Op::LinkCard` remainder-cost path (the wording is
    /// link-source-agnostic) — after the link card + target are determined and BEFORE the cost
    /// is paid (§10-1-3 procedure order). Returns [`CardOutcome::Prevent`] with
    /// [`Replace::ReduceLinkCost`]; reductions SUM across willing responders (§16-10), floored
    /// at 0 (§1-3-9). The optional "you may" + `[Once Per Turn]` live in the card's `run`/flag.
    WouldLink,
    /// M7 (BT10-084 Tactimon): a worded "[Opponent's Turn] when an effect would trash one
    /// of your OTHER Digimon's digivolution cards, you may trash THIS Digimon's digivolution cards
    /// instead" §15-8-5 replacement. A `Category::Immediate` REDIRECT polled by the bespoke
    /// `Sim::poll_would_trash_digivolution` at every trash-digivolution op entry
    /// ([`crate::Op::TrashBottomDigivolution`] / [`crate::Op::TrashChosenDigivolution`] /
    /// [`crate::Op::TrashTopDigivolution`] / [`crate::Op::TrashDigivolutionAt`]) when the original
    /// target is a FRIENDLY Digimon OTHER than the responder. [`crate::Op::DeDigivolve`]
    /// is NOT one of them — Q4563 rules that a peel removes the cards stacked ABOVE, never
    /// digivolution cards, so the window this replacement lives in (Q2002, "would trash one of
    /// your other Digimon's **digivolution cards**") never opens for it. The responder's `run` reads the
    /// [`crate::Event::WouldTrashDigivolution`] `target` + `shape`, does its own yes/no gate, and on
    /// opt-in returns [`CardOutcome::Prevent`] with `replace: `[`Replace::PreventLeave`] (overloaded
    /// inside THIS window to mean "I take it") and the `cost` ops carrying the REDIRECTED trash on
    /// THIS Digimon's own stack — mirroring the `shape` (bottom-N / top-N / chosen-N; the card does
    /// its own pick for the "choose" shape, chooser = the activating player per Q2005).
    /// The poll applies that cost (the redirect) and tells the original op to SKIP its own trash.
    /// Pushing the per-shape reproduction into the responding card (the pure-effect model) keeps the
    /// engine poll generic. For a multi-target
    /// "top 3 of ALL opp Digimon" → single redirect (Q2004) falls out of the per-target ops + OPT;
    /// the "by trashing N" cost-met re-evaluation against the responder (Q2006) is the card's concern.
    WouldTrashDigivolution,
    /// Before a fixed deck batch moves; its members expose positions, never faces.
    WouldTrashDeck,
    /// Ordinary immediate processing before deck trash; cannot replace that processing.
    BeforeDeckTrash,
    /// M3 (BT11-065 Snatchmon): a worded "when [Vemmon] is placed from THIS Digimon's
    /// digivolution cards at the bottom of its owner's deck, …" trigger — the deck-bottom-return
    /// CHOKE mirror of [`When::ThisDigivolutionCardTrashed`] (which is the trash choke). A SELF
    /// trigger keyed to the HOST whose under-card left ([`crate::Event::DigivolutionCardReturnedToDeckBottom`]
    /// `subject` = `host`, scanned Top + Inherited — Snatchmon's reactor is its OWN inherited box),
    /// so a listener on another Digimon never fires. Emitted ONCE PER returned card from the single
    /// choke (`Sim::return_digivolution_cards_to_deck_bottom`, the only op that returns under-cards to
    /// the deck bottom — `Op::ReturnDigivolutionCardsToDeckBottom`, which the BT11-062/064 X-Antibody
    /// & BT11-111 Galacticmon prevent-leave costs all route through). The `run` reads the event's
    /// `card` (gates "[Vemmon] in name") + `host`/`owner`, and unsuspends + grants ＜Blocker＞.
    /// `Category::Trigger`. NOT a broadcast — host-keyed, like `ThisDigivolutionCardTrashed`.
    DigivolutionCardReturnedToDeckBottom,
    /// A2 (BT25-029 MirageGaogamon): ONE printed box listening to BOTH "when effects
    /// add cards to your OPPONENT's hand" AND "when effects trash cards from under your Tamers"
    /// under a single §15-14-1 `[Once Per Turn]` key — the M4 dual-event pattern (two effects
    /// would mint two `(iid, source, idx)` keys and wrongly allow two activations per turn;
    /// precedent `WhenOptionUsedOrSecurityRemoved` / `WhenSuspendedOrUnderTamerTrashed`).
    /// [`When::responds_to`] matches both halves:
    /// * the [`crate::Event::CardAddedToHand`] half rides the bespoke
    ///   `Sim::enqueue_card_added_to_hand_triggers` opponent-side scan (want =
    ///   `OpponentCardAddedToHand`, which `responds_to` widens to this box) — the reacting
    ///   player is the hand-grower's OPPONENT, exactly like `When::OpponentCardAddedToHand`.
    /// * the [`crate::Event::UnderTamerTrashed`] half is subject-keyed to the paying Tamer
    ///   (unchanged A2 ST23 semantics), so the bespoke
    ///   `Sim::enqueue_under_tamer_trashed_observers` owner-board sweep additionally scans this
    ///   `When` (mirroring the `WhenSuspendedOrUnderTamerTrashed` delivery). The `run` branches
    ///   on the carried [`crate::Event`] if the halves differ.
    OpponentHandAddedOrUnderTamerTrashed,
    /// A3 (BT25-060 Rebootmon): ONE printed box listening to BOTH "when this Digimon
    /// gets linked" AND "when this Digimon unsuspends" under a single §15-14-1 `[Once Per Turn]`
    /// key — the M4 dual-event pattern. [`When::responds_to`] matches both halves with ZERO new
    /// sweeps:
    /// * the linked half rides the existing [`crate::Sim::enqueue_any_linked_observers`] sweep
    ///   (want = `AnyLinked`, widened by `responds_to`) — scanned over the LINKING player's own
    ///   board, carrying [`crate::Event::Linked`];
    /// * the unsuspend half rides the [`crate::Event::Unsuspended`] broadcast through
    ///   `collect_responders` (subject `None`).
    ///
    /// BOTH halves reach every board instance of the relevant side, so a "THIS Digimon" box
    /// must gate `host == ctx.self_iid` (linked half) / `iid == ctx.self_iid` (unsuspend half)
    /// in its `run` — the BT21 N7 `AnyLinked` convention.
    AnyLinkedOrUnsuspended,
    AnyPlayedOrAnyDigivolved,
    DigimonPlayedOrDigivolvedByEffect,
    WhenPlayedOrOptionPlacedInBattle,
    /// N2 (BT12-088 Takuya Kanbara inherited): a worded "[Your Turn][Once Per Turn] when
    /// this Digimon checks an opponent's security, …" trigger (§13). A SELF-trigger keyed to the
    /// CHECKER ([`crate::Event::SecurityChecked`] `subject` = the attacker, scanned Top + Inherited —
    /// Takuya's reactor is its OWN inherited box), so a listener on another Digimon never fires.
    /// Emitted ONCE per `Sim::security_check` invocation (Q2222: after the checked cards' [Security]
    /// effects resolve, before the Security-Digimon battle) — enqueued as PENDING (§15-8-3), so it
    /// resolves at the next §15-4 stable point. The `run` reads its own effective DP at activation
    /// (Q2220: the ≥10000 threshold is evaluated when the trigger ACTIVATES). `Category::Trigger`.
    SecurityChecked,
    /// N6 (BT20-052 Oblivimon / BT20-055 Invisimon): a worded "[Your Turn] when YOUR
    /// Digimon check FACE-UP security cards, …" trigger. The reactor (Oblivimon/Invisimon) is a
    /// DIFFERENT instance than the checker, so it CANNOT use the subject-keyed
    /// [`crate::Event::SecurityChecked`] (`subject` = the attacker, so `collect_responders` never
    /// reaches a non-checker instance — the same limitation that forced [`When::WhenAllyWinsBattle`]
    /// / [`When::WhenOpponentDigivolvesOrStackAdded`]). Delivered by the bespoke BROADCAST sweep
    /// [`crate::Sim::enqueue_security_checked_observers`] over the CHECKER CONTROLLER's OWN battle
    /// instances (Top + Inherited + installed, INCLUDING the checker — its own self-trigger is the
    /// DISTINCT `When::SecurityChecked`, so no double-fire), fired from `Sim::security_check`. The
    /// sweep enqueues these observers ONLY when the check looked at a FACE-UP card
    /// ([`crate::Event::SecurityChecked`] `face_up`), so the face-up condition is enforced at
    /// dispatch (the `run` need not re-gate it). `Category::Trigger`. Does NOT widen the
    /// subject-keyed `Event::SecurityChecked`.
    WhenYouCheckFaceUpSecurity,
    /// NEW-1 (EX5-053 Baihumon ACE): a worded "[Opponent's Turn][Once Per Turn] when YOUR
    /// security is checked, if that card is a [Deva] Digimon, play it without battling and without
    /// paying the cost" trigger (§13-1-8). The reactor (Baihumon) is a DIFFERENT instance than the
    /// attacker (it sits on the security OWNER / defender's field), so it CANNOT use the
    /// subject-keyed [`crate::Event::SecurityChecked`] (`subject` = the attacker) — like
    /// [`When::WhenYouCheckFaceUpSecurity`] but on the OWNER side, and it needs the REVEALED card's
    /// identity to gate on "[Deva] Digimon". Delivered by the bespoke SYNCHRONOUS sweep
    /// [`crate::Sim::poll_own_security_check_reactors`] over the security OWNER's own battle
    /// instances (Top + installed), run AFTER the checked card's own `[Security]` and BEFORE the
    /// §13-1-8-3 battle so a reactor that plays the checked card does so "without battling". The
    /// carrier is [`crate::Event::OwnSecurityCardChecked`] (`owner` + the revealed `card`); the
    /// reactor returns the reused [`crate::Op::PlayThisSecurityCard`] marker to play the just-checked
    /// card to the owner's field for free (`SecResolve::ConsumedNow`: suppress battle + trash). Never
    /// via `emit_trigger`. `Category::Trigger`.
    WhenOwnSecurityChecked,
    /// M4 (BT11-088 Bagramon): a worded "[All Turns] when an opponent's Digimon digivolves
    /// OR an effect adds cards to the digivolution cards of an opponent's Digimon, …" trigger. The
    /// reactor (Bagramon) is a DIFFERENT instance than the digivolving / added-to opponent Digimon,
    /// so it CANNOT use the subject-keyed [`crate::Event::Digivolved`] / [`crate::Event::UnderPlaced`]
    /// (`collect_responders` never reaches a non-subject instance — the same limitation that forced
    /// [`When::WhenAllyWinsBattle`] / [`When::WhenDigimonMovesToBattle`]). Delivered by the bespoke
    /// BROADCAST sweep [`crate::Sim::enqueue_opponent_digivolve_or_stack_add_observers`] over the
    /// OPPONENT-of-the-event-owner's board (Top + Inherited + installed), fired from (a) the
    /// `Sim::emit_digivolved` choke and (b) the under-add choke (`Sim::emit_under_placed_typed`, the single
    /// `Event::UnderPlaced` emit point shared by `Op::PlaceUnderAsDigivolution` /
    /// `PlaceHandCardUnderAsDigivolution` / `PlaceTrashCardsUnder` / the under-Tamer move). The `run`
    /// reads the [`crate::Event::OpponentDigivolvedOrStackAddedTo`] `owner` (= the affected Digimon's
    /// controller, the reactor's OPPONENT) — `[Once Per Turn]` collapses the two halves to one
    /// activation. Exact `When` match in the sweep (not `responds_to`): a stand-alone `When` with no
    /// dual-event arm. `Category::Trigger`. Does NOT widen the subject-keyed `Event::Digivolved`.
    WhenOpponentDigivolvesOrStackAdded,
    AnyCardPlayedOrAnyDigivolved,
    WhenTamerPlayedOrSuspended,
    /// (ST17-08 MegaGargomon ACE / BT21-029 Medusamon): ONE printed box listening to
    /// BOTH `[When Digivolving]` and `[End of Attack]` under a single §15-14-1 `[Once Per Turn]`
    /// key — the A7 `WhenDigivolvingOrAttacking` pattern one timing later. Two split effects
    /// would mint two OPT keys and wrongly allow two activations a turn where the card prints
    /// one. Both halves are SUBJECT-keyed events on the box's own instance
    /// ([`crate::Event::Digivolved`] → `WhenDigivolving`; [`crate::Event::AttackEnded`] →
    /// `EndOfAttack`), already dispatched through `collect_responders`, so
    /// [`When::responds_to`] widening is the ONLY wiring. The `run` may branch on the carried
    /// [`crate::Event`].
    WhenDigivolvingOrEndOfAttack,
    /// (BT21-029 Medusamon): ONE printed box listening to BOTH "when any of your
    /// opponent's Digimon are deleted" AND "[their] security stack is removed from" under a
    /// single §15-14-1 `[Once Per Turn]` key — the M-A dual-event pattern. Halves:
    /// * the deletion half rides the bespoke surviving-instance reactive sweep in
    ///   `Sim::emit_deleted` (widened from the exact `OnAnyDeletion` match to `responds_to`,
    ///   carrying [`crate::Event::Deleted`]);
    /// * the security half rides the [`crate::Event::SecurityRemoved`] broadcast through
    ///   `collect_responders`.
    ///
    /// The `run` branches on the carried [`crate::Event`] to scope "your opponent's".
    OnAnyDeletionOrSecurityRemoved,
}

/// §15-8: which of the three non-persistent effect categories a [`When`] is —
/// they fire by different engine mechanisms.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    /// §15-8-3 — enqueue as pending, resolve in §15-4-3 turn-player/derived order.
    Trigger,
    /// §15-8-4 — the player optionally declares it (Main/Counter); not auto-fired.
    Activation,
    /// §15-8-5 — interrupts synchronously *before* the causing action commits.
    Immediate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DigivolutionSubject {
    Digimon,
    Tamer,
    DigimonOrTamer,
}

impl When {
    pub const fn digivolution_subject(self) -> Option<DigivolutionSubject> {
        use DigivolutionSubject::*;
        match self {
            Self::WhenYourTamerDigivolves => Some(Tamer),
            Self::WhenYourDigimonOrTamerDigivolves
            | Self::WhenOpponentDigimonOrTamerDigivolvesOrStackAdded
            | Self::AnyCardPlayedOrAnyDigimonOrTamerDigivolved => Some(DigimonOrTamer),
            Self::WhenYouDigivolve
            | Self::WhenPlayedOrYouDigivolve
            | Self::WhenOpponentDigivolvesOrStackAdded
            | Self::AnyPlayedOrAnyDigivolved
            | Self::AnyCardPlayedOrAnyDigivolved
            | Self::DigimonPlayedOrDigivolvedByEffect => Some(Digimon),
            _ => None,
        }
    }

    /// Whether this printed heading includes the requested timing; broadcast aliases do not.
    pub fn includes_timing(self, timing: When) -> bool {
        self == timing
            || (matches!(
                self,
                Self::OnPlayOrDigivolving
                    | Self::WhenPlayedDigivolvingOrAttacking
                    | Self::WhenDigivolvingOrAttacking
                    | Self::WhenPlayedOrAttacking
                    | Self::EndOfAttackOrEndOfOpponentTurn
                    | Self::WhenDigivolvingOrEndOfAttack
            ) && self.responds_to(timing))
    }

    pub fn category(self) -> Category {
        match self {
            When::Main | When::Counter => Category::Activation,
            When::WouldBeDeleted
            | When::WouldLeave
            | When::WouldBePlayed
            | When::WouldBeUsed
            | When::WouldDigivolve
            | When::WouldSuspendForDigisorption
            | When::WouldLink
            | When::WouldLeaveBoard
            | When::WouldTrashDeck
            | When::BeforeDeckTrash
            | When::WouldTrashDigivolution => Category::Immediate,
            _ => Category::Trigger,
        }
    }

    /// M4: whether an effect declaring `self` reacts to an event whose canonical
    /// [`crate::Event::matches`] timing is `event_when`. Identity for every variant except the
    /// dual-event [`When::WhenPlayedOrYouDigivolve`], which reacts to BOTH the `WhenPlayed`
    /// broadcast and the `WhenYouDigivolve` digivolution sweep (one effect, one OPT key). The
    /// single matching rule shared by `collect_responders` and the bespoke `emit_digivolved`
    /// sweep, so the two dispatch paths can't disagree.
    pub(crate) fn responds_to(self, event_when: When) -> bool {
        match self {
            Self::WhenYourTamerDigivolves | Self::WhenYourDigimonOrTamerDigivolves => {
                return event_when == Self::WhenYouDigivolve || self == event_when;
            }
            Self::WhenOpponentDigimonOrTamerDigivolvesOrStackAdded => {
                return event_when == Self::WhenOpponentDigivolvesOrStackAdded
                    || self == event_when;
            }
            Self::AnyCardPlayedOrAnyDigimonOrTamerDigivolved => {
                return Self::AnyCardPlayedOrAnyDigivolved.responds_to(event_when)
                    || self == event_when;
            }
            Self::OnPlayOrDigivolving => {
                return matches!(event_when, Self::OnPlay | Self::WhenDigivolving)
                    || self == event_when;
            }
            _ => {}
        }

        self == event_when
            || (self == When::BeforeDeckTrash && event_when == When::WouldTrashDeck)
            || (self == When::WhenPlayedOrYouDigivolve
                && matches!(event_when, When::WhenPlayed | When::WhenYouDigivolve))
            // N4: the option-use/security-removal dual-event box (ST22-01) — one effect, one
            // §15-14-1 OPT key across both halves.
            || (self == When::WhenOptionUsedOrSecurityRemoved
                && matches!(
                    event_when,
                    When::WhenOptionUsed | When::WhenSecurityRemoved
                ))
            // N5: the play/digivolve/attack triple self-trigger box (ST22-05) — one effect,
            // one OPT key across all three timings.
            || (self == When::WhenPlayedDigivolvingOrAttacking
                && matches!(
                    event_when,
                    When::OnPlay | When::WhenDigivolving | When::WhenAttacking
                ))
            // A7 (ST23-05/09): the digivolve/attack dual self-trigger box — one effect, one
            // OPT key across both timings. NOT `When::OnPlay`: a hard-play must not fire it.
            || (self == When::WhenDigivolvingOrAttacking
                && matches!(event_when, When::WhenDigivolving | When::WhenAttacking))
            // M5 (BT24-013/026): the play/attack dual self-trigger box — one effect,
            // one OPT key across both timings. NOT `When::WhenDigivolving`: a digivolve must
            // not fire it (that triple is `WhenPlayedDigivolvingOrAttacking`).
            || (self == When::WhenPlayedOrAttacking
                && matches!(event_when, When::OnPlay | When::WhenAttacking))
            // M9 (BT24-062): the attack-end/opponent-turn-end dual box — one effect,
            // one OPT key across both timings (self-keyed AttackEnded + broadcast
            // OpponentTurnEnded).
            || (self == When::EndOfAttackOrEndOfOpponentTurn
                && matches!(event_when, When::EndOfAttack | When::EndOfOpponentTurn))
            // M-A (ST24-11): the suspend/under-Tamer-trash dual-event box — one effect, one
            // §15-14-1 OPT key across both halves. The `Suspended` broadcast reaches it via
            // `collect_responders`; the subject-keyed `UnderTamerTrashed` additionally rides
            // the bespoke `enqueue_under_tamer_trashed_observers` owner-board sweep.
            || (self == When::WhenSuspendedOrUnderTamerTrashed
                && matches!(event_when, When::WhenSuspended | When::UnderTamerTrashed | When::AnyUnderTamerTrashed))
            // N7 (BT17-028): the both-hand-grow dual-direction box — one effect, one OPT
            // key across "your hand grew" + "your opponent's hand grew". The bespoke hand-add
            // dispatch scans this `When` directly (see `enqueue_card_added_to_hand_triggers`), but
            // mirroring the other combined Whens here keeps `responds_to` total.
            || (self == When::CardAddedToEitherHand
                && matches!(
                    event_when,
                    When::CardAddedToHand | When::OpponentCardAddedToHand
                ))
            // A2 (BT25-029): the opponent-hand-add / under-Tamer-trash dual-event box —
            // one effect, one §15-14-1 OPT key across both halves. The hand-add half rides the
            // bespoke opponent-side scan (want = `OpponentCardAddedToHand`); the subject-keyed
            // `UnderTamerTrashed` half rides the subject emit (a box ON the paying Tamer) plus the
            // bespoke `enqueue_under_tamer_trashed_observers` owner-board sweep (M-A precedent).
            || (self == When::OpponentHandAddedOrUnderTamerTrashed
                && matches!(
                    event_when,
                    When::OpponentCardAddedToHand | When::UnderTamerTrashed | When::AnyUnderTamerTrashed
                ))
            // A3 (BT25-060): the gets-linked / unsuspends dual-event box — one effect,
            // one OPT key. The linked half rides the `enqueue_any_linked_observers` sweep (want =
            // `AnyLinked`); the unsuspend half rides the `Event::Unsuspended` broadcast through
            // `collect_responders`. No new sweep needed.
            || (self == When::AnyLinkedOrUnsuspended
                && matches!(event_when, When::AnyLinked | When::WhenUnsuspended))
            || (self == When::WhenAnyCardPlayed
                && matches!(event_when, When::WhenPlayed | When::WhenTamerPlayed))
            || (self == When::AnyPlayedOrAnyDigivolved
                && matches!(event_when, When::WhenPlayed))
            // A4 (BT25-058): the effects-play / effects-digivolve dual-event box — the
            // play half rides the `enqueue_played_by_effect_triggers` sweep (want =
            // `WhenPlayedByEffect`, effect-play chokes only); the digivolve half is the
            // `emit_digivolved` both-boards sweep gated on the A4 `by_effect` provenance.
            || (self == When::DigimonPlayedOrDigivolvedByEffect
                && matches!(event_when, When::WhenPlayedByEffect))
            || (self == When::WhenPlayedOrOptionPlacedInBattle
                && matches!(
                    event_when,
                    When::WhenPlayed | When::OptionPlacedInBattle
                ))
            || (self == When::AnyCardPlayedOrAnyDigivolved
                && matches!(event_when, When::WhenPlayed | When::WhenTamerPlayed))
            // NEW-2 (AD1-016): the Tamer-played / suspended dual-event box — both halves
            // are broadcasts through `collect_responders` (the M-A precedent), one OPT key.
            || (self == When::WhenTamerPlayedOrSuspended
                && matches!(event_when, When::WhenTamerPlayed | When::WhenSuspended))
            // (ST17-08/BT21-029): the digivolve/attack-end dual self-trigger box — one
            // effect, one OPT key across both timings (the A7 `WhenDigivolvingOrAttacking`
            // pattern; both halves subject-keyed through `collect_responders`).
            || (self == When::WhenDigivolvingOrEndOfAttack
                && matches!(event_when, When::WhenDigivolving | When::EndOfAttack))
            // (BT21-029): the any-deletion / security-removal dual-event box — the
            // deletion half rides the widened `emit_deleted` reactive sweep, the security half
            // the `Event::SecurityRemoved` broadcast; one OPT key across both.
            || (self == When::OnAnyDeletionOrSecurityRemoved
                && matches!(
                    event_when,
                    When::OnAnyDeletion | When::WhenSecurityRemoved
                ))
    }
}

/// WHERE the card must sit for the effect to be live — orthogonal to [`When`].
/// (Stack position OR non-battle zone, unified: an effect is active iff its
/// holder is in this location.)
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum ActiveAt {
    Top,
    Inherited,
    Link,
    Trash,
    /// A `{Breeding}` box live while its card is a DIGIVOLUTION CARD of the breeding stack — the
    /// scope of an `[Inherited]` `{Breeding}` box. §4-3-3: a Digimon gains the inherited effects
    /// of its digivolution cards, and the glossary's Inherited Effect is "active only as a
    /// digivolution card", so the stack's own top card is not one of them: a freshly hatched
    /// Digi-Egg puts out nothing until something digivolves over it. Q4943: two copies of such a
    /// card among one breeding Digimon's digivolution cards are two separate effects, so the
    /// scans deliberately do not collapse them.
    Breeding,
    /// A `{Breeding}` box live only while its card is the breeding stack's TOP card — the scope
    /// of a printed `[Effect]` `{Breeding}` box. §4-3-3: a Digimon gains only the INHERITED
    /// effects of its digivolution cards, so once something digivolves over this card its printed
    /// box is off, and a second copy of the card sitting among the digivolution cards is not a
    /// second copy of the box.
    BreedingTop,
    /// Hand effects and the use-time Main of an Option (including use from another zone).
    Hand,
    /// Only the revealed incoming card in one digivolution declaration, subject to its origin gate.
    IncomingDigivolution,
    /// Only the card being used, regardless of its source zone.
    IncomingOptionUse,
    Security,
    /// M1 (ST14-10/12): live while the card sits in the DECK, reacting to its OWN trashing from
    /// the deck (`When::WhenTrashedFromDeck`). Scanned only by `Sim::enqueue_deck_trashed_triggers`
    /// over the just-trashed cards — never by the field/zone responder sweep.
    Deck,
    /// M7 (ST14-07 Baalmon): a GRANT-ONLY effect — never live as a printed effect, only when
    /// installed onto an instance by `Op::GrantEffect` ("this Digimon gains '[On Deletion] …'
    /// until …"). The printed-effect sweeps (`collect_responders` / `enqueue_deletion_triggers`)
    /// match `ActiveAt::{Top,Inherited}` and so skip it; only the `installed` path fires it, so a
    /// granted trigger never double-fires from the card's own printed list.
    Granted,
}

impl ActiveAt {
    /// Granted boxes must be live on the battlefield; off-field declaration roles cannot be granted.
    pub fn live_in_battle_area(self) -> bool {
        match self {
            ActiveAt::Top | ActiveAt::Inherited | ActiveAt::Link | ActiveAt::Granted => true,
            ActiveAt::Hand
            | ActiveAt::IncomingDigivolution
            | ActiveAt::IncomingOptionUse
            | ActiveAt::Security
            | ActiveAt::Deck
            | ActiveAt::Trash
            | ActiveAt::Breeding
            | ActiveAt::BreedingTop => false,
        }
    }

    /// Is a box authored at this scope live on the card at `is_top` of a BREEDING stack?
    ///
    /// The one place the breeding area splits printed from inherited, mirroring the
    /// `Top`/`Inherited` split every battle-area scan makes by stack position (§4-3-3). Every
    /// breeding scan — triggers, immediate responders, would-leave, persistents, rule locks —
    /// asks this, so a printed `{Breeding}` box cannot fire from a digivolution card in one scan
    /// and not another.
    pub fn live_in_breeding_at(self, is_top: bool) -> bool {
        match self {
            // §4-3-3: an inherited box is active only as a digivolution card, so the stack's own
            // top card never supplies one — the same split the battle area makes.
            ActiveAt::Breeding => !is_top,
            ActiveAt::BreedingTop => is_top,
            _ => false,
        }
    }
}

/// The rules timing at which an effect checks its condition.
#[derive(Clone, Copy)]
pub enum EffectCondition {
    /// Evaluated once when the event queues this effect.
    AtTrigger(fn(&Ctx) -> bool),
    /// Evaluated when the effect activates, after earlier effects have resolved.
    AtActivation(fn(&Ctx) -> bool),
}

impl EffectCondition {
    pub fn at_activation(self, ctx: &Ctx) -> bool {
        match self {
            Self::AtTrigger(_) => true,
            Self::AtActivation(test) => test(ctx),
        }
    }
}

/// Locations for ordinary effect boxes. Hand roles have dedicated constructors.
#[derive(Clone, Copy)]
pub enum EffectLocation {
    Top,
    Inherited,
    Link,
    Trash,
    Breeding,
    BreedingTop,
    Security,
    Deck,
    Granted,
    #[cfg(test)]
    TestHand,
}

impl EffectLocation {
    #[cfg(test)]
    pub(crate) const fn test_from_active_at(at: ActiveAt) -> Self {
        match at {
            ActiveAt::Top => EffectLocation::Top,
            ActiveAt::Inherited => EffectLocation::Inherited,
            ActiveAt::Link => EffectLocation::Link,
            ActiveAt::Trash => EffectLocation::Trash,
            ActiveAt::Breeding => EffectLocation::Breeding,
            ActiveAt::BreedingTop => EffectLocation::BreedingTop,
            ActiveAt::Security => EffectLocation::Security,
            ActiveAt::Deck => EffectLocation::Deck,
            ActiveAt::Granted => EffectLocation::Granted,
            ActiveAt::Hand => EffectLocation::TestHand,
            ActiveAt::IncomingDigivolution | ActiveAt::IncomingOptionUse => {
                panic!("incoming card requires its typed constructor")
            }
        }
    }

    const fn active_at(self) -> ActiveAt {
        match self {
            Self::Top => ActiveAt::Top,
            Self::Inherited => ActiveAt::Inherited,
            Self::Link => ActiveAt::Link,
            Self::Trash => ActiveAt::Trash,
            Self::Breeding => ActiveAt::Breeding,
            Self::BreedingTop => ActiveAt::BreedingTop,
            Self::Security => ActiveAt::Security,
            Self::Deck => ActiveAt::Deck,
            Self::Granted => ActiveAt::Granted,
            #[cfg(test)]
            Self::TestHand => ActiveAt::Hand,
        }
    }
}

/// Hand events other than use-time Main and digivolving into this card.
#[derive(Clone, Copy)]
pub enum HandTiming {
    Counter,
    WouldBePlayed,
    WouldBeUsed,
    TrashedByEffect,
}

impl HandTiming {
    const fn when(self) -> When {
        match self {
            Self::Counter => When::Counter,
            Self::WouldBePlayed => When::WouldBePlayed,
            Self::WouldBeUsed => When::WouldBeUsed,
            Self::TrashedByEffect => When::HandTrashedByEffect,
        }
    }
}

/// Read-only registration facts used by the responder collectors.
#[derive(Clone, Copy)]
pub struct EffectMetadata {
    pub when: When,
    pub turn: TurnScope,
    pub active_at: ActiveAt,
    pub uses_per_turn: u8,
    pub condition: Option<EffectCondition>,
}

pub struct Effect {
    metadata: EffectMetadata,
    body: EffectBody,
}

enum EffectBody {
    UnderTamerPlay(&'static UnderTamerStage),
    Staged(&'static EffectStage),
    StagedIncomingDigivolution(Option<DigivolveOrigin>, &'static EffectStage),
    SharedStaged(&'static StagedEffectBox),
    Independent(fn(&crate::ActivationCtx) -> RunResult),
    Shared(&'static EffectBox),
    IncomingDigivolution(
        Option<DigivolveOrigin>,
        fn(&crate::IncomingDigivolutionCtx) -> RunResult,
    ),
}

/// One printed box owns its processing and allowance across all its timings.
#[derive(Clone, Copy)]
pub struct EffectBox {
    pub turn: TurnScope,
    pub active_at: EffectLocation,
    /// Zero means unlimited.
    pub uses_per_turn: u8,
    pub condition: Option<EffectCondition>,
    pub run: fn(&crate::ActivationCtx) -> RunResult,
}

/// Processing for an explicitly selected hand or Option-use role.
pub struct EffectProgram {
    pub turn: TurnScope,
    pub uses_per_turn: u8,
    pub condition: Option<EffectCondition>,
    pub run: fn(&crate::ActivationCtx) -> RunResult,
}

/// This card is the revealed destination of the pending digivolution.
pub struct IncomingDigivolutionBox {
    pub turn: TurnScope,
    pub uses_per_turn: u8,
    pub condition: Option<EffectCondition>,
    pub run: fn(&crate::IncomingDigivolutionCtx) -> RunResult,
}

impl StagedEffectBox {
    pub const fn at(&'static self, when: When) -> Effect {
        Effect {
            metadata: EffectMetadata {
                when,
                active_at: self.active_at.active_at(),
                turn: self.turn,
                uses_per_turn: self.uses_per_turn,
                condition: self.condition,
            },
            body: EffectBody::SharedStaged(self),
        }
    }
}

impl EffectBox {
    /// The same printed box can also be native to a security check.
    pub const fn at_security(&'static self) -> Effect {
        Effect {
            metadata: EffectMetadata {
                when: When::Security,
                active_at: ActiveAt::Security,
                turn: self.turn,
                uses_per_turn: self.uses_per_turn,
                condition: self.condition,
            },
            body: EffectBody::Shared(self),
        }
    }

    pub const fn at(&'static self, when: When) -> Effect {
        Effect {
            metadata: EffectMetadata {
                when,
                active_at: self.active_at.active_at(),
                turn: self.turn,
                uses_per_turn: self.uses_per_turn,
                condition: self.condition,
            },
            body: EffectBody::Shared(self),
        }
    }
}

impl std::ops::Deref for Effect {
    type Target = EffectMetadata;

    fn deref(&self) -> &Self::Target {
        &self.metadata
    }
}

impl Effect {
    pub const fn under_tamer_play(
        turn: TurnScope,
        stage: &'static UnderTamerStage,
        uses_per_turn: u8,
        condition: Option<EffectCondition>,
    ) -> Self {
        Self {
            metadata: EffectMetadata {
                when: When::WouldBePlayed,
                active_at: ActiveAt::Top,
                turn,
                uses_per_turn,
                condition,
            },
            body: EffectBody::UnderTamerPlay(stage),
        }
    }

    pub(in crate::internals) fn under_tamer_stage(&self) -> Option<&'static UnderTamerStage> {
        match self.body {
            EffectBody::UnderTamerPlay(stage) => Some(stage),
            _ => None,
        }
    }

    pub const fn staged(when: When, body: StagedEffectBox) -> Self {
        Self {
            metadata: EffectMetadata {
                when,
                active_at: body.active_at.active_at(),
                turn: body.turn,
                uses_per_turn: body.uses_per_turn,
                condition: body.condition,
            },
            body: EffectBody::Staged(body.stages),
        }
    }

    pub const fn staged_option_use(body: StagedProgram) -> Self {
        Self::staged_off_field(When::Main, ActiveAt::Hand, body)
    }

    pub const fn staged_hand(timing: HandTiming, body: StagedProgram) -> Self {
        Self::staged_off_field(timing.when(), ActiveAt::Hand, body)
    }

    pub const fn staged_incoming_option_use(body: StagedProgram) -> Self {
        Self::staged_off_field(When::WouldBeUsed, ActiveAt::IncomingOptionUse, body)
    }

    const fn staged_off_field(when: When, active_at: ActiveAt, body: StagedProgram) -> Self {
        Self {
            metadata: EffectMetadata {
                when,
                active_at,
                turn: body.turn,
                uses_per_turn: body.uses_per_turn,
                condition: body.condition,
            },
            body: EffectBody::Staged(body.stages),
        }
    }

    #[cfg(test)]
    pub(in crate::internals) fn same_staged_program(&self, other: &Self) -> bool {
        fn program(effect: &Effect) -> Option<&'static EffectStage> {
            match effect.body {
                EffectBody::Staged(stage) | EffectBody::StagedIncomingDigivolution(_, stage) => {
                    Some(stage)
                }
                EffectBody::SharedStaged(body) => Some(body.stages),
                _ => None,
            }
        }
        match (program(self), program(other)) {
            (Some(a), Some(b)) => std::ptr::eq(a, b),
            _ => false,
        }
    }

    pub(in crate::internals) fn declaration_available(&self, ctx: &Ctx) -> bool {
        if !crate::state::turn_scope_active(ctx.game.turn(), ctx.controller, self.turn) {
            return false;
        }
        if self
            .condition
            .is_some_and(|condition| !condition.at_activation(ctx))
        {
            return false;
        }
        // Counter enumeration carries a placeholder event; its real event is only known at execution.
        if self.when != When::Main {
            return true;
        }
        match self.body {
            EffectBody::Staged(stage) => stage.initial_cost_available(ctx),
            EffectBody::SharedStaged(body) => body.stages.initial_cost_available(ctx),
            _ => true,
        }
    }

    pub fn cost_clauses(&self) -> Vec<CostClauseRef> {
        match self.body {
            EffectBody::UnderTamerPlay(stage) => vec![CostClauseRef::UnderTamerPlay(stage)],
            EffectBody::Staged(stage) | EffectBody::StagedIncomingDigivolution(_, stage) => {
                stage.cost_clauses()
            }
            EffectBody::SharedStaged(body) => body.stages.cost_clauses(),
            _ => Vec::new(),
        }
    }

    pub const fn timing(&self) -> When {
        self.metadata.when
    }

    pub const fn new(when: When, body: EffectBox) -> Self {
        Self {
            metadata: EffectMetadata {
                when,
                active_at: body.active_at.active_at(),
                turn: body.turn,
                uses_per_turn: body.uses_per_turn,
                condition: body.condition,
            },
            body: EffectBody::Independent(body.run),
        }
    }

    pub const fn option_use(program: EffectProgram) -> Self {
        Self::off_field(When::Main, ActiveAt::Hand, program)
    }

    pub const fn hand(timing: HandTiming, program: EffectProgram) -> Self {
        Self::off_field(timing.when(), ActiveAt::Hand, program)
    }

    pub const fn incoming_option_use(program: EffectProgram) -> Self {
        Self::off_field(When::WouldBeUsed, ActiveAt::IncomingOptionUse, program)
    }

    const fn off_field(when: When, active_at: ActiveAt, program: EffectProgram) -> Self {
        Self {
            metadata: EffectMetadata {
                when,
                active_at,
                turn: program.turn,
                uses_per_turn: program.uses_per_turn,
                condition: program.condition,
            },
            body: EffectBody::Independent(program.run),
        }
    }

    pub const fn staged_hand_digivolution(program: StagedProgram) -> Self {
        Self::staged_digivolution(Some(DigivolveOrigin::Hand), program)
    }

    pub const fn staged_incoming_digivolution(program: StagedProgram) -> Self {
        Self::staged_digivolution(None, program)
    }

    const fn staged_digivolution(origin: Option<DigivolveOrigin>, program: StagedProgram) -> Self {
        Self {
            metadata: EffectMetadata {
                when: When::WouldDigivolve,
                active_at: ActiveAt::IncomingDigivolution,
                turn: program.turn,
                uses_per_turn: program.uses_per_turn,
                condition: program.condition,
            },
            body: EffectBody::StagedIncomingDigivolution(origin, program.stages),
        }
    }

    pub const fn hand_digivolution(program: IncomingDigivolutionBox) -> Self {
        Self::digivolution(Some(DigivolveOrigin::Hand), program)
    }

    pub const fn incoming_digivolution(program: IncomingDigivolutionBox) -> Self {
        Self::digivolution(None, program)
    }

    const fn digivolution(
        origin: Option<DigivolveOrigin>,
        program: IncomingDigivolutionBox,
    ) -> Self {
        Self {
            metadata: EffectMetadata {
                when: When::WouldDigivolve,
                active_at: ActiveAt::IncomingDigivolution,
                turn: program.turn,
                uses_per_turn: program.uses_per_turn,
                condition: program.condition,
            },
            body: EffectBody::IncomingDigivolution(origin, program.run),
        }
    }

    pub(in crate::internals) fn run(
        &self,
        ctx: &crate::ActivationCtx,
        _: &crate::sim::RunPermit,
    ) -> RunResult {
        self.execute(ctx)
    }

    pub(in crate::internals) fn probe(
        &self,
        ctx: &crate::ActivationCtx,
    ) -> crate::sim::ProbeVerdict {
        crate::sim::ProbeVerdict::from_run(self.execute(ctx))
    }

    pub(in crate::internals) fn can_leave_ineffective_pending_unselected(
        &self,
        ctx: &crate::ActivationCtx,
    ) -> bool {
        match self.execute(ctx) {
            Ok(OutcomeData::Nothing) => true,
            Ok(_) => false,
            Err(pause) => {
                let decision = pause.0;
                decision.prompt.intent == crate::PickIntent::MayActivate
                    && matches!(
                        decision.kind,
                        crate::DecisionKind::YesNo | crate::DecisionKind::Optional { .. }
                    )
            }
        }
    }

    fn execute(&self, ctx: &crate::ActivationCtx) -> RunResult {
        match self.body {
            EffectBody::UnderTamerPlay(stage) => stage.run(ctx),
            EffectBody::Staged(stage) => stage.activate(ctx),
            EffectBody::StagedIncomingDigivolution(origin, stage) => {
                if crate::IncomingDigivolutionCtx::new(ctx, origin).is_some() {
                    stage.activate(ctx)
                } else {
                    Ok(CardOutcome::Nothing)
                }
            }
            EffectBody::SharedStaged(body) => body.stages.activate(ctx),
            EffectBody::Independent(run) => run(ctx),
            EffectBody::Shared(body) => (body.run)(ctx),
            EffectBody::IncomingDigivolution(origin, run) => {
                match crate::IncomingDigivolutionCtx::new(ctx, origin) {
                    Some(ctx) => run(&ctx),
                    None => Ok(CardOutcome::Nothing),
                }
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn test_run(&self, ctx: &crate::ActivationCtx) -> RuntimeRunResult {
        self.execute(ctx).map(|outcome| ctx.lower_outcome(outcome))
    }

    #[cfg(test)]
    pub(crate) const fn definition(&self) -> EffectBox {
        let run = match self.body {
            EffectBody::Independent(run) => run,
            EffectBody::Shared(body) => body.run,
            EffectBody::UnderTamerPlay(_)
            | EffectBody::IncomingDigivolution(_, _)
            | EffectBody::Staged(_)
            | EffectBody::StagedIncomingDigivolution(_, _)
            | EffectBody::SharedStaged(_) => {
                panic!("typed hand boxes cannot become ordinary fixtures")
            }
        };
        EffectBox {
            turn: self.metadata.turn,
            active_at: EffectLocation::test_from_active_at(self.metadata.active_at),
            uses_per_turn: self.metadata.uses_per_turn,
            condition: self.metadata.condition,
            run,
        }
    }

    pub(crate) fn shares_box_with(&self, other: &Self) -> bool {
        match (&self.body, &other.body) {
            (EffectBody::Shared(a), EffectBody::Shared(b)) => std::ptr::eq(*a, *b),
            (EffectBody::SharedStaged(a), EffectBody::SharedStaged(b)) => std::ptr::eq(*a, *b),
            _ => false,
        }
    }

    pub(crate) fn is_use_main(&self) -> bool {
        self.when == When::Main && self.active_at == ActiveAt::Hand
    }
}

/// The result of running an effect: `Ok(Outcome)` when done, or `Err(NeedDecision)`
/// when it needs a player choice (raised via `?` inside `run`).
pub type RunResultData<I> = Result<OutcomeData<I>, NeedDecision>;
pub type RuntimeRunResult = RunResultData<crate::RuntimeIdentities>;
pub type RunResult = RunResultData<crate::CardIdentities>;
pub type CardRunResult = RunResultData<crate::CardIdentities>;

/// Raised (via `?`) from inside an effect's `run` when it needs the player to
/// answer a [`Decision`] before it can continue. The engine catches it, asks, and
/// re-runs (see [`Engine::advance`]). Not an error condition — it's a *pause*.
///
/// The [`Decision`] is boxed: `RunResult` = `Result<Outcome, NeedDecision>` is returned from every
/// effect/pick, so keeping the (large) `Decision` behind a pointer keeps the common `Ok` path small
/// (and satisfies `clippy::result_large_err`). The box is allocated only on an actual pause (rare).
#[derive(Clone)]
pub struct NeedDecision(
    #[cfg(not(test))] pub(in crate::internals) Box<Decision>,
    #[cfg(test)] pub(crate) Box<Decision>,
);

impl std::fmt::Debug for NeedDecision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NeedDecision").finish_non_exhaustive()
    }
}

impl NeedDecision {
    /// Box a [`Decision`] into a pause. The single construction path (every `ctx.pick_*` /
    /// engine-system decision raises one).
    pub(in crate::internals) fn new(decision: Decision) -> Self {
        // Mechanical enforcement — an unexplained decision (no label, no
        // source card, no attack context, no self-explanatory system intent) fails EVERY test
        // that reaches it, so the whole per-card corpus doubles as a scanner. Test builds only:
        // the engine's no-panic guarantee for production stays intact (the soak harness covers
        // integration paths with an explicit assert instead).
        #[cfg(test)]
        assert!(
            decision.is_explained(),
            "unexplained decision raised: chooser={} intent={:?} prompt={:?}",
            decision.chooser,
            decision.prompt.intent,
            decision.prompt,
        );
        #[cfg(test)]
        crate::trace::record("DEC", decision.prompt.cause.as_deref(), &decision);
        NeedDecision(Box::new(decision))
    }
}

#[cfg(test)]
mod pause_opacity_tests {
    use super::*;

    #[test]
    fn pause_debug_does_not_publish_prompt_or_candidate_identity() {
        let mut prompt = DecisionPrompt::system(PickIntent::Breeding);
        prompt.source_iid = Some(98765);
        let pause = NeedDecision(Box::new(Decision {
            chooser: 0,
            kind: DecisionKind::ChooseDigimon {
                options: vec![12345, 67890],
                allow_none: false,
                min: 1,
                max: 1,
            },
            prompt,
        }));
        assert_eq!(format!("{pause:?}"), "NeedDecision { .. }");
        assert_eq!(pause.0.prompt.source_iid, Some(98765));
    }
}

pub type Outcome = OutcomeData<crate::RuntimeIdentities>;
pub type CardOutcome = OutcomeData<crate::CardIdentities>;
pub type PendingReplacement = PendingReplacementData<crate::RuntimeIdentities>;
pub type PaidContinuation = PaidContinuationData<crate::RuntimeIdentities>;
pub type Replace = ReplaceData<crate::RuntimeIdentities>;

/// The second step of a two-step effect: a pure function of the POST-op board and the
/// step's [`Applied`] report, returning the effect's next outcome (`Ops`, `Nothing`, `Prevent`, or
/// another `Then` for a third step). Boxed and `'static` because it is a value the run RETURNS —
/// it lives inside one `Sim` pass and never touches `Game`/`Continuation` (replay re-derives it
/// by re-running step 1 with the same answers), so it may capture what step 1 chose.
pub type ThenFnData<I> = Box<dyn FnOnce(&Ctx, &AppliedData<I>) -> RunResultData<I>>;
pub type ThenFn = ThenFnData<crate::RuntimeIdentities>;

/// What running an effect produces. A normal effect yields ops; a `WouldBe*`
/// effect may yield a replacement (prevent / redirect) plus its paid cost
/// (§15-8-5 / §15-7-2 "cost paid ⇒ benefit"); a multi-step effect yields its first step's ops
/// plus a continuation that reads how they resolved (`Then`).
pub enum OutcomeData<I: crate::IdentityFamily> {
    Nothing,
    Sequence(Vec<OpData<I>>),
    Prevent(PendingReplacementData<I>),
    /// Apply `ops` (step 1), then call `then` on the post-op board with the report of
    /// what those ops actually did (which targets were really deleted, the played iid, how many
    /// digivolution cards really went, whether a cost went through in full). The engine drives
    /// this in `Sim::resolve_outcome`; pending triggers raised by step 1 wait for the WHOLE
    /// effect (§15-4-1 / §15-8-3), immediate-type interrupts inside step 1 work as always.
    /// Authoring rules: `ops` must not be empty (an empty step 1 is just step 2 — return that
    /// outcome directly), and a continuation never asks `Ctx::activation_gate` (the activation
    /// decision was step 1's first question; step 2's optional choices use `pick_yesno_prompt`).
    /// Prefer the [`OutcomeData::then_sequence`] / [`OutcomeData::paid_sequence`] constructors.
    ThenSequence {
        ops: Vec<OpData<I>>,
        then: ThenFnData<I>,
    },
    /// §15-7 "by X, Y": apply the `cost` ops, then run `then` only if EVERY one of them took
    /// effect ([`Applied::cost_paid`], §15-7-2 / §15-7-3). A cost that comes up short ends the
    /// effect, and the engine records that the processing condition was not met — which a `Then`
    /// answering `Nothing` could not tell apart from an effect that chose to do nothing. Prefer
    /// the [`OutcomeData::paid_sequence`] constructor. The continuation never asks `Ctx::activation_gate`.
    ///
    /// The empty-batch rule is the MIRROR of `Then`'s: an empty `Then` step is an authoring error
    /// (return step 2 directly), while an EMPTY `cost` is a real answer — "the by X content could
    /// not be assembled" (no Option card to trash, no digivolution card to place) — and §15-7-2
    /// reads it as not executed: the engine records the condition unmet and nothing follows. A
    /// card with a cost whose candidates are empty answers this, not `Nothing`, so a declared
    /// activation (a `[Counter]` pick, ruling 87) is told apart from one that chose not to.
    PaidSequence(PaidContinuationData<I>),
}

/// Executor-owned result; test fixtures can construct it to exercise payment failures.
pub struct PendingReplacementData<I: crate::IdentityFamily> {
    #[cfg(not(test))]
    pub(in crate::internals) cost_sequence: Vec<OpData<I>>,
    #[cfg(test)]
    pub(crate) cost_sequence: Vec<OpData<I>>,
    #[cfg(not(test))]
    pub(in crate::internals) replace: ReplaceData<I>,
    #[cfg(test)]
    pub(crate) replace: ReplaceData<I>,
}

/// Executor-owned result; test fixtures can construct it to exercise payment failures.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::internals) enum PaymentFailure {
    Stop,
    OriginalProcessing,
}

pub struct PaidContinuationData<I: crate::IdentityFamily> {
    pub(in crate::internals) requirements: PaymentRequirements,
    pub(in crate::internals) failure: PaymentFailure,
    #[cfg(not(test))]
    pub(in crate::internals) cost: Vec<OpData<I>>,
    #[cfg(test)]
    pub(crate) cost: Vec<OpData<I>>,
    #[cfg(not(test))]
    pub(in crate::internals) then: ThenFnData<I>,
    #[cfg(test)]
    pub(crate) then: ThenFnData<I>,
}

impl<I: crate::IdentityFamily> OutcomeData<I> {
    pub fn reduce_play_cost_amount(amount: crate::CardNumber<i32>) -> Self {
        amount.raw().map_or(Self::Nothing, |amount| {
            Self::replace(ReplaceData::ReducePlayCost(amount.max(0)))
        })
    }

    pub fn modify_dp_amount(
        iid: I::Instance,
        delta: crate::CardNumber<i32>,
        duration: DurationData<I>,
    ) -> Self {
        delta.raw().map_or(Self::Nothing, |delta| {
            Self::Sequence(vec![OpData::ModifyDp {
                iid,
                delta,
                duration,
            }])
        })
    }

    pub fn trash_top_deck_amount(player: Pid, amount: crate::CardNumber<u8>) -> Self {
        match amount.raw() {
            Some(n) if n > 0 => Self::Sequence(vec![OpData::TrashTopDeck { player, n }]),
            _ => Self::Nothing,
        }
    }

    pub fn move_to_security_replacement(iid: I::Instance, top: bool, face_up: bool) -> Self {
        Self::Prevent(PendingReplacementData {
            cost_sequence: vec![OpData::FieldToSecurity { iid, top, face_up }],
            replace: ReplaceData::MoveTo(Zone::Security),
        })
    }

    /// §8-2-2-1: successful DNA digivolution consumes both field sources into a new instance.
    pub fn dna_field_replacement(hand_idx: usize, sources: [I::Instance; 2]) -> Self {
        Self::Prevent(PendingReplacementData {
            cost_sequence: vec![OpData::DnaDigivolve {
                hand_idx,
                sources: sources.clone(),
                then: None,
            }],
            replace: ReplaceData::PreventLeaves {
                targets: sources.to_vec(),
            },
        })
    }

    pub fn dna_hand_replacement(hand_index: usize, field: I::Instance, hand_source: usize) -> Self {
        Self::Prevent(PendingReplacementData {
            cost_sequence: vec![OpData::DnaDigivolveMixedZone {
                hand_index,
                sources: [
                    crate::DnaSourceData::Field(field.clone()),
                    crate::DnaSourceData::Hand(hand_source),
                ],
            }],
            replace: ReplaceData::PreventLeaves {
                targets: vec![field],
            },
        })
    }

    pub fn replace(replace: ReplaceData<I>) -> Self {
        Self::Prevent(PendingReplacementData {
            cost_sequence: vec![],
            replace,
        })
    }

    /// Reveal before asking; the continuation receives only the held public batch.
    pub fn reveal(
        player: Pid,
        n: u8,
        rest: RevealRemainder,
        then: impl FnOnce(&Ctx, RevealBatchData<I>) -> RunResultData<I> + 'static,
    ) -> OutcomeData<I> {
        Self::then_sequence(
            vec![OpData::BeginReveal { player, n }],
            move |ctx, applied| {
                let Some(batch) = applied.reveal_batch(0) else {
                    return Ok(OutcomeData::Nothing);
                };
                match then(ctx, batch.clone()) {
                    Err(mut stop) => {
                        if !stop.0.prompt.revealed.is_empty() {
                            stop.0.prompt.reveal_rest = Some(rest);
                        }
                        Err(stop)
                    }
                    Ok(OutcomeData::Nothing) => {
                        Ok(OutcomeData::Sequence(vec![OpData::RouteRevealed {
                            batch,
                            routes: vec![],
                            rest,
                        }]))
                    }
                    result => Self::with_reveal_prompt(result, rest),
                }
            },
        )
    }

    fn with_reveal_prompt(result: RunResultData<I>, rest: RevealRemainder) -> RunResultData<I> {
        match result {
            Err(mut stop) => {
                if !stop.0.prompt.revealed.is_empty() && stop.0.prompt.reveal_rest.is_none() {
                    stop.0.prompt.reveal_rest = Some(rest);
                }
                Err(stop)
            }
            Ok(Self::ThenSequence { ops, then }) => {
                Ok(Self::then_sequence(ops, move |ctx, applied| {
                    Self::with_reveal_prompt(then(ctx, applied), rest)
                }))
            }
            Ok(Self::PaidSequence(PaidContinuationData {
                cost,
                then,
                failure,
                requirements,
            })) => Ok(Self::PaidSequence(PaidContinuationData {
                cost,
                failure,
                requirements,
                then: Box::new(move |ctx, applied| {
                    Self::with_reveal_prompt(then(ctx, applied), rest)
                }),
            })),
            result => result,
        }
    }

    /// A two-step effect: apply `ops`, then run `then` on the post-op board with their report.
    /// `then` runs whether or not the ops took effect — it reads the [`Applied`] to decide
    /// ("if this effect didn't delete", "for each Digimon deleted", the played card's DP…).
    pub fn then_sequence(
        ops: Vec<OpData<I>>,
        then: impl FnOnce(&Ctx, &AppliedData<I>) -> RunResultData<I> + 'static,
    ) -> OutcomeData<I> {
        OutcomeData::ThenSequence {
            ops,
            then: Box::new(then),
        }
    }

    #[cfg(test)]
    /// §15-7 "by X, Y": apply the `cost` ops; run `then` only if EVERY one of them took effect
    /// (`Applied::cost_paid`, §15-7-2 / §15-7-3 — a cost that could not be executed in full
    /// yields no benefit). The `then` may itself return another `Then` (a paid cost followed by
    /// a "did it delete" read).
    pub(in crate::internals) fn paid_sequence(
        cost: Vec<OpData<I>>,
        then: impl FnOnce(&Ctx, &AppliedData<I>) -> RunResultData<I> + 'static,
    ) -> OutcomeData<I> {
        OutcomeData::PaidSequence(PaidContinuationData {
            cost,
            failure: PaymentFailure::Stop,
            requirements: PaymentRequirements::default(),
            then: Box::new(then),
        })
    }

    /// Whether the activation took place — the one criterion for spending the §15-14-1 use and
    /// writing the activation line. An effect that answered ops activated, even when it found
    /// nothing to do and the batch is empty (§15-14-1-4, Q6055: the use is spent once activation
    /// is chosen, whatever the processing could do); so did every `Paid`, its cost empty or not
    /// (returning `Paid` is the card declaring a "by X" effect that activated, and its cost line
    /// is written under the activation line). `Nothing` is the card not activating (a declined
    /// "you may", a condition that did not hold); a `Prevent` is logged by the poll that pays it.
    pub fn activates(&self) -> bool {
        match self {
            OutcomeData::Sequence(_)
            | OutcomeData::ThenSequence { .. }
            | OutcomeData::PaidSequence(_) => true,
            OutcomeData::Nothing | OutcomeData::Prevent(_) => false,
        }
    }

    /// The ops this outcome applies FIRST — an `Ops` batch, a `Then`'s step 1 or a `Paid`'s cost
    /// — which is what a run site inspects for its activation bookkeeping (§15-14-1 `bump_use`,
    /// the `EffectActivated` log) BEFORE anything is applied. `None` for `Nothing` / `Prevent`.
    pub fn first_sequence(&self) -> Option<&[OpData<I>]> {
        match self {
            OutcomeData::Sequence(ops)
            | OutcomeData::ThenSequence { ops, .. }
            | OutcomeData::PaidSequence(PaidContinuationData { cost: ops, .. }) => Some(ops),
            OutcomeData::Nothing | OutcomeData::Prevent(_) => None,
        }
    }
}

// Hand-written: `ThenFnData<I>` is an opaque closure, so the derive is unavailable; the continuation is
// shown as a marker so test failure output still names the shape.
impl<I: crate::IdentityFamily> std::fmt::Debug for OutcomeData<I> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OutcomeData::Nothing => f.write_str("Nothing"),
            OutcomeData::Sequence(ops) => f.debug_tuple("Ops").field(ops).finish(),
            OutcomeData::Prevent(PendingReplacementData {
                cost_sequence: cost,
                replace,
            }) => f
                .debug_struct("Prevent")
                .field("cost", cost)
                .field("replace", replace)
                .finish(),
            OutcomeData::ThenSequence { ops, .. } => f
                .debug_struct("Then")
                .field("ops", ops)
                .field("then", &"<continuation>")
                .finish(),
            OutcomeData::PaidSequence(PaidContinuationData { cost, .. }) => f
                .debug_struct("Paid")
                .field("cost", cost)
                .field("then", &"<continuation>")
                .finish(),
        }
    }
}

/// The replacement a would-leave effect applies instead of the event (§15-8-5).
#[derive(Debug)]
pub enum ReplaceData<I: crate::IdentityFamily> {
    /// Selected members of the current deck-trash batch; unselected members proceed.
    DeckTrash {
        cards: Vec<crate::DeckTrashMember<I>>,
        destination: crate::DeckTrashDestination,
    },
    /// Allow this Digisorption suspension to select an opponent's Digimon.
    PermitOpponentDigisorption,
    /// Cancel the leave entirely (`<Evade>`/`<Barrier>`-style).
    PreventLeave,
    /// Cancel the attempted departures of these members after the cost succeeds.
    PreventLeaves { targets: Vec<I::Instance> },
    /// Send it somewhere other than the trash (`<Scapegoat>` redirect etc.).
    MoveTo(Zone),
    /// Reductions stack after their processing conditions succeed (§15-7-2).
    /// A missing referenced cost grants no reduction; see docs/rulings/evolution-and-movement.md.
    ReducePlayCost(i32),
    /// A paid WouldBePlayed effect grants these limits to the listed declaration members.
    /// `usize::MAX` means unrestricted; separate paid effects add their allowances.
    PermitDigiXros {
        members: Vec<usize>,
        reduction: i32,
        under_tamer: usize,
        trash: usize,
    },
    /// G6 (BT12-102 Great Maelstrom): reduce the in-flight OPTION-USE cost by N — the §9-1
    /// mirror of [`ReplaceData::ReducePlayCost`]. Same contract: the `OutcomeData::Prevent::cost` is the
    /// optional "by [paying X]" processing condition; once paid the reduction is mandatory, multiple
    /// responders SUM (`Sim::poll_would_be_used` keeps polling), §1-3-9 floors the final use cost at
    /// 0. Meaningful only inside the `When::WouldBeUsed` window; every other poll skips a mis-scoped
    /// one without paying its cost. (Flows only through an effect's run-return — never serialized.)
    ReduceUseCost(i32),
    /// A3 (ST23-03/11): reduce the in-flight standard DIGIVOLUTION's cost by N — the §16-10
    /// ＜Digisorption＞ shape applied to a digivolve. Same contract as
    /// [`ReplaceData::ReducePlayCost`]: the `OutcomeData::Prevent::cost` is the optional processing
    /// condition; once paid the reduction is mandatory, multiple responders SUM
    /// (`Sim::poll_would_digivolve` keeps polling), §1-3-9 floors the final cost at 0.
    /// Meaningful only inside the `When::WouldDigivolve` window; every other poll skips a
    /// mis-scoped one without paying its cost or burning its OPT. (Like the whole `Replace`
    /// enum, this flows only through an effect's run-return — never serialized.)
    ReduceDigivolveCost(i32),
    /// B1 (BT25-004/045): reduce the in-flight LINK's cost by N — the §10-1-2-3
    /// "when linking would occur" window (§16-10 ＜Digisorption＞ shape applied to a link).
    /// Same contract as [`ReplaceData::ReducePlayCost`]: the `OutcomeData::Prevent::cost` is the
    /// optional processing condition; once paid the reduction is mandatory, multiple
    /// responders SUM (`Sim::poll_would_link` keeps polling), §1-3-9 floors the final link
    /// cost at 0. Meaningful only inside the `When::WouldLink` window; every other poll
    /// skips a mis-scoped one without paying its cost or burning its OPT.
    ReduceLinkCost(i32),
}

impl ReplaceData<crate::RuntimeIdentities> {
    pub(in crate::internals) fn loop_value(
        &self,
        mapper: &mut impl crate::internals::loop_references::LoopMapper,
    ) -> Result<serde_json::Value, crate::internals::loop_references::Uncertified> {
        use serde_json::json;
        Ok(match self {
            Self::DeckTrash { cards, destination } => {
                let cards = cards
                    .iter()
                    .cloned()
                    .map(|card| card.map_references(mapper))
                    .collect::<Result<Vec<_>, _>>()?;
                let destination = match destination {
                    crate::DeckTrashDestination::Keep => "Keep",
                    crate::DeckTrashDestination::Hand => "Hand",
                };
                json!(["DeckTrash", cards, destination])
            }
            Self::PermitOpponentDigisorption => json!(["PermitOpponentDigisorption"]),
            Self::PreventLeave => json!(["PreventLeave"]),
            Self::PreventLeaves { targets } => json!([
                "PreventLeaves",
                targets
                    .iter()
                    .map(|id| mapper.instance(*id))
                    .collect::<Result<Vec<_>, _>>()?
            ]),
            Self::MoveTo(zone) => json!(["MoveTo", zone]),
            Self::ReducePlayCost(amount) => json!(["ReducePlayCost", amount]),
            Self::PermitDigiXros {
                members,
                reduction,
                under_tamer,
                trash,
            } => json!(["PermitDigiXros", members, reduction, under_tamer, trash]),
            Self::ReduceUseCost(amount) => json!(["ReduceUseCost", amount]),
            Self::ReduceDigivolveCost(amount) => json!(["ReduceDigivolveCost", amount]),
            Self::ReduceLinkCost(amount) => json!(["ReduceLinkCost", amount]),
        })
    }
}

impl<I: crate::IdentityFamily> ReplaceData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<ReplaceData<J>, M::Error> {
        Ok(match self {
            Self::DeckTrash { cards, destination } => ReplaceData::DeckTrash {
                cards: cards
                    .into_iter()
                    .map(|card| card.map_references(mapper))
                    .collect::<Result<_, _>>()?,
                destination,
            },
            Self::PermitOpponentDigisorption => ReplaceData::PermitOpponentDigisorption,
            Self::PreventLeave => ReplaceData::PreventLeave,
            Self::PreventLeaves { targets } => ReplaceData::PreventLeaves {
                targets: targets
                    .into_iter()
                    .map(|target| mapper.instance(target))
                    .collect::<Result<_, _>>()?,
            },
            Self::MoveTo(zone) => ReplaceData::MoveTo(zone),
            Self::ReducePlayCost(amount) => ReplaceData::ReducePlayCost(amount),
            Self::PermitDigiXros {
                members,
                reduction,
                under_tamer,
                trash,
            } => ReplaceData::PermitDigiXros {
                members,
                reduction,
                under_tamer,
                trash,
            },
            Self::ReduceUseCost(amount) => ReplaceData::ReduceUseCost(amount),
            Self::ReduceDigivolveCost(amount) => ReplaceData::ReduceDigivolveCost(amount),
            Self::ReduceLinkCost(amount) => ReplaceData::ReduceLinkCost(amount),
        })
    }
}

impl<I: crate::IdentityFamily> OutcomeData<I> {
    fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
        continuation: impl FnOnce(ThenFnData<I>) -> ThenFnData<J>,
    ) -> Result<OutcomeData<J>, M::Error> {
        Ok(match self {
            Self::Nothing => OutcomeData::Nothing,
            Self::Sequence(ops) => OutcomeData::Sequence(
                ops.into_iter()
                    .map(|op| op.map_references(mapper))
                    .collect::<Result<_, _>>()?,
            ),
            Self::Prevent(PendingReplacementData {
                cost_sequence,
                replace,
            }) => OutcomeData::Prevent(PendingReplacementData {
                cost_sequence: cost_sequence
                    .into_iter()
                    .map(|op| op.map_references(mapper))
                    .collect::<Result<_, _>>()?,
                replace: replace.map_references(mapper)?,
            }),
            Self::ThenSequence { ops, then } => OutcomeData::ThenSequence {
                ops: ops
                    .into_iter()
                    .map(|op| op.map_references(mapper))
                    .collect::<Result<_, _>>()?,
                then: continuation(then),
            },
            Self::PaidSequence(PaidContinuationData {
                requirements,
                failure,
                cost,
                then,
            }) => OutcomeData::PaidSequence(PaidContinuationData {
                requirements,
                failure,
                cost: cost
                    .into_iter()
                    .map(|op| op.map_references(mapper))
                    .collect::<Result<_, _>>()?,
                then: continuation(then),
            }),
        })
    }
}

impl OutcomeData<crate::RuntimeIdentities> {
    pub(in crate::internals) fn expose(self, game: &Game) -> CardOutcome {
        use crate::internals::reference::{ExposeReferences, LowerReferences, exposed};
        exposed(
            self.map_references(&mut ExposeReferences::new(game), |then| {
                Box::new(move |ctx, applied| {
                    let applied = match applied
                        .clone()
                        .map_references(&mut LowerReferences::new(ctx.reference_game()))
                    {
                        Ok(applied) => applied,
                        Err(_) => {
                            ctx.reject_foreign_reference();
                            return Ok(CardOutcome::Nothing);
                        }
                    };
                    then(ctx, &applied).map(|outcome| outcome.expose(ctx.reference_game()))
                })
            }),
        )
    }
}

impl OutcomeData<crate::CardIdentities> {
    pub(in crate::internals) fn lower(
        self,
        game: &Game,
    ) -> Result<Outcome, crate::internals::reference::ForeignReference> {
        use crate::internals::reference::{ExposeReferences, LowerReferences, exposed};
        self.map_references(&mut LowerReferences::new(game), |then| {
            Box::new(move |ctx, applied| {
                let applied = exposed(
                    applied
                        .clone()
                        .map_references(&mut ExposeReferences::new(ctx.reference_game())),
                );
                then(ctx, &applied).map(|outcome| match outcome.lower(ctx.reference_game()) {
                    Ok(outcome) => outcome,
                    Err(_) => {
                        ctx.reject_foreign_reference();
                        Outcome::Nothing
                    }
                })
            })
        })
    }
}

#[cfg(test)]
mod outcome_reference_tests {
    use super::*;
    use crate::internals::reference::{ExposeReferences, ReferenceMapper};
    use std::cell::Cell;

    fn context<'a>(game: &'a Game, registry: &'a Registry, answers: &'a [Answer]) -> Ctx<'a> {
        Ctx::new(
            game,
            registry,
            Some(50),
            None,
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            answers,
            0,
        )
    }

    #[test]
    fn lowered_continuation_keeps_reports_references_and_answer_cursor() {
        let game = Game::new();
        let registry = Registry::new(vec![]);
        let reference = ExposeReferences::new(&game).instance(50).unwrap();
        let expected = reference.clone();
        let outcome = CardOutcome::then_sequence(
            vec![OpData::Delete {
                iid: reference.clone(),
            }],
            move |ctx, applied| {
                assert!(applied.deleted(reference.clone()));
                assert!(ctx.pick_yesno_prompt(&PromptRef::position(0))?);
                Ok(CardOutcome::Sequence(vec![OpData::Suspend {
                    iid: reference,
                }]))
            },
        );
        let crate::OutcomeData::ThenSequence { ops, then } = outcome.lower(&game).unwrap() else {
            panic!("expected a continuation");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Delete { iid: 50 }]
        ));
        let ctx = context(&game, &registry, &[Answer::Bool(true)]);
        let applied =
            crate::AppliedData::from_reports(vec![crate::OpReportData::deletion(50, true)]);
        let result = then(&ctx, &applied).unwrap();
        assert_eq!(ctx.cursor(), 1);
        assert!(
            matches!(result, crate::OutcomeData::Sequence(ref ops) if matches!(ops.as_slice(), [crate::OpData::Suspend { iid: 50 }]))
        );
        let projected = result.expose(&game);
        assert!(
            matches!(projected, CardOutcome::Sequence(ref ops) if matches!(ops.as_slice(), [OpData::Suspend { iid }] if *iid == expected))
        );
    }

    #[test]
    fn a_foreign_reference_faults_when_a_continuation_returns_it() {
        let game = Game::new();
        let foreign = Game::new();
        let registry = Registry::new(vec![]);
        let reference = ExposeReferences::new(&foreign).instance(50).unwrap();
        assert!(
            CardOutcome::Sequence(vec![OpData::Delete {
                iid: reference.clone()
            }])
            .lower(&game)
            .is_err()
        );
        let outcome = CardOutcome::then_sequence(
            vec![OpData::GainMemory {
                player: 0,
                delta: 1,
            }],
            move |_, _| {
                Ok(CardOutcome::Sequence(vec![OpData::Delete {
                    iid: reference,
                }]))
            },
        );
        let crate::OutcomeData::ThenSequence { then, .. } = outcome.lower(&game).unwrap() else {
            panic!("expected a continuation");
        };
        let fault = Cell::new(None);
        let ctx = context(&game, &registry, &[]).with_read_fault(Some(&fault));
        let result = then(&ctx, &crate::AppliedData::from_reports(vec![])).unwrap();
        assert!(matches!(result, crate::OutcomeData::Nothing));
        assert_eq!(fault.get(), Some(EngineFault::InvalidCardIdentity));
    }

    #[test]
    fn paid_and_replacement_metadata_survive_projection() {
        let game = Game::new();
        let reference = ExposeReferences::new(&game).instance(50).unwrap();
        let replacement = CardOutcome::dna_hand_replacement(2, reference.clone(), 3);
        let crate::OutcomeData::Prevent(crate::PendingReplacementData {
            cost_sequence,
            replace,
        }) = replacement.lower(&game).unwrap()
        else {
            panic!("expected a replacement");
        };
        assert!(matches!(
            cost_sequence.as_slice(),
            [crate::OpData::DnaDigivolveMixedZone {
                hand_index: 2,
                sources: [
                    crate::DnaSourceData::Field(50),
                    crate::DnaSourceData::Hand(3)
                ]
            }]
        ));
        assert!(
            matches!(replace, crate::ReplaceData::PreventLeaves { targets } if targets == vec![50])
        );
        let paid = CardOutcome::PaidSequence(PaidContinuationData {
            requirements: PaymentRequirements::at_least(2),
            failure: PaymentFailure::OriginalProcessing,
            cost: vec![OpData::Suspend { iid: reference }],
            then: Box::new(|_, _| Ok(CardOutcome::Nothing)),
        });
        let crate::OutcomeData::PaidSequence(paid) = paid.lower(&game).unwrap() else {
            panic!("expected a payment");
        };
        assert!(paid.failure == PaymentFailure::OriginalProcessing);
        assert!(matches!(
            paid.cost.as_slice(),
            [crate::OpData::Suspend { iid: 50 }]
        ));
        assert!(
            !paid
                .requirements
                .met(&crate::AppliedData::from_reports(vec![
                    crate::OpReportData::counted(CountSubject::Cards, 1, true,)
                ]))
        );
        assert!(
            paid.requirements
                .met(&crate::AppliedData::from_reports(vec![
                    crate::OpReportData::counted(CountSubject::Cards, 2, true,)
                ]))
        );
    }
}
