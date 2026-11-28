//! BT26-029 Aegiochusmon: Holy（アイギオテュースモン：ホーリー） — Yellow/Black Digimon.
//! Lv.5 / DP 8000 / play 8 / Ultimate / Vaccine / Shaman・Iliad・TS.
//! Digivolve: Yellow/Black Lv.4: Cost 4. [Digivolve] [Aegiomon]: Cost 3.
//! ＜Decode ([Aegiomon])＞ ＜Ascension＞ (When this Digimon is deleted, you may place this card as the top security card.)
//! [On Play] [When Digivolving] By trashing your top security card, until your opponent's turn ends,
//! their effects can't reduce the DP of 1 of your Digimon, trash any of its stacked cards,
//! or return them to hands or decks.
//! [All Turns] [Once Per Turn] When your security stack is removed from,
//! 3 of your opponent's Digimon get -5000 DP for the turn.
//! (Rule) Trait: Has [Angel] Type.
//! [Inherited] [All Turns] [Once Per Turn] When your security stack is removed from,
//! ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Security] None.
//! Q6995/Q7195: stacked-card protection does not prevent a whole Digimon from leaving.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_029::{
    DEDIGIVOLVE_PICK, DP_PICK, PROTECT_GATE, PROTECT_PICK,
};

static PROTECT: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PROTECT_GATE),
    payment: CostPlan::One(CostPart::TrashSecurityTop {
        opponent: false,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(target) = ctx
            .pick_from_iids_prompt(
                ctx.all_digimons(Filter::your_digimon()),
                1,
                1,
                &PROTECT_PICK,
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(
            [
                Immunity::DpReductionByOpponentEffects,
                Immunity::DigivolutionTrashByEffects,
                Immunity::StackReturnByOpponentEffects,
            ]
            .into_iter()
            .map(|immunity| Op::GrantImmunity {
                targets: vec![target.clone()],
                immunity,
                duration: until_their_turn_end(ctx),
            })
            .collect(),
        ))
    }),
});

fn own_security_removed(ctx: &Ctx) -> bool {
    matches!(&ctx.event, Event::SecurityRemoved { players, .. } if players.contains(&ctx.controller))
}

fn minus_dp(ctx: &ActivationCtx) -> RunResult {
    Ok(Outcome::Sequence(
        Simultaneous::ModifyDp {
            targets: ctx.pick_from_iids_prompt(
                ctx.all_digimons(Filter::opponent_digimon()),
                3,
                3,
                &DP_PICK,
            )?,
            delta: -5000,
            duration: Duration::ThisTurn,
        }
        .into_ops(),
    ))
}

