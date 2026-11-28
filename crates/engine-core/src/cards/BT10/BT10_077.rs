//! BT10-077 MadLeomon（マッドレオモン） — Purple Digimon, Lv.4, DP 4000, play cost 5, Champion, Virus,
//! [Undead]/[Bagra Army].
//! Digivolve: Purple Lv.3: cost 2.
//! Effect: [Opponent's Turn][Once Per Turn] When an effect adds cards to your opponent's hand, by
//!         trashing 1 of this Digimon's digivolution cards, your opponent trashes cards in their hand
//!         equal to the number of cards added to their hand by the effect.
//!         [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! Special Play Condition: DigiXros -2: 1 Digimon card w/[Bagra Army] in traits.
//! Inherited: [Opponent's Turn] When an effect trashes this digivolution card, gain 1 memory.
//! Security: (none)
//!
//! Boxes:
//!
//! - DigiXros -2: a single [Bagra Army]-trait Digimon material slot (cost reduction 2).
//!
//! References: Q1998, Q1999, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_077::OPP_TRASH_PICK;
use crate::decision::prompt::catalog::bt10_077::TRASH_GATE;

static OPPONENT_HAND_GREW_TRASH_BACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::CardAddedToHand { player, count } = ctx.event.clone() else {
            return false;
        };

        if player == ctx.controller {
            return false;
        }
        if count == 0 {
            return false; // nothing was added
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashSelfDigivolution {
            count: 1,
            prompt: &crate::ctx::CHOSEN_TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::CardAddedToHand { player, count } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };
            let opp = player;

            // §15-7-2: the opponent picks what to trash only once the cost was actually paid.
            // The OPPONENT chooses which of their own hand cards to trash (chooser = opp).
            // §15-8-3-7: how many they still have is read on the post-cost board.
            let n = count.min(ctx.game.hand_len(opp)) as u8;
            if n == 0 {
                return Ok(Outcome::Nothing);
            }
            let indices =
                ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, n, n, &OPP_TRASH_PICK)?;
            Ok(Outcome::Sequence(vec![Op::TrashFromHand {
                player: opp,
                indices,
            }]))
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
    number: "BT10-077",
    prints_save: true,
    name: "マッドレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::BAGRA_ARMY],
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            traits: &["バグラ軍"],
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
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
                "[Opponent's Turn] When an effect trashes this digivolution card, gain 1 memory.",
                "【相手のターン】このカードが効果で進化元から破棄されたとき、メモリー+1。",
                "【對方回合】此張卡片因效果而從進化元中被廢除時，記憶體+1。",
                "【对方的回合】当此卡牌因效果从进化源中被丢弃时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an effect adds cards to your opponent's hand, by trashing 1 of this Digimon's digivolution cards, your opponent trashes cards in their hand equal to the number of cards added to their hand by the effect.",
                "【相手のターン】[ターンに1回]効果で相手の手札が増えたとき、このデジモンの進化元を、選んで1枚破棄することで相手は増えた枚数と同じだけ、相手の手札を破棄する。",
                "【對方回合】［每回合1次］對方因效果而增加手牌時，選擇並廢除1張此數碼寶貝的進化元卡，並廢除對方和增加張數相同數量的手牌。",
                "【对方的回合】[每回合1次]当对方的手牌因效果而增加时，可选择并丢弃此数码宝贝的1张进化源，并丢弃对方增加手牌相同张数的手牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OpponentCardAddedToHand,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &OPPONENT_HAND_GREW_TRASH_BACK_STAGES,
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

    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 `[Main]` Digimon whose effect grows p1's OWN hand by 2 (an effect hand-add → M8 fires on
    // p0's MadLeomon as the OPPONENT-side reactor).
    static GROWER: CardDef = CardDef {
        number: "T-GROW",
        name: "Growmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 2,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HC",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M8: p1's effect adds 2 to p1's hand → p0's MadLeomon trashes 1 under-card → p1 trashes 2.
    #[test]
    fn opponent_hand_add_makes_opponent_trash_that_many() {
        let reg = Registry::new(vec![&CARD, &UNDER, &GROWER, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 1; // p1's (the opponent's) turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // p0's MadLeomon WITH a digivolution card (the trash cost material).
        g.players[0].battle.push(stack(1, &["T-UND", "BT10-077"]));
        g.players[1].hand = vec!["T-GROW".into()];
        // p1's deck supplies the 2 drawn cards; p1 also keeps some hand cards to trash from after.
        g.players[1].deck = vec!["T-HC".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { max, .. } => {
                    e.answer_choice(Answer::Indices((0..max as usize).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        // p1 drew 2 then trashed 2 (the number added) → net hand back to where the 2 draws left it
        // minus 2 = the same as before the draws. We assert the trash holds the 2 trashed cards.
        assert!(
            c.players[1].trash.iter().filter(|x| *x == "T-HC").count() >= 2,
            "the opponent trashed 2 cards (the number added by the effect)"
        );
        // MadLeomon's digivolution card was trashed.
        let madleo = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(madleo.stack().len(), 1, "the under-card cost was paid");
    }

    // §15-7-5 (ruling 99): Q1999's draw-then-trash — 2 cards were ADDED, so the box fires, but the
    // opponent's hand is empty again by the time it resolves. The gate is still offered; saying yes
    // really trashes the under-card, the opponent trashes nothing, and no §15-7-2 line appears.
    #[test]
    fn the_trash_gate_is_offered_with_an_empty_opponent_hand() {
        // Adds 2 to its controller's hand and immediately trashes them both.
        static GROW_THEN_TRASH: CardDef = CardDef {
            number: "T-GROWT",
            name: "Growtrashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let p = ctx.controller;
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Draw { player: p, n: 2 },
                            crate::OpData::TrashFromHand {
                                player: p,
                                indices: vec![0, 1],
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &UNDER, &GROW_THEN_TRASH, &HANDCARD]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(stack(1, &["T-UND", "BT10-077"]));
        g.players[1].hand = vec!["T-GROWT".into()];
        g.players[1].deck = vec!["T-HC".into(); 5];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 1, idx: 0 }),
            StepResult::AwaitDecision,
            "the under-card cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::Idle,
            "the opponent is asked nothing — their hand is already empty"
        );
        let c = e.committed();
        assert!(c.players[1].hand.is_empty());
        let madleo = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("マッドレオモン");
        assert_eq!(madleo.stack().len(), 1, "the cost really was paid");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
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
    static DELETER77: CardDef = CardDef {
        number: "T-DEL77",
        name: "Deletermon77",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    // [On Deletion] <Save>: may place this card under one of your Tamers.
    #[test]
    fn on_deletion_save_places_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER77, &DELETER77]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(stack(1, &["BT10-077"]));
        g.players[0].battle.push(stack(2, &["T-TM77"]));
        g.players[0].battle.push(stack(3, &["T-DEL77"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(tamer.stack().iter().any(|x| x == "BT10-077"));
    }

    // inherited [Opponent's Turn] `When::ThisDigivolutionCardTrashed` (M1): buried under a host;
    // an EFFECT deletes the whole stack on the OWNER's opponent's turn → gain 1 memory.
    #[test]
    fn inherited_gains_memory_when_trashed_by_effect_on_opponents_turn() {
        static HOST77: CardDef = CardDef {
            number: "T-HOST77",
            name: "Hostmon77",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static DEL77B: CardDef = CardDef {
            number: "T-DEL77B",
            name: "Delmon77B",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
        let reg = Registry::new(vec![&CARD, &HOST77, &DEL77B]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack(1, &["BT10-077", "T-HOST77"]));
        g.players[1].battle.push(stack(9, &["T-DEL77B"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(c.players[0].trash.iter().any(|x| x == "BT10-077"));
        assert_eq!(c.memory, 1, "p0 gained 1 memory");
    }
}
