//! BT13-080 ProtoGizmon（プロトギズモン） — Digimon / Purple / Lv.3 / DP 3000 / play 3 / Rookie / Unknown
//! Traits: (none)
//! [Effect]
//!   When you would play this card, by deleting 1 of your level 2 Digimon in the breeding area, reduce
//!     the play cost by 2.
//!   [On Play] ＜Draw 1＞. Then, trash 1 card in your hand.
//!   [All Turns] This Digimon can't digivolve.
//!   [On Deletion] By returning 2 cards with [Gizmon] in their names from your trash to the bottom of
//!     the deck in any order, you may play 1 [Gizmon: AT] from your trash without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2323 "can't digivolve" doesn't stop it being PLACED as a digivolution card by an effect
//!   (placement isn't digivolution). Q2324 the
//!   [On Deletion] return-cost MAY return THIS card itself from trash. Q2325 you may pay the 2-card
//!   return cost but DECLINE the play.

use crate::card_query::catalog::bt13_080 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_080::PLAY_COST_GATE;
use crate::decision::prompt::catalog::bt13_080::PLAY_COST_PICK;
use crate::decision::prompt::catalog::bt13_080::RECUR_GATE;
use crate::decision::prompt::catalog::bt13_080::RECUR_PLAY_PICK;
use crate::decision::prompt::catalog::bt13_080::RECUR_RETURN_PICK;

/// When you would play this card from hand: optionally delete 1 of your BREEDING-area Lv.2 Digimon
/// → −2 cost. GG5: `Op::DeleteBreedingDigimon` removes the breeding host (battle-only `Op::Delete`
/// can't reach a breeding iid).
static WOULD_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLAY_COST_GATE),
    payment: CostPlan::One(CostPart::DeleteBreeding {
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.game
                    .breeding(ctx.controller)
                    .filter(|inst| {
                        field_top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                            (d.is_digimon() || d.is_digi_egg_card()) && d.is_level(2)
                        })
                    })
                    .map(|inst| inst.iid())
                    .collect()
            },
            prompt: &PLAY_COST_PICK,
            auto_single: false,
        },
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(2)),
});

