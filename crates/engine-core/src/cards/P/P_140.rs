//! P-140 MegaKabuterimon (アトラーカブテリモン) — digimon; green/blue; play 8.
//! Level: 5; DP: 8000; Form: Ultimate; Attribute: Data; Traits: 昆虫型.
//! Digivolve: [{"colors": ["green", "blue"], "cost": 4, "level": 4}].
//! [特殊進化]: 〔進化〕特徴に「昆虫型」を持つLv.4:コスト3
//! [効果]: ≪回避≫
//! 【お互いのターン】このデジモンがレスト状態の間、このデジモンは相手のデジモンの効果を受けない。
//! [進化元効果]: 【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。
//! Inherited / Security: see quoted fields above.
//! Q&A: Q4247, Q4248.

use crate::cards::prelude::*;

fn suspended(ctx: &PersistentCtx) -> bool {
    ctx.this_instance().is_some_and(|i| i.suspended())
}

pub static CARD: CardDef = CardDef {
    number: "P-140",
    name: "アトラーカブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    form: Form::Ultimate,
    attribute: Attribute::Data,
    play_cost: CardNumber::new(8),
    traits: &[TypeTrait::INSECTOID],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            traits: &["昆虫型"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Evade],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: suspended,
            grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
        },
    }],
    effect_texts: &[
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Persistent(0),
            ],
            id: "main-1",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Special Digivolution Condition] [Digivolve]",
                "[特殊進化]",
                "",
                "",
            )),
            text: PromptText::new(
                "[Special Digivolution Condition] [Digivolve] Lv.4 w/[Insectoid] trait: Cost 3\n＜Evade＞[All Turns] While this Digimon is suspended, it isn't affected by the effects of your opponent's Digimon.",
                "[特殊進化] 〔進化〕特徴に「昆虫型」を持つLv.4:コスト3\n≪回避≫【お互いのターン】このデジモンがレスト状態の間、このデジモンは相手のデジモンの効果を受けない。",
                "〔進化〕擁有「昆蟲型」特徵Lv.4:消耗值3《回避》【雙方回合】此數碼寶貝在休息狀態時，此數碼寶貝不受對方數碼寶貝的效果影響。",
                "〔进化〕拥有“昆虫型”特征的Lv.4：费用3\n《回避》\n【双方的回合】此数码宝贝处于休息状态的期间，此数码宝贝不受到对方数码宝贝的效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[0],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, trash the top card of your opponent's security stack.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenDeletesDigimon,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(|ctx| {
                matches!(
                    ctx.event,
                    Event::DeletedAnother {
                        cause: Cause::Battle,
                        ..
                    }
                )
            })),
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                    player: 1 - ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input, instance as inst};
    fn registry() -> Registry {
        Registry::new(crate::cards::all_cards())
    }
    fn board() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec!["BT1-010".into(); 20];
            p.security = vec!["BT1-010".into(); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult) {
        for _ in 0..80 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = e.decision().expect("actual pause").kind.clone();
            let raw = match kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    common::greedy_role_answer(roles)
                }
                _ => crate::card_test_choices::first_complete_selection(&kind),
            };
            step = answer(e, r, raw);
        }
        assert_eq!(step, StepResult::Idle);
    }
    fn act<'r>(e: &mut Engine<'r>, r: &'r Registry, action: Action) {
        let step = input(e, r, Ok(action));
        finish(e, r, step);
    }
    fn has(g: &Game, p: usize, n: &str) -> bool {
        g.players[p]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|top| top == n))
    }

    #[test]
    fn suspended_immunity_blocks_actual_opposing_digimon_but_not_option_deletion() {
        let r = registry();
        for rested in [true, false] {
            let mut g = board();
            g.turn = 1;
            g.memory = -10;
            g.players[0].battle = vec![inst(1, &[CARD.number], rested)];
            g.players[1].battle = vec![inst(10, &["ST1-11"], false)];
            g.players[1].hand = vec!["BT1-084".into()];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: 1,
                    hand_idx: 0,
                    target: 10,
                }),
            );
            for _ in 0..30 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let kind = e.decision().unwrap().kind.clone();
                let raw = if matches!(kind, DecisionKind::Optional { .. }) {
                    Answer::Optional(None)
                } else if matches!(kind.selection_kind(), DecisionKind::YesNo) {
                    Answer::Bool(false)
                } else {
                    crate::card_test_choices::first_complete_selection(&kind)
                };
                step = answer(&mut e, &r, raw);
            }
            assert_eq!(step, StepResult::Idle);
            // Decline Evade so this comparison isolates the printed immunity.
            assert_eq!(has(e.game(), 0, CARD.number), rested);
        }
        let mut g = board();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(1, &[CARD.number], true)];
        g.players[1].battle = vec![inst(10, &["ST1-03"], false)];
        g.players[1].hand = vec!["ST1-16".into()];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
        );
        assert!(!has(e.game(), 0, CARD.number));
    }
    #[test]
    fn inherited_actual_battle_deletion_trashes_security_and_security_battle_does_not() {
        let r = registry();
        for field in [true, false] {
            let mut g = board();
            g.players[0].battle = vec![inst(1, &[CARD.number, "ST1-11"], false)];
            if field {
                g.players[1].battle = vec![inst(10, &["ST1-03"], true)];
            }
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: if field {
                        crate::AttackTargetData::Digimon(10)
                    } else {
                        crate::AttackTargetData::Player
                    },
                },
            );
            assert_eq!(e.game().players[1].security.len(), 4);
            assert_eq!(
                e.game().players[1]
                    .trash
                    .iter()
                    .filter(|n| n.as_str() == "BT1-010")
                    .count(),
                1
            );
        }
    }
    #[test]
    fn insectoid_special_evolution_cost_three_is_legal() {
        let r = registry();
        let mut g = board();
        g.players[0].battle = vec![inst(1, &["ST4-08"], false)];
        g.players[0].hand = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        assert_eq!(e.game().memory, 7);
        assert!(has(e.game(), 0, CARD.number));
    }

    #[test]
    fn printed_evade_pays_an_actual_suspend_against_option_deletion() {
        let r = registry();
        let mut g = board();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(1, &[CARD.number], false)];
        g.players[1].battle = vec![inst(10, &["ST1-03"], false)];
        g.players[1].hand = vec!["ST1-16".into()];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
        );
        assert!(has(e.game(), 0, CARD.number));
        assert!(e.game().players[0].battle[0].suspended);
    }
}
