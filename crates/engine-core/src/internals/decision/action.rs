use super::*;

/// A player action that advances the game to its next **stable** state — the unit
/// the engine replays. (Phase advance is also an action.) Serialized as part of the
/// pause continuation: `(committed Game, in_flight Action, answers)`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Action {
    PlayFromHand {
        player: Pid,
        idx: usize,
    },
    ActivateMain {
        iid: Iid,
    },
    /// M7 (BT9-029/042/054): activate the `[Hand][Main]` effect of the DIGIMON card at
    /// `hand_idx` in `player`'s hand (a Main-phase action). Unlike [`Action::ActivateMain`] (a
    /// FIELD instance's `[Main]`, by iid) the source has no field instance — it is the hand card
    /// itself, whose `When::Main` + `ActiveAt::Hand` effect runs with the activating `hand_idx`
    /// threaded into [`crate::Ctx`] so it can place THE activating card (e.g. "place this card
    /// under a [Justimon] for 1 memory"). NOT a play / digivolve: it emits no `Played`.
    ActivateHandMain {
        player: Pid,
        hand_idx: usize,
    },
    /// M13 (BT24-076; retro BT20-096): activate the `{Trash}[Main]` effect of the card
    /// at `trash_idx` in `player`'s trash (§15-8-4; Q5653 — a `{Trash}` effect is activated while
    /// the card sits in the trash). The trash-zone mirror of [`Action::ActivateHandMain`]: the
    /// source has no field instance, so its `When::Main` + `ActiveAt::Trash` effect runs
    /// off-field (`self_iid == None`), retaining this copy's source through its continuations.
    /// Any card type qualifies (an Option's `{Trash}[Main]` is ACTIVATED, never "used" — §9-1
    /// use only happens from the hand).
    ActivateTrashMain {
        player: Pid,
        trash_idx: usize,
    },
    /// §8-1: digivolve the hand card at `hand_idx` onto the battle-area Digimon
    /// `target` (a main-phase action). The engine validates the requirement and
    /// applies the §8-1-3 draw-1 bonus.
    Digivolve {
        player: Pid,
        hand_idx: usize,
        target: Iid,
    },
    /// §9-1: use the hand card at `hand_idx` as an Option — runs its `[Main]` (for a
    /// plain Option card, [`CardDef::effects`]; for a DUAL card, its
    /// [`DualSide::option_effect`]), then trashes it. This is how the **Option side**
    /// of a DUAL card is chosen (vs `PlayFromHand`/`Digivolve` for the Digimon side).
    UseOption {
        player: Pid,
        hand_idx: usize,
    },
    /// §10-1: link a `[Link]` card sideways into your battle-area Digimon `target` (it
    /// becomes a link card, §10-1-2-2). §10-1-1: the source is a HAND card or one of your
    /// BATTLE-AREA cards (the whole instance leaves the field; its top becomes the link
    /// card). The engine validates the `[Link Condition]` against `target`'s top and pays
    /// the link cost (§10-1-3). `alias = "hand_idx"`: a pre-L1 serialized action
    /// (`{"player", "hand_idx": N, "target"}`) still deserializes — see [`LinkSource`].
    Link {
        player: Pid,
        #[serde(alias = "hand_idx")]
        source: LinkSource,
        target: Iid,
    },
    AdvancePhase,
    /// §6-5-1: pass — moves memory to 3 on the opponent's side, ending the turn.
    Pass,
    /// §11: the turn player's `attacker` attacks `target`.
    Attack {
        attacker: Iid,
        target: AttackTarget,
    },
    /// §7-2 DigiXros: play the hand DigiXros card at `hand_idx`, placing `materials`
    /// (hand cards by index / battle Digimon by iid) underneath; the play cost is reduced
    /// per material placed. (B3.)
    DigiXros {
        player: Pid,
        hand_idx: usize,
        materials: Vec<XrosMaterial>,
    },
    /// M1 §7-3 Assembly: play the hand Assembly card at `hand_idx`, placing the cards at
    /// `trash_indices` (from the player's trash) underneath as digivolution cards; the play cost is
    /// reduced by the requirement's flat `discount`. (B3.)
    Assembly {
        player: Pid,
        hand_idx: usize,
        trash_indices: Vec<usize>,
    },
    /// §8-2 DNA Digivolution: stack the hand card at `hand_idx` onto the combined stacks
    /// of the two battle-area `sources` (left source on top), paying the DNA cost. (B3.)
    DnaDigivolve {
        player: Pid,
        hand_idx: usize,
        sources: [Iid; 2],
    },
    /// §8-3 Burst Digivolve: digivolve the hand card at `hand_idx` onto battle-area
    /// `target`, returning battle-area Tamer `tamer` to hand as the cost. (B3.)
    BurstDigivolve {
        player: Pid,
        hand_idx: usize,
        target: Iid,
        tamer: Iid,
    },
    /// §8-4 App Fusion: digivolve the hand card at `hand_idx` onto battle-area `target`,
    /// consuming the link card on `link_from` per the requirement. (B3.)
    AppFusion {
        player: Pid,
        hand_idx: usize,
        target: Iid,
        link_from: Iid,
    },
    /// The SYSTEM step that opens the new turn — advance the freshly handed-over
    /// board (Unsuspend) through Draw/Breeding up to Main (§6-2..§6-5). Never offered in
    /// `legal_actions` and never submitted by a player: the [`crate::Engine`] chains it
    /// internally after a turn-ending action commits at the handover, so the opponent's
    /// action and the new turn's opening are SEPARATE commits (separate log entries). It
    /// exists as an `Action` variant because a mid-opening pause (the Breeding hatch choice)
    /// must serialize as the continuation's `in_flight`.
    OpenTurn,
}

