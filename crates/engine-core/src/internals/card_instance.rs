//! A physical card copy and its current rules lifetime.
use crate::{CardId, Pid};
use serde::{Deserialize, Serialize};

/// Stable within a game, including across changes of area.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Cid(pub(in crate::internals) u64);

/// A reference to one rules lifetime, not merely to a physical copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub struct CardRefId {
    pub(in crate::internals) cid: Cid,
    pub(in crate::internals) generation: u64,
}

pub(in crate::internals) const CARD_REF_TAG: &str = "CardRulesLifetime";
impl Serialize for CardRefId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Reference {
            cid: Cid,
            generation: u64,
        }
        serializer.serialize_newtype_struct(
            CARD_REF_TAG,
            &Reference {
                cid: self.cid,
                generation: self.generation,
            },
        )
    }
}

/// Owned by exactly one game location. Cloning a Game clones its cards for isolated replay.
/// Printed definitions and client-facing card numbers remain `CardId`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardInstance {
    pub(in crate::internals) number: CardId,
    pub(in crate::internals) identity: CardRefId,
    pub(in crate::internals) area: Option<CardArea>,
    /// §4-28-1 / §17-1-3-2: explicit effect placement in the current field position.
    pub(in crate::internals) effect_placed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(in crate::internals) departure:
        Option<crate::internals::zone_placement::PlacementDeparture>,
}

impl CardInstance {
    /// A setup card; its game assigns the permanent ID before execution.
    pub fn new(number: impl Into<CardId>) -> Self {
        Self {
            number: number.into(),
            identity: CardRefId {
                cid: Cid(0),
                generation: 0,
            },
            area: None,
            effect_placed: false,
            departure: None,
        }
    }

    pub fn number(&self) -> &CardId {
        &self.number
    }

    pub(in crate::internals) fn renew(&mut self) {
        self.identity.generation = self.identity.generation.saturating_add(1);
    }
}

impl From<CardId> for CardInstance {
    fn from(number: CardId) -> Self {
        Self::new(number)
    }
}
impl From<&str> for CardInstance {
    fn from(number: &str) -> Self {
        Self::new(number)
    }
}
impl std::ops::Deref for CardInstance {
    type Target = CardId;
    fn deref(&self) -> &CardId {
        &self.number
    }
}
impl PartialEq<str> for CardInstance {
    fn eq(&self, other: &str) -> bool {
        self.number == other
    }
}
impl PartialEq<&str> for CardInstance {
    fn eq(&self, other: &&str) -> bool {
        self.number == *other
    }
}
impl PartialEq<CardId> for CardInstance {
    fn eq(&self, other: &CardId) -> bool {
        self.number == *other
    }
}
impl PartialEq<CardInstance> for CardId {
    fn eq(&self, other: &CardInstance) -> bool {
        *self == other.number
    }
}

/// A read-only projection of printed numbers; physical IDs never enter card programs.
#[derive(Clone, Copy)]
pub struct CardNumbers<'a>(&'a [CardInstance]);
impl std::fmt::Debug for CardNumbers<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
impl<'a> CardNumbers<'a> {
    pub(in crate::internals) fn new(cards: &'a [CardInstance]) -> Self {
        Self(cards)
    }
    pub fn len(self) -> usize {
        self.0.len()
    }
    pub fn is_empty(self) -> bool {
        self.0.is_empty()
    }
    pub fn get(self, index: usize) -> Option<&'a CardId> {
        self.0.get(index).map(CardInstance::number)
    }
    pub fn first(self) -> Option<&'a CardId> {
        self.0.first().map(CardInstance::number)
    }
    pub fn last(self) -> Option<&'a CardId> {
        self.0.last().map(CardInstance::number)
    }
    pub fn iter(self) -> impl DoubleEndedIterator<Item = &'a CardId> + ExactSizeIterator + Clone {
        self.0.iter().map(CardInstance::number)
    }
    pub fn to_vec(self) -> Vec<CardId> {
        self.iter().cloned().collect()
    }
    pub fn contains(self, card: &CardId) -> bool {
        self.iter().any(|c| c == card)
    }
}
impl std::ops::Index<usize> for CardNumbers<'_> {
    type Output = CardId;
    fn index(&self, index: usize) -> &CardId {
        self.0[index].number()
    }
}
impl<'a> IntoIterator for CardNumbers<'a> {
    type Item = &'a CardId;
    type IntoIter =
        std::iter::Map<std::slice::Iter<'a, CardInstance>, fn(&CardInstance) -> &CardId>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter().map(CardInstance::number)
    }
}

pub(crate) fn card_numbers(cards: &[CardInstance]) -> Vec<CardId> {
    cards.iter().map(|card| card.number.clone()).collect()
}

/// Breeding and battle are parts of the same field (§3-4-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::internals) enum CardArea {
    Deck(Pid),
    EggDeck(Pid),
    Hand(Pid),
    Trash(Pid),
    Security(Pid),
    Field(Pid),
    Hidden(Pid),
}

