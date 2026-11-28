//! BT26-025 レオルモン — Yellow Digimon / Lv.3 / DP1000 / play3.
//! 成長期 / ワクチン種 / 聖獣型・グローイングドーン・ビートブレイク.
//! Digivolve: Yellow Lv.2: cost0. 〔進化〕特徴「グローイングドーン」を持つLv.2:コスト0
//! 【移動時】【登場時】自分のセキュリティの上から1枚を特徴「グローイングドーン」を持つ自分のテイマーの下に裏向きで置くことで、≪リカバリー+1≫。
//! Inherited: 【アタック時】[ターン1回]自分のセキュリティを上から1枚手札に加えられる。その後、自分のセキュリティが0枚なら、≪リカバリー+1≫。
//! Security: none.

use crate::card_query::catalog::bt26_025::GLOWING_DAWN;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_025::{ADD_HAND, HOST_PICK, STORE_GATE};

static STORE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&STORE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnSecurityTopFacedownUnderTamer {
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.all_digimons(
                    Filter::your_digimon()
                        .card_type(Some(CardType::Tamer))
                        .with_trait(&GLOWING_DAWN),
                )
            },
            prompt: &HOST_PICK,
            auto_single: true,
        },
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});

fn recover_if_empty(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.security_len(ctx.controller) == 0 {
        Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT26-025",
    name: "レオルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["グローイングドーン"],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] By placing your top security card face down under any of your [Glowing Dawn] trait Tamers, ＜Recovery +1＞.",
                "【移動時】【登場時】自分のセキュリティの上から1枚を特徴「グローイングドーン」を持つ自分のテイマーの下に裏向きで置くことで、≪リカバリー+1≫。",
                "【移動時】【登場時】從我方安全區最上面將1張卡片背面朝上放置在我方擁有「灼熱黎明」特徵的馴獸師下面，《復活+1》。",
                "【移动时】【登场时】可将我方安防区最上方的1张卡牌正面朝下置于我方拥有“光辉黎明”特征的驯兽师最下方，并《恢复+1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may add your top security card to the hand. Then, if you have 0 security cards, ＜Recovery +1＞.",
                "【アタック時】[ターン1回]自分のセキュリティを上から1枚手札に加えられる。その後、自分のセキュリティが0枚なら、≪リカバリー+1≫。",
                "【攻擊時】［每回合1次］從我方安全區最上面將1張卡片加入手牌。之後，若我方安全區卡片0張，《復活+1》。",
                "【攻击时】[每回合1次]可以将我方安防区最上方的1张卡牌加入手牌。此后，若我方的安防卡牌为0张，则《恢复+1》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenMoving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &STORE,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &STORE,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    if ctx.game.security_len(ctx.controller) > 0
                        && ctx.pick_yesno_prompt(&ADD_HAND)?
                    {
                        Ok(Outcome::then_sequence(
                            vec![Op::MoveToHand {
                                player: ctx.controller,
                                zone: CardZone::Security,
                                indices: vec![ctx.game.security_len(ctx.controller) - 1],
                            }],
                            |ctx, _| recover_if_empty(ctx),
                        ))
                    } else {
                        recover_if_empty(ctx)
                    }
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    static HOST: CardDef = CardDef {
        number: "T554025-H",
        name: "host",
        card_type: CardType::Digimon,
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T554025-T",
        card_type: CardType::Tamer,
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    fn board() -> (Game, Registry) {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 20;
        for p in &mut g.players {
            p.deck = vec![HOST.number.into(); 8];
            p.security = vec![SecCard::down(HOST.number.into()); 3];
        }
        g.players[0].battle = vec![Instance::new(1, vec![TAMER.number.into()])];
        (g, Registry::new(vec![&CARD, &HOST, &TAMER]))
    }

    fn finish(e: &mut Engine<'_>, mut step: StepResult, skip: bool) {
        for _ in 0..24 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().unwrap().kind;
            let answer = if skip && matches!(kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                match kind.selection_kind() {
                    DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::YesNo if skip => Answer::Bool(false),
                    _ => crate::card_test_choices::first_complete_selection(kind),
                }
            };
            step = e.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
    }

    #[test]
    fn play_or_moving_stores_security_before_recovery_and_can_decline() {
        for moving in [false, true] {
            for skip in [false, true] {
                let (mut g, r) = board();
                let action = if moving {
                    g.phase = Phase::Breeding;
                    g.players[0].breeding = vec![Instance::new(2, vec![CARD.number.into()])];
                    Action::AdvancePhase
                } else {
                    g.players[0].hand = vec![CARD.number.into()];
                    Action::PlayFromHand { player: 0, idx: 0 }
                };
                let mut e = Engine::new(g, &r);
                let mut step = e.act(action);
                if moving
                    && matches!(
                        e.decision().map(|d| d.kind.selection_kind()),
                        Some(DecisionKind::ChooseMode { .. })
                    )
                {
                    step = e.answer_choice(Answer::Number(1));
                }
                finish(&mut e, step, skip);
                let p = &e.committed().players[0];
                assert_eq!(p.security.len(), 3);
                assert_eq!(p.deck.len(), if skip { 8 } else { 7 });
                assert_eq!(p.battle[0].stack().len(), if skip { 1 } else { 2 });
                if !skip {
                    assert!(p.battle[0].slots()[0].face_down);
                }
            }
        }
    }
    #[test]
    fn inherited_recovery_reads_security_after_optional_addition() {
        for (security, skip, expected_security, hand) in [
            (0, false, 1, 0),
            (1, false, 1, 1),
            (2, false, 1, 1),
            (1, true, 1, 0),
        ] {
            let (mut g, r) = board();
            g.players[0].battle = vec![Instance::new(
                1,
                vec![CARD.number.into(), HOST.number.into()],
            )];
            g.players[0].security = vec![SecCard::down(HOST.number.into()); security];
            let mut e = Engine::new(g, &r);
            let step = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            finish(&mut e, step, skip);
            assert_eq!(e.committed().players[0].security.len(), expected_security);
            assert_eq!(e.committed().players[0].hand.len(), hand);
        }
    }
    #[test]
    fn no_security_or_matching_tamer_cannot_pay() {
        for empty in [true, false] {
            let (mut g, r) = board();
            if empty {
                g.players[0].security.clear();
            } else {
                g.players[0].battle.clear();
            }
            g.players[0].hand = vec![CARD.number.into()];
            let mut e = Engine::new(g, &r);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::Idle
            );
            assert_eq!(e.committed().players[0].deck.len(), 8);
        }
    }
}