/// L1-7 §10-1-1: where the card an [`Action::Link`] links from currently sits — the
/// player's hand, or one of their battle-area cards. Untagged on purpose: `Hand(usize)`
/// serializes as the bare index number — the exact value the pre-L1 `hand_idx` field
/// carried — so with the field's `alias = "hand_idx"` every old serialized `Action::Link`
/// still deserializes (number = hand, map = battle; unambiguous dispatch).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum LinkSource {
    /// A `[Link]` card in the player's hand, by index.
    Hand(usize),
    /// One of the player's battle-area cards, by iid: the whole instance leaves the field
    /// (its under-cards + link cards are trashed, §4-7-8) and its TOP card becomes the
    /// link card. A struct variant (not a newtype) so the untagged wire shape is a map,
    /// distinct from `Hand`'s bare number.
    Battle { battle: Iid },
}

/// One material chosen for a [`Action::DigiXros`] (§7-2-1: from hand or battle area) or an
/// effect-driven DigiXros ([`crate::Op::DigiXrosFromTrash`], which additionally allows
/// [`XrosMaterial::Trash`]).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>, I::Reveal: serde::Deserialize<'de>, I::Attack: serde::Deserialize<'de>"
))]
pub enum XrosMaterialData<I: crate::IdentityFamily> {
    /// A card in the player's hand, by index.
    Hand(usize),
    /// A battle-area Digimon, by iid (placed from the field §7-2-2-7).
    Battle(I::Instance),
    /// A face-up card below the top of an owned Tamer, indexed within its stack.
    /// The current play preparation must permit this zone and material count.
    UnderTamer(I::Instance, usize),
    /// A card in the player's trash, by index. Requires a printed or current-play permit.
    Trash(usize),
    /// A battle-area Digimon carrying its own one-turn replacement permission (Q2040).
    /// Each permitted copy fills one slot, subject to §15-15-6's requirement restrictions.
    /// Placed like [`XrosMaterial::Battle`] (its under-cards trashed, §7-2-2-7).
    Wildcard(I::Instance),
}

pub type XrosMaterial = XrosMaterialData<crate::RuntimeIdentities>;

/// §11-2-7: what an attack is declared against — the opponent (player) or one of
/// the opponent's suspended Digimon.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>"
))]
pub enum AttackTargetData<I: crate::IdentityFamily> {
    Player,
    Digimon(I::Instance),
}

pub type AttackTarget = AttackTargetData<crate::RuntimeIdentities>;

