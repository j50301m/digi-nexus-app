//! EX10-027 DeadlyAxemon（デッドリーアックスモン） — Digimon / Black·Purple / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Dark Animal]/[Bagra Army]/[Twilight].
//! Digivolve: Black·Purple Lv.3: Cost 3 (printed dual-colour → TWO single-colour OR lines, §4-24).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Knightmon] in text: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] By trashing 1 card in your hand, you may return 1 Digimon card with
//!     [Knightmon] in its text or the [Bagra Army] or [Twilight] trait from your trash to the hand.
//!   [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! [Inherited]
//!   ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//! [Security] (none)
//! Q&A:
//!   Q5081 — "a card with [X] in its text" = name / traits / effects / inherited / (Rule) / digivolve /
//!     DNA / DigiXros / burst / App Fusion / Link / Assembly (e.g. [DarkKnightmon] counts).
//!   Q5082 — you MAY trash 1 hand card but then choose NOT to return a card from the trash (the trash
//!     cost is paid, the "return" benefit is optional per "you may").
//!
//! Q&A references: Q5846, Q3663.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_027::RETURN_GATE;
use crate::decision::prompt::catalog::ex10_027::RETURN_PICK;
use crate::decision::prompt::catalog::ex10_027::TRASH_PICK;

/// "a Digimon card with [Knightmon] in its text OR the [Bagra Army]/[Twilight] trait" (Q5081).
fn eligible_return(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex10_027::TEXT_KNIGHTMON.matches(&d)
            || (crate::card_query::catalog::ex10_027::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::ex10_027::TRAIT_EXACT_2.matches(&d)))
}