impl std::fmt::Display for CardInstance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.number.fmt(f)
    }
}

impl<T: AsRef<str>> PartialEq<Vec<T>> for CardNumbers<'_> {
    fn eq(&self, other: &Vec<T>) -> bool {
        self.len() == other.len() && self.iter().zip(other).all(|(a, b)| a == b.as_ref())
    }
}
impl<T: AsRef<str>> PartialEq<&[T]> for CardNumbers<'_> {
    fn eq(&self, other: &&[T]) -> bool {
        self.len() == other.len() && self.iter().zip(*other).all(|(a, b)| a == b.as_ref())
    }
}

impl<T: AsRef<str>, const N: usize> PartialEq<&[T; N]> for CardNumbers<'_> {
    fn eq(&self, other: &&[T; N]) -> bool {
        self == &other.as_slice()
    }
}

impl crate::internals::loop_references::LoopReferences for CardInstance {
    fn map_loop_references<M: crate::internals::loop_references::LoopMapper>(
        &mut self,
        mapper: &mut M,
    ) -> Result<(), crate::internals::loop_references::Uncertified> {
        let Self {
            number: _,
            identity,
            area: _,
            effect_placed: _,
            departure,
        } = self;
        crate::internals::loop_references::LoopReferences::map_loop_references(identity, mapper)?;
        crate::internals::loop_references::LoopReferences::map_loop_references(departure, mapper)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn trash_prevention_digivolves_into_the_selected_copy() {
        let registry = crate::card_registry();
        let mut game = Game::new();
        game.turn = 1;
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = -10;
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["BT7-062".into()]));
        game.players[0].trash = vec!["BT17-065".into(); 2];
        game.players[0].deck = vec!["ST1-12".into(); 4];
        game.players[1]
            .battle
            .push(Instance::new(2, vec!["ST1-12".into()]));
        game.players[1].hand = vec!["ST1-16".into()];
        game.ensure_card_ids();
        let untouched = game.players[0].trash[0].clone();
        let selected = game.players[0].trash[1].identity;
        let bonus_draw = game.players[0].deck.last().unwrap().identity.cid;
        let mut engine = Engine::new(game, &registry);
        let mut result = engine.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut selected_reaction = false;
        for _ in 0..12 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![1]),
                DecisionKind::ChooseReaction { options } => {
                    assert_eq!(options.len(), 2);
                    selected_reaction = true;
                    Answer::Number(1)
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                other => panic!("unexpected decision: {other:?}"),
            };
            let saved = serde_json::to_string(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
            result = engine.answer_choice(answer);
        }
        assert!(selected_reaction);
        assert_eq!(result, StepResult::Idle);
        let finished = engine.committed();
        assert_eq!(finished.players[0].trash.len(), 2);
        assert_eq!(finished.players[0].trash[0], untouched);
        // The digivolution bonus is then trashed by DexDorugamon's mandatory effect.
        assert_eq!(finished.players[0].trash[1].identity.cid, bonus_draw);
        let played = finished.players[0].battle[0]
            .stack
            .last()
            .unwrap()
            .face_up_copy()
            .unwrap();
        assert_eq!(played.identity.cid, selected.cid);
        assert_ne!(played.identity.generation, selected.generation);
    }

    #[test]
    fn chosen_trash_material_keeps_its_copy_after_a_duplicate_pick() {
        let registry = crate::card_registry();
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 5;
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["BT17-068".into(), "ST1-11".into()]));
        game.players[0].trash = vec!["BT15-077".into(); 2];
        game.ensure_card_ids();
        let untouched = game.players[0].trash[0].clone();
        let selected = game.players[0].trash[1].identity;
        let mut engine = Engine::new(game, &registry);
        let mut result = engine.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut chose_second = false;
        for _ in 0..8 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 2);
                    chose_second = true;
                    Answer::Indices(vec![1])
                }
                other => panic!("unexpected decision: {other:?}"),
            };
            let saved = serde_json::to_string(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
            result = engine.answer_choice(answer);
        }
        assert!(chose_second);
        assert_eq!(result, StepResult::Idle);
        let finished = engine.committed();
        assert_eq!(finished.players[0].trash, vec![untouched]);
        let placed = finished.players[0].battle[0].stack[0]
            .face_up_copy()
            .unwrap();
        assert_eq!(placed.identity.cid, selected.cid);
        assert_ne!(placed.identity.generation, selected.generation);
    }

    #[test]
    fn hand_main_plays_the_selected_dark_master_copy_after_restore() {
        let registry = crate::card_registry();
        for number in ["EX10-012", "EX10-020"] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.players[0].hand = vec![number.into(), number.into()];
            game.ensure_card_ids();
            let untouched = game.players[0].hand[0].clone();
            let selected = game.players[0].hand[1].identity;
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 1
                }),
                StepResult::AwaitDecision,
                "{number} must ask whether to play the selected card"
            );
            let saved = serde_json::to_string(&engine.snapshot()).unwrap();
            let mut restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
            assert_eq!(engine.decision(), restored.decision());
            for e in [&mut engine, &mut restored] {
                assert_eq!(
                    e.answer_choice(Answer::Bool(true)),
                    StepResult::Idle,
                    "{number}"
                );
                let finished = e.committed();
                assert_eq!(finished.memory, 4);
                assert_eq!(
                    finished.players[0].hand,
                    vec![untouched.clone()],
                    "{number}"
                );
                let played = finished.players[0].battle[0].stack[0]
                    .face_up_copy()
                    .unwrap();
                assert_eq!(played.identity.cid, selected.cid, "{number}");
                assert_ne!(played.identity.generation, selected.generation);
                assert_eq!(finished.pending_eot_deletes.len(), 1);
            }
            assert!(engine.committed() == restored.committed());
        }
    }

    #[test]
    fn invalid_or_exhausted_identity_cannot_publish_a_draft() {
        static BODY: CardDef = CardDef {
            number: "T-IDENTITY",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(0),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&BODY]);
        for case in 0..4 {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.players[0].hand = vec!["T-IDENTITY".into(); 2];
            game.ensure_card_ids();
            match case {
                0 => game.players[0].hand[1] = game.players[0].hand[0].clone(),
                1 => game.next_cid = u64::MAX,
                2 => game.next_grant_id = u64::MAX,
                _ => game.players[0].hand[0].identity.generation = u64::MAX - 1,
            }
            let mut engine = Engine::new(game, &reg);
            let before = serde_json::to_value(engine.committed()).unwrap();
            assert_eq!(
                engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::Failed(EngineFault::InvalidCardIdentity),
                "case {case}"
            );
            assert_eq!(serde_json::to_value(engine.committed()).unwrap(), before);
            assert!(engine.events().is_empty());
        }
    }
    #[test]
    fn pause_and_restore_preserve_the_source_when_a_lower_trash_slot_leaves() {
        static CONFIRM: PromptRef =
            PromptRef::new("Return this card?", "戻す？", "回收此卡？", "回收此卡？");
        static BODY: CardDef = CardDef {
            number: "T-SELF-TRASH",
            card_type: CardType::Option,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Trash,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::MoveToHand {
                                player: 0,
                                zone: CardZone::Trash,
                                indices: vec![0],
                            }],
                            |ctx, _| {
                                if !ctx.pick_yesno_prompt(&CONFIRM)? {
                                    return Ok(crate::OutcomeData::Nothing);
                                }
                                Ok(match ctx.source_trash_index() {
                                    Some(index) => crate::OutcomeData::Sequence(vec![
                                        crate::OpData::MoveToHand {
                                            player: 0,
                                            zone: CardZone::Trash,
                                            indices: vec![index],
                                        },
                                    ]),
                                    None => crate::OutcomeData::Nothing,
                                })
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&BODY]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.players[0].trash = vec!["OTHER".into(), "T-SELF-TRASH".into(), "T-SELF-TRASH".into()];
        game.ensure_card_ids();
        let original = game.players[0].trash[1].identity;
        let sibling = game.players[0].trash[2].identity;
        let mut relabeled = game.clone();
        for card in &mut relabeled.players[0].trash {
            card.identity.cid.0 += 100;
        }
        let action = Action::ActivateTrashMain {
            player: 0,
            trash_idx: 1,
        };
        let mut engine = Engine::new(game.clone(), &reg);
        let mut alternate = Engine::new(relabeled, &reg);
        for e in [&mut engine, &mut alternate] {
            assert_eq!(e.act(action.clone()), StepResult::AwaitDecision);
            assert_eq!(
                e.committed().players[0].trash.len(),
                3,
                "the draft is isolated"
            );
        }
        for viewer in 0..2 {
            assert_eq!(
                serde_json::to_value(
                    player_view(engine.game(), viewer, &reg).expect("board query settles")
                )
                .unwrap(),
                serde_json::to_value(
                    player_view(alternate.game(), viewer, &reg).expect("board query settles")
                )
                .unwrap()
            );
        }
        assert_eq!(
            engine.decision(),
            alternate.decision(),
            "physical IDs never reach the prompt"
        );
        assert_eq!(engine.events(), alternate.events());
        let snapshot = serde_json::to_string(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_str(&snapshot).unwrap(), &reg);
        assert_eq!(engine.decision(), restored.decision());
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(restored.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(
            serde_json::to_value(engine.committed()).unwrap(),
            serde_json::to_value(restored.committed()).unwrap()
        );
        let final_game = engine.committed();
        assert_eq!(final_game.players[0].hand[1].identity.cid, original.cid);
        assert_eq!(final_game.players[0].trash[0].identity, sibling);
        let answers = [Answer::Bool(true)];
        let mut sim = crate::sim::Sim::new(&mut game, &reg, &answers);
        sim.run_action(&action).unwrap();
        assert!(sim.take_fault().is_none());
        drop(sim);
        assert_eq!(
            serde_json::to_value(&game).unwrap(),
            serde_json::to_value(final_game).unwrap()
        );
    }
}