/// V5: the in-flight attack — the SINGLE SOURCE OF TRUTH for "who is attacking what" while a
/// `Sim::attack` call runs. `target` is mutated IN PLACE by every §11-2-7-2/3 target switch (the
/// ＜Raid＞ re-target, the §12-1-1 block switch, AND the `Op::SwitchAttackTarget` effect switch), so
/// there is no separate "switch channel" — a card effect changes the real attack target via the op,
/// the same field the engine's own switches write. Lives on [`crate::Game`] as
/// `current_attack: Option<AttackState>`, set/restored by the `attack` wrapper (a nested force-attack
/// re-enters, so the outer attack is saved and restored — `None` outside any attack).
///
/// REMOVED a fourth flag, `no_switch` ("this attack's target can't change"). It was the
/// only one that did not describe a fact about *this attack*: no printed card scopes that lock to
/// one attack, so it now lives for its printed span as `Restriction::AttackTargetChange` on the
/// attacker and is re-read at the switch choke. Nothing in the workspace sets
/// `#[serde(deny_unknown_fields)]`, so a paused save written before the removal still loads — the
/// stale `"no_switch"` key is ignored.
///
/// What that dropped key costs on resume is ONE card, not the family. Six of the seven migrated
/// boxes (the five inherited `[Your Turn]` locks and EX7-022's board scope) derive the lock from
/// `CardDef::persistent`, which is recomputed from the board on every read — an old blob resumes
/// WITH the lock, because nothing about it was ever stored. Only BT13-029's lock is a granted buff
/// (`Duration::ThisTurn`), and an old blob never recorded that buff: its lock lived in the dropped
/// flag. So the whole residual is "a game paused mid-attack under a BT13-029 lock, resumed across
/// the deployment that removed the flag, loses that turn's lock". No shim: synthesizing a buff on
/// the deserialization path would fabricate game state for a window bounded by the live store's
/// 12h TTL.
///
/// Deliberately NO `Debug`. `Debug` is an accessor: `format!("{:?}",..)` prints the
/// three sealed frozen faces, and it is reachable from the most sealed context there is
/// (`pctx.game.current_attack()` on a `Board`), which would re-open the wall the three
/// `pub(in crate::internals)` fields build. `Game` / `Player` / `Instance` omit `Debug` for the
/// same reason — a type that carries card identity does not get a derived printer. A hand-written
/// printer is rejected by the wall guard (`cards/mod.rs::guard`, clause 2b) wherever it sits; if a
/// future caller genuinely needs one, the sanctioned route is a NAMED allowlist entry in that
/// clause, with the reason written next to it — not an impl.
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(bound(
    serialize = "I::Instance: serde::Serialize, I::Card: serde::Serialize, I::Reveal: serde::Serialize, I::Attack: serde::Serialize",
    deserialize = "I::Instance: serde::Deserialize<'de>, I::Card: serde::Deserialize<'de>, I::Reveal: serde::Deserialize<'de>, I::Attack: serde::Deserialize<'de> + Default"
))]
pub struct AttackStateData<I: crate::IdentityFamily> {
    /// Identity of this in-flight attack, shared by its temporary effects and client events.
    #[serde(default)]
    pub attack_id: I::Attack,
    pub attacker: I::Instance,
    pub target: AttackTargetData<I>,
    /// The attacker's face card frozen at DECLARATION — display-only, so a pause after the
    /// attacker leaves the field mid-attack can still name it. `#[serde(default)]` keeps
    /// paused saves predating the field loadable.
    ///
    /// Sealed to the engine. A frozen face is still a field card's number, and
    /// `registry.get` turns it straight back into a printed `CardDef` — the read the wall exists
    /// to stop. It travels to the client as [`AttackContext`], which the engine fills; a card
    /// file asks about an attack through [`Self::attacker`] / [`Self::target`] (ids), never a face.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(in crate::internals) attacker_card: Option<CardId>,
    /// The CURRENT Digimon target's face card — frozen at declaration and refreshed at every
    /// §11-2-7-2/3 switch (`Sim::set_current_target`), so a pause after the target died
    /// (＜Piercing＞'s post-battle security check) can still name it. Display-only.
    /// Sealed for the same reason as [`Self::attacker_card`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(in crate::internals) target_card: Option<CardId>,
    /// The target as DECLARED, never touched by switches — so a mid-attack decision
    /// after one or more redirects can still say what the attack was ORIGINALLY aimed at (two
    /// chained redirect-to-self windows otherwise present "attacking Y" to a defender who saw
    /// the attack declared on themselves). `Option` purely for serde compat with older paused
    /// saves; the declaration always sets it. Display-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_target: Option<AttackTargetData<I>>,
    /// The DECLARED Digimon target's face card frozen at declaration (`None` for a
    /// player-target declaration). Display-only.
    /// Sealed for the same reason as [`Self::attacker_card`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(in crate::internals) declared_target_card: Option<CardId>,
    /// M5 (BT5-111 Omnimon X Antibody box3): "end the attack" (§11-2-7 / §11-6,
    /// Q1388/1389/1390). Set by [`crate::Op::EndTheAttack`] from a `When::WhenOpponentAttacks`
    /// reactor; `Sim::run_attack` checks it AFTER the `[When Attacking]`/counter collection point and
    /// BEFORE block/battle, short-circuiting straight to §11-6 end (still emits `Event::AttackEnded` +
    /// runs `[End of Attack]`, but SKIPS block/battle/security — the attack does not succeed). It is a
    /// TIMING change, not a target (Q1389: works vs an effect-immune attacker). `#[serde(default)]`
    /// keeps a paused save predating the field loadable (resume `false`; the window is one in-flight
    /// attack, accepted).
    #[serde(default)]
    pub ended: bool,
    /// A resolved Piercing trigger scheduled security checking before this attack ends.
    /// Losing the keyword afterwards does not cancel that processing (Q3931).
    #[serde(default)]
    pub piercing_pending: bool,
    /// NEW-8 (EX11-068 Violet Inboots): this attack was declared through the §16-38
    /// ＜Execute＞ end-of-turn window (`AttackFlags::EXECUTE`). Read off `Game::current_attack` by a
    /// `When::WhenYouAttack` reactor scoping "if attacking by ＜Execute＞ …" (it stays live through the
    /// `run_attack` settle where such reactors resolve). `#[serde(default)]` keeps a paused save
    /// predating the field loadable (resume `false`; one in-flight attack, accepted).
    #[serde(default)]
    pub by_execute: bool,
}