/// Eligible trash Digimon to return (trash index + card).
fn return_candidates(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(eligible_return))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[On Play][When Digivolving]`: by trashing 1 hand card, MAY return 1 eligible Digimon from trash.
const ON_PLAY_OR_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            let mut ops: Vec<Op> = Vec::new();
            // Return the picked eligible Digimon (mandatory once opted in — the yes/no already
            // covered "may"). §15-8-3-7 / Q3663: the trash is read on the post-cost board, so a
            // qualifying card the cost just trashed is a candidate at its real index.
            let ret_cands = return_candidates(ctx);
            if ret_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = ret_cands.iter().map(|(_, c)| c.clone()).collect();
            if let Some(&pos) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
                .first()
                && let Some((trash_idx, _)) = ret_cands.get(pos)
            {
                ops.push(Op::MoveToHand {
                    player: p,
                    zone: CardZone::Trash,
                    indices: vec![*trash_idx],
                });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};
pub static CARD: CardDef = CardDef {
    number: "EX10-027",
    prints_save: true,
    name: "デッドリーアックスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Knightmon] in text: Cost 2 (`in_text`).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            in_text: Some(TextToken::Knightmon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::BAGRA_ARMY,
        crate::TypeTrait::TWILIGHT,
    ],
    effect_texts: &[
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
                "[On Deletion] ＜Save＞",
                "【消滅時】≪セーブ≫",
                "【消滅時】《儲存》",
                "【消灭时】《保存》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing 1 card in your hand, you may return 1 Digimon card with [Knightmon] in its text or the [Bagra Army] or [Twilight] trait from your trash to the hand.",
                "【登場時】【進化時】自分の手札1枚を破棄することで、自分のトラッシュから、「ナイトモン」の記述があるか特徴に「バグラ軍」/「トワイライト」を持つデジモンカード1枚を手札に戻せる。",
                "【登場時】【進化時】廢除我方手牌1張，從我方廢卡區中，可將1張有記載「騎士獸」或擁有「巴古拉軍」/「Twilight」特徵的數碼寶貝卡放回手牌。",
                "【登场时】【进化时】可丢弃我方的1张手牌，并可以从我方的废弃区中，将1张记述有“骑士兽”或拥有“巴格拉军”/“黑军”特征的数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KNIGHT3: CardDef = CardDef {
        number: "T-KN3",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HAND",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An eligible ([Bagra Army]) trash Digimon to return.
    static BAGRA: CardDef = CardDef {
        number: "T-BAGRA",
        name: "バグラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    // A non-eligible trash card (a Tamer / no eligible trait/name).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Base3",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn return_predicate_matches_knightmon_and_traits() {
        assert!(
            eligible_return(LiveCard::loose(&KNIGHT3)),
            "[Knightmon] by name"
        );
        assert!(
            eligible_return(LiveCard::loose(&BAGRA)),
            "[Bagra Army] trait"
        );
        assert!(
            !eligible_return(LiveCard::loose(&PLAIN)),
            "no eligible name/trait"
        );
    }

    // [On Play]: trash a hand card → return the [Bagra Army] Digimon from trash to hand. Real engine.
    #[test]
    fn on_play_trashes_hand_to_return_bagra() {
        let reg = Registry::new(vec![&CARD, &HANDCARD, &BAGRA, &PLAIN, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX10-027".into(), "T-HAND".into()];
        // Trash: an eligible [Bagra Army] Digimon (index 0) + a non-eligible (index 1).
        g.players[0].trash = vec!["T-BAGRA".into(), "T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BAGRA"),
            "the [Bagra Army] Digimon returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-BAGRA"),
            "it left the trash"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-HAND"),
            "the hand card was trashed as cost"
        );
    }

    // Q3663: with NO eligible Digimon in the trash yet, the hand card the cost trashes is itself one
    // — the gate must be offered, and that card is then the return candidate.
    #[test]
    fn hand_card_paid_as_cost_is_itself_the_return_candidate() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &PLAIN, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX10-027".into(), "T-BAGRA".into()];
        g.players[0].trash = vec!["T-PLN".into()]; // nothing eligible in the trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_return = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_return = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == RETURN_PICK.en);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } if is_return => {
                    saw_return = true;
                    assert_eq!(
                        options,
                        vec!["T-BAGRA".to_string()],
                        "the card just trashed as the cost is the return candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_return,
            "the gate was offered and reached the return pick"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BAGRA"),
            "the card trashed as the cost came back to hand"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLN".to_string()],
            "only the non-eligible card is left in the trash"
        );
    }

    // §15-7-5: nothing eligible in the trash and nothing eligible in hand — the gate is still
    // offered and saying yes really trashes the hand card; the return simply finds nothing.
    #[test]
    fn the_trash_gate_is_offered_with_nothing_to_return() {
        let reg = Registry::new(vec![&CARD, &HANDCARD, &PLAIN, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX10-027".into(), "T-HAND".into()]; // T-HAND is not eligible
        g.players[0].trash = vec!["T-PLN".into()]; // nothing eligible in the trash either
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&RETURN_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&RETURN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-HAND"),
            "the cost really was paid"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-HAND"),
            "the trashed card stayed in the trash — nothing eligible to return"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // box #1 [When Digivolving]: trash a hand card → return the [Bagra Army] Digimon from trash to
    // hand, via a real digivolve.
    #[test]
    fn when_digivolving_trashes_hand_to_return_bagra() {
        let reg = Registry::new(vec![&CARD, &BASE3, &HANDCARD, &BAGRA, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B3"])); // the digivolve source
        g.players[0].hand = vec!["EX10-027".into(), "T-HAND".into()];
        g.players[0].deck = vec!["T-B3".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-BAGRA".into(), "T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BAGRA"),
            "the [Bagra Army] Digimon returned to hand from [When Digivolving]"
        );
    }

    // box #2 [On Deletion] ＜Save＞: a real deletion places DeadlyAxemon under a chosen own Tamer.
    #[test]
    fn on_deletion_save_places_under_tamer() {
        static TAMER: CardDef = CardDef {
            number: "T-TMR",
            name: "Tamermon",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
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
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) acts and deletes p0's DeadlyAxemon
        g.phase = Phase::Main;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX10-027"]));
        g.players[0].battle.push(inst(2, &["T-TMR"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer on field");
        assert_eq!(
            tamer.stack_bottom().map(String::as_str),
            Some("EX10-027"),
            "saved under the Tamer"
        );
    }

    // Inherited ＜Retaliation＞: a buried DeadlyAxemon grants its carrier ＜Retaliation＞.
    #[test]
    fn inherited_grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &BASE3]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX10-027", "T-B3"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "the carrier gains ＜Retaliation＞ from the inherited box"
        );
    }
}