/// [On Deletion]: by returning 2 [Gizmon]-name cards from trash to the deck bottom, play 1
/// [Gizmon: AT] from trash for free (you may — Q2324 this card itself is a valid return target,
/// Q2325 the play is optional even after paying). The BT13-083 idiom.
static ON_DELETION_RECUR_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RECUR_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: false,
        accept: |d| query::NAME_CONTAINS_1.matches(&d),
        count: CostCardCount::Exact(2),
        prompt: &RECUR_RETURN_PICK,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        {
            // Q2325: the play is optional even after paying. The trash is the one the return left,
            // so the returned cards are simply gone from it and every index is the live one.
            let play_filter = CardFilter::any()
                .card_type(CardType::Digimon)
                .matches_name(&query::PRINTED_1);
            let at_cands: Vec<usize> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| play_filter.matches(ctx.registry.get(c)))
                .map(|(i, _)| i)
                .collect();
            if at_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = at_cands
                .iter()
                .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                .collect();
            let Some(index) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Trash,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &RECUR_PLAY_PICK),
                )?
                .first()
                .and_then(|&pos| at_cands.get(pos))
                .copied()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Trash,
                index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT13-080",
    name: "プロトギズモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    colors: &[Color::Purple],
    attribute: Attribute::Unknown,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] ＜Draw 1＞. Then, trash 1 card in your hand.",
                "【登場時】≪1ドロー≫。その後、自分の手札を1枚破棄する。",
                "【登場時】《1抽》。之後，廢除我方手牌1張。",
                "【登场时】《抽1张卡》。此后，丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] By returning 2 cards with [Gizmon] in their names from your trash to the bottom of the deck in any order, you may play 1 [Gizmon: AT] from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、名称に「ギズモン」を含むカード2枚を好きな順番でデッキの下に戻すことで、自分のトラッシュの「ギズモン:AT」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，將2張名稱包含「基茲獸」的卡片依任意順序放回卡組下面，我方廢卡區中1張「基茲獸AT」不需耗費消耗值即可登場。",
                "【消灭时】可从我方的废弃区中，将2张名称中包含“基兹兽”的卡牌自选顺序放回到卡组最下方，并可以从我方的废弃区中，不支付费用登场1张“基兹兽AT”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you would play this card, by deleting 1 of your level 2 Digimon in the breeding area, reduce the play cost by 2.",
                "このカードが登場するとき、育成エリアのLv.2の自分のデジモン1体を消滅させることで、支払う登場コスト-2。",
                "這張卡片登場時，消滅我方1隻育成區Lv.2的數碼寶貝，耗費登場消耗值-2。",
                "当此卡牌将要登场时，可消灭我方养成区中1只Lv.2的数码宝贝，并使需支付的登场费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_DELETION_RECUR_STAGES,
            },
        ),
    ],
    // [All Turns] This Digimon can't digivolve (Q2323: placement as a digivolution card is allowed).
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::RecipientConditional {
            condition: |_| true,
            grants: &[NonKeywordModifier::Restrict(Restriction::Digivolve)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EGG2: CardDef = CardDef {
        number: "T-EGG2",
        name: "Egmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static AT: CardDef = CardDef {
        number: "T-AT",
        name: "ギズモン：AT",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // can't digivolve: a Lv.3 ProtoGizmon carries Restriction::Digivolve.
    #[test]
    fn cant_digivolve() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-080"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(mods.contains(&Modifier::Restrict(Restriction::Digivolve)));
    }

    // [On Play] ＜Draw 1＞ then trash 1.
    #[test]
    fn on_play_draws_then_trashes() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["BT13-080".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let before_deck = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), before_deck - 1, "drew 1");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-080"))
        );
        assert_eq!(c.players[0].trash.len(), 1, "trashed 1 from hand");
    }

    // WouldBePlayed: a breeding-area Lv.2 candidate exists → the −2 gate is OFFERED, the breeding egg
    // is TRASHED (GG5 `Op::DeleteBreedingDigimon`), and the replacement reduces the cost by 2
    // (10 − (3 − 2) = 9).
    #[test]
    fn would_be_played_offers_breeding_cost_reduction() {
        let reg = Registry::new(vec![&CARD, &EGG2]);
        let mut g = base();
        g.players[0].hand = vec!["BT13-080".into()];
        g.players[0].breeding.push(inst(1, &["T-EGG2"])); // a Lv.2 in breeding
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the breeding −2 cost gate was offered");
        let c = e.committed();
        assert!(
            !c.players[0].breeding.iter().any(|i| i.iid == 1),
            "GG5: the breeding Lv.2 egg was trashed as the cost"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-EGG2"),
            "the egg reached the trash"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            9,
            "play cost reduced by 2 (3 → 1; 10 → 9)"
        );
    }

    // No breeding Lv.2 → the cost-reduction gate is never offered (full cost paid).
    #[test]
    fn no_breeding_lv2_no_gate() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["BT13-080".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_cost_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            // The only YesNo in this flow with a breeding candidate would be the cost gate; here the
            // [On Play] draw-then-trash uses a ChooseCards. So any YesNo seen = the (wrong) cost gate.
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_cost_gate = true;
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(!saw_cost_gate, "no breeding Lv.2 → no cost-reduction gate");
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            7,
            "full cost 3 paid (10 → 7)"
        );
    }

    // [On Deletion]: return 2 [Gizmon] from trash to deck bottom → play [Gizmon: AT] from trash free.
    #[test]
    fn on_deletion_returns_two_gizmon_and_plays_at() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &AT, &DEL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-080"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        // trash: this card + two [Gizmon: AT] (one returned as cost, one played).
        g.players[0].trash = vec!["BT13-080".into(), "T-AT".into(), "T-AT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                // return 2 [Gizmon]: the 2 AT copies (last two of the 3 matching).
                DecisionKind::ChooseCards {
                    options, min: 2, ..
                } => {
                    let n = options.len();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![n - 2, n - 1]),
                    )
                }
                // play pick (0..=1): the remaining AT.
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AT")),
            "a Gizmon: AT was played from the trash for free"
        );
        assert!(
            c.players[0].deck.iter().filter(|x| *x == "T-AT").count() >= 1,
            "1 returned to deck"
        );
    }
}