pub type AttackState = AttackStateData<crate::RuntimeIdentities>;

impl AttackState {
    /// A declared attack carrying no frozen faces — the shape a test stages a §11 window with
    /// (`g.current_attack = Some(AttackState::declared(1, attacker, target))`). The frozen faces
    /// are display state the ENGINE fills at declaration and at every §11-2-7-2/3 switch, so
    /// there is nothing here to pass them in with. See [`Self::attacker_card`].
    ///
    /// `declared_target` IS set, matching what the real declaration does (`Sim::attack`): at
    /// declaration the declared target and the current target are the same, and
    /// pair is the copy `set_current_target` never touches. Leaving it `None` would make a
    /// constructor named `declared` the one shape with no declared target, so a redirect-window
    /// test staged through it would silently lose its "originally attacking X" line.
    pub fn declared(attack_id: u64, attacker: Iid, target: AttackTarget) -> AttackState {
        AttackState {
            attack_id,
            attacker,
            target,
            attacker_card: None,
            target_card: None,
            declared_target: Some(target),
            declared_target_card: None,
            ended: false,
            piercing_pending: false,
            by_execute: false,
        }
    }

    /// §16-38: this attack came through the ＜Execute＞ end-of-turn window.
    pub fn with_by_execute(mut self, v: bool) -> AttackState {
        self.by_execute = v;
        self
    }
}

