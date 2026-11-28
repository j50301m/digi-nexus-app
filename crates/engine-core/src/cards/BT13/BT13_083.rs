//! BT13-083 Gizmon: AT（ギズモン：AT） — Digimon / Purple / Lv.4 / DP 6000 / play 6 / Champion / Unknown
//! Traits: (none)
//! [Effect]
//!   When you would play this card, by deleting 1 of your level 3 Digimon, reduce the play cost by 4.
//!   [On Play] ＜Draw 2＞. Then, trash 2 cards in your hand.
//!   [All Turns] This Digimon can't digivolve.
//!   [On Deletion] By returning 2 cards with [Gizmon] in their names from your trash to the bottom of
//!     the deck in any order, you may play 1 [Gizmon: XT] from your trash without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2328 "can't digivolve" doesn't stop it being placed as a digivolution card by an effect
//!   (placement isn't digivolution). Q2329 the [On Deletion] return-cost MAY return
//!   THIS card itself from trash. Q2330 you may pay the 2-card return cost but DECLINE the play

use crate::card_query::catalog::bt13_083 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_083::PLAY_COST_GATE;
use crate::decision::prompt::catalog::bt13_083::PLAY_COST_PICK;
use crate::decision::prompt::catalog::bt13_083::RECUR_GATE;
use crate::decision::prompt::catalog::bt13_083::RECUR_PLAY_PICK;
use crate::decision::prompt::catalog::bt13_083::RECUR_RETURN_PICK;
use crate::decision::prompt::catalog::bt13_083::TRASH_TWO_PICK;

// When you would play this card from hand: optionally delete 1 of your Lv.3 Digimon → −4 cost.
static WOULD_BE_PLAYED_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLAY_COST_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon().min_level(3).max_level(3)),
        read: None,
        prompt: &PLAY_COST_PICK,
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(4)),
});

// [On Play] ＜Draw 2＞, then trash 2 cards in your hand.
fn on_play_draw_trash(ctx: &Ctx) -> RunResult {
    // ＜Draw 2＞ is step 1; the trash picks from the hand it produced.
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            if hand.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // "trash 2" — forced when fewer than 2 (auto-resolves), else the player picks exactly 2.
            let picks = ctx.pick_from_cards_prompt(hand, 2, 2, &TRASH_TWO_PICK)?;
            if picks.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                player: p,
                indices: picks,
            }]))
        },
    ))
}

