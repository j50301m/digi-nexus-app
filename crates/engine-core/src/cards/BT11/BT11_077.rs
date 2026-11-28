//! BT11-077 Chikurimon（チクリモン） — Purple Digimon, Lv.3, DP 1000, play cost 4, Rookie, [Mine]/[Bagra Army],
//! Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [On Play] By deleting this Digimon, reveal the top 5 cards of your deck. Add 1 card with
//!         [Bagra Army] in its traits among them to your hand. Place the rest at the bottom of your
//!         deck in any order.
//!         [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! Inherited: [Opponent's Turn] When an effect trashes this card from digivolution cards, gain 1
//!            memory.
//! Security: (none)
//!
//! References: Q2105, §15-4, §15-7-2.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt11_077::GROUP_BAGRA_ARMY;

use crate::decision::prompt::catalog::bt11_077::DELETE_GATE;

use crate::decision::prompt::catalog::bt11_077::REVEAL_PICK;

fn bagra_army(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt11_077::TRAIT_EXACT_1.matches(&d)
}

static ON_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DELETE_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::reveal(
                p,
                5,
                RevealRemainder::DeckBottom,
                move |ctx, batch| {
                    let reveal = ctx.revealed(&batch);
                    let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, bagra_army);
                    // "Add 1 [Bagra Army] card" — one max-1 group over the eligible offsets (skip if none).
                    let to_hand_offsets = if eligible.is_empty() {
                        Vec::new()
                    } else {
                        ctx.pick_grouped_from_revealed_prompt(
                            &reveal,
                            vec![RevealGroup {
                                label: GroupLabel::Text(GROUP_BAGRA_ARMY.clone()),
                                eligible,
                                min: 1,
                                max: 1,
                            }],
                            &REVEAL_PICK,
                        )?
                    };
                    Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                        batch,
                        routes: vec![RevealRoute::Hand(to_hand_offsets)],
                        rest: RevealRemainder::DeckBottom,
                    }]))
                },
            ))
        }),
    }),
};

/// inherited `[Opponent's Turn]` M1: when an effect trashes this digivolution card, gain 1 memory.
fn inherited_trashed_gain_memory(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { owner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() == owner {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: owner,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-077",
    prints_save: true,
    name: "チクリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINE, crate::TypeTrait::BAGRA_ARMY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an effect trashes this card from digivolution cards, gain 1 memory.",
                "【相手のターン】このカードが効果で進化元から破棄されたとき、メモリー+1。",
                "【對方回合】此張卡片因效果而從進化元中被廢除時，記憶體+1。",
                "【对方的回合】当此卡牌因效果而从进化源中被丢弃时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By deleting this Digimon, reveal the top 5 cards of your deck. Add 1 card with [Bagra Army] in its traits among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】このデジモンを消滅させることで、自分のデッキの上から5枚オープンする。その中の特徴に「バグラ軍」を持つカード1枚を手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】消滅此數碼寶貝，從我方卡組最上面翻開5張卡片。將其中1張擁有「巴古拉軍」特徵的卡片加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】可消灭此数码宝贝，并翻开我方卡组最上方的5张卡牌。将其中1张拥有“巴格拉军”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
                stages: &ON_PLAY_STAGES,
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
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_trashed_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BAGRA: CardDef = CardDef {
        number: "T-BG",
        name: "バグラモン-ish",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: deletes itself (the cost), reveals 5, adds a [Bagra Army] card, rest to deck bottom.
    #[test]
    fn on_play_self_deletes_and_adds_bagra_army() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-077".into()];
        // revealed top 5 (tail = top): BAGRA(o0), FILLER×4.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-BG".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                ref other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| i.stack_top().map(String::as_str) != Some("BT11-077")),
            "Chikurimon deleted itself (the [On Play] cost)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BG".to_string()),
            "[Bagra Army] card added to hand"
        );
        // the remaining revealed fillers went to the deck bottom (still in the deck).
        assert!(
            c.players[0].deck.iter().filter(|x| *x == "T-FILL").count() >= 4,
            "rest to deck bottom"
        );
    }

    // A board-wide "your Digimon can't be deleted by effects" source — it covers the Chikurimon
    // that is played during the test (Scope::YourAll re-reads the board every time).
    static WARD: CardDef = CardDef {
        number: "T-WARD",
        name: "Wardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::DeletionByEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };

    // §15-7-2: Chikurimon can't be deleted by effects ⇒ the "by deleting this Digimon"
    // cost was not executed ⇒ NO reveal, NO [Bagra Army] card added.
    #[test]
    fn an_undeletable_self_withholds_the_reveal() {
        let reg = Registry::new(vec![&CARD, &BAGRA, &FILLER, &WARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-WARD"]));
        g.players[0].hand = vec!["BT11-077".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-BG".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                ref other => panic!("unpaid delete must not ask reveal: {other:?}"),
            };
        }
        assert!(guard < 10, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT11-077")),
            "the self-delete cost was blocked ⇒ Chikurimon is still on the field"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BG".to_string()),
            "§15-7-2: the cost was not executed ⇒ no reveal, nothing added"
        );
        assert_eq!(
            c.players[0].deck.last().map(|card| card.as_str()),
            Some("T-BG"),
            "the deck top is untouched (no reveal happened)"
        );
    }

    static TAMER77: CardDef = CardDef {
        number: "T-TM77",
        name: "Tamermon77",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Deletion] <Save>: the [On Play] self-delete cost also fires the ＜Save＞ box (effects[1])
    // when a Tamer is available to place it under.
    #[test]
    fn on_play_self_delete_also_triggers_save() {
        let reg = Registry::new(vec![&CARD, &TAMER77, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-TM77"]));
        g.players[0].hand = vec!["BT11-077".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT11-077"),
            "the self-deleted Chikurimon was saved under the Tamer"
        );
    }

    // inherited [Opponent's Turn]: when an effect trashes this card from a stack on the OPPONENT's
    // turn, gain 1 memory. (Driven directly via the M1 event the way BT10-075 tests it.)
    #[test]
    fn inherited_gains_memory_on_opponent_turn_stack_trash() {
        // A p1 [Main] Digimon whose effect trashes the bottom digivolution card of p0's stack.
        static TRASHER: CardDef = CardDef {
            number: "T-TRSH",
            name: "Trashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashBottomDigivolution {
                                iid: ctx.game.test_reference(1),
                                count: Declared::Fixed(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILLER, &TRASHER]);
        let mut g = Game::new();
        g.turn = 1; // [Opponent's Turn] relative to p0 (the stack owner)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        // p0: a top FILLER over a buried Chikurimon (the inherited box is live as a digivolution card).
        g.players[0].battle.push(inst(1, &["BT11-077", "T-FILL"]));
        g.players[1].battle.push(inst(2, &["T-TRSH"]));
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            1,
            "gained 1 memory (stack-trashed on opp turn)"
        );
    }

    #[test]
    fn declining_self_delete_does_not_reveal_or_save() {
        let reg = Registry::new(vec![&CARD, &TAMER77, &BAGRA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-TM77"]));
        g.players[0].hand = vec!["BT11-077".into()];
        g.players[0].deck = vec!["T-BG".into(); 5];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.committed().players[0].deck.len(), 5);
        assert_eq!(e.committed().players[0].battle.len(), 2);
        assert_eq!(e.committed().players[0].battle[0].stack(), &["T-TM77"]);
        assert!(e.committed().players[0].trash.is_empty());
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::Revealed { .. }))
        );
    }
}