fn dedigivolve(ctx: &ActivationCtx) -> RunResult {
    Ok(Outcome::Sequence(
        ctx.pick_from_iids_prompt(
            ctx.all_digimons(Filter::opponent_digimon()),
            1,
            1,
            &DEDIGIVOLVE_PICK,
        )?
        .into_iter()
        .map(|iid| Op::DeDigivolve { iid, max: 1 })
        .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-029",
    name: "アイギオテュースモン：ホーリー",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["天使型"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("アイギオモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[
        Property::Decode {
            spec: &DecodeSpec {
                name: Some("アイギオモン"),
                ..DecodeSpec::EMPTY
            },
        },
        Property::Ascension,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing your top security card, until your opponent's turn ends, their effects can't reduce the DP of 1 of your Digimon, trash any of its stacked cards, or return them to hands or decks.",
                "【登場時】【進化時】自分のセキュリティを上から1枚破棄することで、相手のターン終了まで、自分のデジモン1体は相手の効果で、DPをマイナスされず、重ねられているカードは手札/デッキに戻らず、破棄されない。",
                "【登場時】【進化時】從我方安全區最上面廢除1張卡片，在對方回合結束前，我方1隻數碼寶貝不會因對方的效果減少DP值、疊放的卡片不會放回手牌/卡組、也不會被廢除。",
                "【登场时】【进化时】可丢弃我方安防区最上方的1张卡牌，直到对方的回合结束为止，我方1只数码宝贝的DP不会因对方效果减少，且其重叠的卡牌不会因对方效果放回到手牌/卡组以及被丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, 3 of your opponent's Digimon get -5000 DP for the turn.",
                "【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、ターン終了まで、相手のデジモン3体をDP-5000｡",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，在回合結束前，對方3隻數碼寶貝的DP值-5000｡",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，直到回合结束为止，对方3只数码宝贝的DP-5000｡",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、相手のデジモン1体を≪退化1≫。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，將對方1隻數碼寶貝《退化1》。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，将对方的1只数码宝贝《退化1》。",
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
                stages: &PROTECT,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PROTECT,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(own_security_removed)),
                run: minus_dp,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(own_security_removed)),
                run: dedigivolve,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AEGIOMON: CardDef = CardDef {
        number: "T546-AEGIOMON",
        name: "アイギオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T546-HIGH",
        name: "Target",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TRASHER: CardDef = CardDef {
        number: "T546-TRASHER",
        name: "Security removal fixture",
        card_type: CardType::Digimon,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn board(inherited: bool) -> (Game, Registry) {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 5;
        g.next_iid = 100;
        g.players[0].deck = vec![AEGIOMON.number.into(); 6];
        g.players[0].security = vec![AEGIOMON.number.into(); 3];
        g.players[0].battle = vec![Instance::new(
            1,
            if inherited {
                vec![CARD.number.into(), TRASHER.number.into()]
            } else {
                vec![AEGIOMON.number.into()]
            },
        )];
        g.players[1].battle = (10..13)
            .map(|iid| Instance::new(iid, vec![AEGIOMON.number.into(), HIGH.number.into()]))
            .collect();
        (g, Registry::new(vec![&CARD, &AEGIOMON, &HIGH, &TRASHER]))
    }

    fn finish(e: &mut Engine, mut step: StepResult, skip: bool) {
        for _ in 0..20 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().unwrap().kind;
            let answer = if skip && matches!(kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if let DecisionKind::ChoosePendingEffect { options } = kind.selection_kind() {
                Answer::Number(options.len() as i32)
            } else {
                crate::card_test_choices::first_complete_selection(kind)
            };
            step = e.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle);
    }

    #[test]
    fn play_and_digivolve_pay_security_then_protect_and_trigger_three_dp_reductions() {
        for evolve in [false, true] {
            let (mut g, reg) = board(false);
            g.players[0].hand = vec![CARD.number.into()];
            let mut e = Engine::new(g, &reg);
            let action = if evolve {
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }
            } else {
                Action::PlayFromHand { player: 0, idx: 0 }
            };
            let step = e.act(action);
            finish(&mut e, step, false);
            assert_eq!(e.committed().players[0].security.len(), 2);
            assert_eq!(e.committed().memory, if evolve { 7 } else { 2 });
            let modifiers = crate::collect_modifiers(e.committed(), &reg, 1);
            for protection in [
                Immunity::DpReductionByOpponentEffects,
                Immunity::DigivolutionTrashByEffects,
                Immunity::StackReturnByOpponentEffects,
            ] {
                assert!(
                    modifiers.contains(&Modifier::Immune(protection)),
                    "{protection:?}"
                );
            }
            for iid in 10..13 {
                assert_eq!(crate::effective_dp(e.committed(), &reg, iid), 10000);
            }
            assert_eq!(
                e.committed().players[0].deck.len(),
                if evolve { 5 } else { 6 }
            );
        }
    }

    #[test]
    fn three_target_dp_events_observe_the_completed_batch_in_either_order() {
        static REMOVER: CardDef = CardDef {
            number: "T546-DP-TRASHER",
            name: "Security removal fixture",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(5000),
            effects: TRASHER.effects,
            ..CardDef::EMPTY
        };
        let mut cards: Vec<_> = crate::cards::all_cards()
            .into_iter()
            .filter(|card| ["BT26-029", "EX10-010", "EX8-053", "BT5-112"].contains(&card.number))
            .collect();
        cards.extend([&REMOVER, &AEGIOMON]);
        let reg = Registry::new(cards);
        for reverse in [false, true] {
            let (mut g, _) = board(false);
            g.players[0].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec!["EX10-010".into()]),
                Instance::new(3, vec![REMOVER.number.into()]),
            ];
            g.players[1].battle = vec![
                Instance::new(10, vec!["EX8-053".into()]),
                Instance::new(11, vec!["BT5-112".into()]),
            ];
            if reverse {
                g.players[1].battle.reverse();
            }
            assert_eq!(crate::effective_dp(&g, &reg, 10), 16000);
            let mut e = Engine::new(g, &reg);
            let step = e.act(Action::ActivateMain { iid: 3 });
            finish(&mut e, step, false);
            assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 6000);
            let logged: Vec<_> = e
                .events()
                .iter()
                .filter_map(|event| match event {
                    ClientEvent::DpChanged { card, to, .. } if card.iid == Some(10) => *to,
                    _ => None,
                })
                .collect();
            assert_eq!(logged, vec![6000], "target order reversed: {reverse}");
        }
    }

    #[test]
    fn decline_or_empty_security_gives_no_protection_or_dp_reduction() {
        for empty in [false, true] {
            let (mut g, reg) = board(false);
            if empty {
                g.players[0].security.clear();
            }
            g.players[0].hand = vec![CARD.number.into()];
            let mut e = Engine::new(g, &reg);
            let step = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            finish(&mut e, step, true);
            assert_eq!(
                e.committed().players[0].security.len(),
                if empty { 0 } else { 3 }
            );
            assert!(
                !crate::collect_modifiers(e.committed(), &reg, 1)
                    .contains(&Modifier::Immune(Immunity::StackReturnByOpponentEffects))
            );
            assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 15000);
        }
    }

    #[test]
    fn inherited_security_removal_dedigivolves_only_once_each_turn() {
        let (g, reg) = board(true);
        let mut e = Engine::new(g, &reg);
        for _ in 0..2 {
            let step = e.act(Action::ActivateMain { iid: 1 });
            finish(&mut e, step, false);
        }
        assert_eq!(e.committed().players[0].security.len(), 1);
        assert_eq!(
            e.committed().players[1]
                .battle
                .iter()
                .filter(|i| i.stack().len() == 1)
                .count(),
            1
        );
        assert_eq!(
            e.committed().players[1]
                .trash
                .iter()
                .filter(|c| c.number() == HIGH.number)
                .count(),
            1
        );
    }
    #[test]
    fn decode_then_ascension_play_aegiomon_and_place_deleted_top_in_security() {
        static DELETER: CardDef = CardDef {
            number: "T546-DELETER",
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
            card_type: CardType::Digimon,
            level: CardNumber::new(6),
            dp: CardNumber::new(15000),
            ..CardDef::EMPTY
        };
        let (mut g, _) = board(false);
        g.players[0].battle = vec![
            Instance::new(
                1,
                vec![
                    HIGH.number.into(),
                    AEGIOMON.number.into(),
                    CARD.number.into(),
                ],
            ),
            Instance::new(2, vec![DELETER.number.into()]),
        ];
        let reg = Registry::new(vec![&CARD, &AEGIOMON, &HIGH, &DELETER]);
        let mut e = Engine::new(g, &reg);
        let step = e.act(Action::ActivateMain { iid: 2 });
        finish(&mut e, step, false);
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 1));
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|c| c == AEGIOMON.number))
        );
        assert_eq!(
            e.committed().players[0]
                .security
                .last()
                .unwrap()
                .card
                .number(),
            CARD.number
        );
        assert!(!e.committed().players[0].security.last().unwrap().faceup);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|c| c.number() == HIGH.number)
        );
    }
}