// [On Deletion]: by returning 2 [Gizmon]-name cards from trash to the deck bottom, play 1
// [Gizmon: XT] from trash for free (you may — both the cost and the play ride one "you may").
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
            // Q2330: the play is optional even after paying. The trash is the one the return left,
            // so the returned cards are simply gone from it and every index is the live one.
            let play_filter = CardFilter::any()
                .card_type(CardType::Digimon)
                .matches_name(&query::PRINTED_1);
            let xt_cands: Vec<usize> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| play_filter.matches(ctx.registry.get(c)))
                .map(|(i, _)| i)
                .collect();
            if xt_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = xt_cands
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
                .and_then(|&pos| xt_cands.get(pos))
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
    number: "BT13-083",
    name: "ギズモン：AT",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    colors: &[Color::Purple],
    attribute: Attribute::Unknown,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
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
                "[On Play] ＜Draw 2＞. Then, trash 2 cards in your hand.",
                "【登場時】≪2ドロー≫。その後、自分の手札を2枚破棄する。",
                "【登場時】《2抽》。之後，廢除我方手牌2張。",
                "【登场时】《抽2张卡》。此后，丢弃我方的2张手牌。",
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
                "[On Deletion] By returning 2 cards with [Gizmon] in their names from your trash to the bottom of the deck in any order, you may play 1 [Gizmon: XT] from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、名称に「ギズモン」を含むカード2枚を好きな順番でデッキの下に戻すことで、自分のトラッシュの「ギズモン:XT」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，將2張名稱包含「基茲獸」的卡片依任意順序放回卡組下面，我方廢卡區中1張「基茲獸XT」不需耗費消耗值即可登場。",
                "【消灭时】可从我方的废弃区中，将2张名称中包含“基兹兽”的卡牌自选顺序放回到卡组最下方，并可以从我方的废弃区中，不支付费用登场1张“基兹兽XT”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you would play this card, by deleting 1 of your level 3 Digimon, reduce the play cost by 4.",
                "このカードが登場するとき、Lv.3の自分のデジモン1体を消滅させることで、支払う登場コスト-4。",
                "這張卡片登場時，消滅我方1隻Lv.3的數碼寶貝，耗費登場消耗值-4。",
                "当此卡牌将要登场时，可消灭我方1只Lv.3的数码宝贝，并使需支付的登场费用-4。",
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
                stages: &WOULD_BE_PLAYED_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_draw_trash(ctx),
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
    // [All Turns] This Digimon can't digivolve — a self `Restriction::Digivolve` (Q2328: placement
    // as a digivolution card by an effect is NOT digivolution, so it stays allowed).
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

    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lvthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static XT: CardDef = CardDef {
        number: "T-XT",
        name: "ギズモン：XT",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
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

    // WouldBePlayed: delete a Lv.3 → play cost 6 − 4 = 2. [On Play] draws 2 then trashes 2.
    #[test]
    fn play_deletes_lv3_for_discount_then_draw2_trash2() {
        let reg = Registry::new(vec![&CARD, &LV3, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-LV3"]));
        g.players[0].hand = vec!["BT13-083".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Lv.3 was deleted (cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-083"))
        );
        assert_eq!(crate::memory_from(c, 0), 8, "10 − (6 − 4) = 8");
        // Trash = the deleted Lv.3 cost (T-LV3) + the 2 cards trashed from hand (the 2 drawn T-FILL).
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count(),
            2,
            "trashed 2 from hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-LV3"),
            "the deleted Lv.3 cost is in the trash"
        );
        assert_eq!(c.players[0].trash.len(), 3, "deleted Lv.3 + 2 hand-trashed");
    }

    // can't digivolve: a Lv.4 Gizmon: AT carries Restriction::Digivolve.
    #[test]
    fn cant_digivolve() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-083"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(mods.contains(&Modifier::Restrict(Restriction::Digivolve)));
    }

    // [On Deletion]: return 2 [Gizmon] from trash to deck bottom → play [Gizmon: XT] for free.
    #[test]
    fn on_deletion_returns_two_gizmon_and_plays_xt() {
        let mut g = base();
        // a deleter helper deletes Gizmon: AT (iid 1).
        g.players[0].battle.push(inst(1, &["BT13-083"]));
        // trash: this card + an XT (returnable) + an XT to play.
        g.players[0].trash = vec!["BT13-083".into(), "T-XT".into(), "T-XT".into()];
        // Drive [On Deletion] directly by deleting via an op-issuing helper.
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
        let reg = Registry::new(vec![&CARD, &XT, &FILLER, &DEL]);
        g.players[0].battle.push(inst(2, &["T-DEL"]));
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
                // return 2 [Gizmon] (indices into the matching list: all 3 match, return the 2 XT).
                DecisionKind::ChooseCards {
                    options, min: 2, ..
                } => {
                    let n = options.len();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![n - 2, n - 1]),
                    )
                }
                // play pick (0..=1): play the remaining XT.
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-XT")),
            "a Gizmon: XT was played from the trash for free"
        );
        // 2 cards returned to deck bottom.
        assert!(c.players[0].deck.iter().filter(|x| *x == "T-XT").count() >= 1);
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the trash pick reads the hand the draw produced, never the deck.
    #[test]
    fn the_trash_pick_never_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let answers = [Answer::Indices(vec![0, 1])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT13-083".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_play_draw_trash(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 2 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an empty hand has nothing to trash; the deck top is not a candidate"
        );
    }
}