/// Display-only context for a decision raised during an attack: who is attacking and the
/// current target, so the UI can draw the attacker → target indicator line. Set explicitly
/// for block decisions and post-filled by `Engine::pause` for every other mid-attack pause.
/// Like the rest of [`DecisionPrompt`], the engine NEVER reads this back.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AttackContext {
    pub attacker: Iid,
    pub target: AttackTarget,
    /// The attacker's face CARD at pause time (falling back to its face at declaration when
    /// it already left the field mid-attack) — without it the UI can only render `#iid`
    /// once the attacker is gone (a battle loss before an [End of Attack] pause).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attacker_card: Option<CardId>,
    /// The target Digimon's face card at pause time — the live top when it is still on the
    /// field, else its face frozen at declaration/switch (a battle loss before the pause).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_card: Option<CardId>,
    /// The revealed Security Digimon the attacker is battling at pause time (§13-1-8-3) —
    /// the UI then says "battling the revealed X" instead of the stale attack declaration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security_battle: Option<CardId>,
    /// Both sides' DP in the §13-1-8-3 Security-Digimon battle, so a prevent gate
    /// raised by that battle shows the comparison the player is actually deciding about.
    /// The engine must supply BOTH: the Security Digimon's DP includes the defender's
    /// `security_buffs` (§A5), which live only in the engine — a frontend rendering the
    /// printed DP would show a confidently wrong number whenever a buff applies. `None`
    /// outside a Security-Digimon battle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security_battle_dp: Option<SecurityBattleDp>,
    /// The DECLARED target when it differs from the current one (a §11-2-7-2/3
    /// switch happened) — the UI appends "originally attacking X" so a chain of redirect
    /// windows stays readable. `None` when the target never moved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_target: Option<AttackTarget>,
    /// The declared Digimon target's frozen face card (see `original_target`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_target_card: Option<CardId>,
}

/// The two DP values a §13-1-8-3 Security-Digimon battle compares. Named rather
/// than a bare pair — two same-typed DP numbers passed positionally are the classic silent
/// swap, and here a swap would tell the player they are winning a battle they are losing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecurityBattleDp {
    /// The attacking Digimon's §14 battle DP (includes battle-only modifiers).
    pub attacker: i32,
    /// The revealed Security Digimon's DP, including the defender's `security_buffs` (§A5).
    pub security: i32,
}

impl<I: crate::IdentityFamily + Copy> Copy for AttackTargetData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
{
}

impl<I: crate::IdentityFamily> AttackTargetData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<AttackTargetData<J>, M::Error> {
        Ok(match self {
            Self::Player => AttackTargetData::Player,
            Self::Digimon(field0) => AttackTargetData::Digimon(mapper.instance(field0)?),
        })
    }
}

impl<I: crate::IdentityFamily> AttackStateData<I> {
    pub(in crate::internals) fn map_references<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
    ) -> Result<AttackStateData<J>, M::Error> {
        let Self {
            attack_id,
            attacker,
            target,
            attacker_card,
            target_card,
            declared_target,
            declared_target_card,
            ended,
            piercing_pending,
            by_execute,
        } = self;
        Ok(AttackStateData::<J> {
            attack_id: mapper.attack(attack_id)?,
            attacker: mapper.instance(attacker)?,
            target: (target).map_references(mapper)?,
            attacker_card,
            target_card,
            declared_target: (declared_target)
                .map(|value| value.map_references(mapper))
                .transpose()?,
            declared_target_card,
            ended,
            piercing_pending,
            by_execute,
        })
    }
}

impl<I: crate::IdentityFamily + Copy> Copy for XrosMaterialData<I>
where
    I::Instance: Copy,
    I::Card: Copy,
    I::Reveal: Copy,
    I::Attack: Copy,
{
}

impl<I: crate::IdentityFamily> XrosMaterialData<I> {
    pub(in crate::internals) fn map_positions<
        J: crate::IdentityFamily,
        M: crate::internals::reference::ReferenceMapper<I, J>,
    >(
        self,
        mapper: &mut M,
        player: Option<crate::Pid>,
    ) -> Result<XrosMaterialData<J>, M::Error> {
        Ok(match self {
            Self::Hand(field0) => {
                XrosMaterialData::Hand(mapper.zone_position(player, crate::Zone::Hand, field0)?)
            }
            Self::Battle(field0) => XrosMaterialData::Battle(mapper.instance(field0)?),
            Self::UnderTamer(field0, field1) => {
                let position =
                    mapper.under_position(&field0, crate::state::UnderPile::Stack, field1)?;
                XrosMaterialData::UnderTamer(mapper.instance(field0)?, position)
            }
            Self::Trash(field0) => {
                XrosMaterialData::Trash(mapper.zone_position(player, crate::Zone::Trash, field0)?)
            }
            Self::Wildcard(field0) => XrosMaterialData::Wildcard(mapper.instance(field0)?),
        })
    }
}
