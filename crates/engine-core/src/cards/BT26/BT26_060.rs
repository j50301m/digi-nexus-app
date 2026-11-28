//! BT26-060 クロノモン：デストロイモード — Black/Red Digimon / Lv.7 / DP16000 / play16.
//! 究極体 / ウィルス種 / 神人型・タイタン族・イリアス・TS.
//! Digivolve: Black/Red Lv.6: cost6. 〔進化〕「クロノモン」の記述があるLv.6/「巨神兵器」:コスト5
//! ≪Sアタック+1≫≪再起動≫≪ブロッカー≫≪継承《名称に「クロノモン」を含むLv.6》≫（このデジモンの進化元の指定のカードのうち最も上にある1枚の≪継承≫以外の効果全てを得る）
//! 【登場時】【進化時】相手のデジモン3体に重ねられているカードを上から5枚デッキの上に戻す。
//! 【お互いのターン】[ターン1回]デッキが自分の効果で増えたとき、相手のデジモン1体を消滅できる。
//! Inherited/security: none. Q7079–7083: each stack keeps at least one card; controller orders returns.

use crate::card_query::catalog::bt26_060::CHRONOMON;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_060::{DELETE_GATE, DELETE_PICK, RETURN_PICK};

static RETURN: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| {
        Ok(Outcome::Sequence(
            Simultaneous::MoveStackTops {
                targets: ctx.pick_from_iids_prompt(
                    ctx.all_digimons(Filter::opponent_digimon()),
                    3,
                    3,
                    &RETURN_PICK,
                )?,
                count: 5,
                destination: StackTopDestination::Deck { top: true },
            }
            .into_ops(),
        ))
    },
};

pub static CARD: CardDef = CardDef {
    number: "BT26-060",
    name: "クロノモン：デストロイモード",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    form: Form::Mega,
    attribute: Attribute::Virus,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            in_text: Some(TextToken::Chronomon),
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("巨神兵器"),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[
        Property::SecurityAttack(1),
        Property::Reboot,
        Property::Blocker,
        Property::Succession {
            name: &CHRONOMON,
            level: Some(6),
        },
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
                "[On Play] [When Digivolving] Return the top 5 stacked cards of 3 of your opponent's Digimon to the top of the deck.",
                "【登場時】【進化時】相手のデジモン3体に重ねられているカードを上から5枚デッキの上に戻す。",
                "【登場時】【進化時】將5張疊放在對方3隻數碼寶貝最上面的卡片放回卡組上面。",
                "【登场时】【进化时】将重叠在对方3只数码宝贝最上方的5张卡牌放回到其卡组最上方。\n",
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
                "[All Turns] [Once Per Turn] When your effects add to decks, you may delete 1 of your opponent's Digimon.",
                "【お互いのターン】[ターン1回]デッキが自分の効果で増えたとき、相手のデジモン1体を消滅できる。",
                "【雙方回合】［每回合1次］卡組卡片因我方效果增加時，可以消滅對方1隻數碼寶貝。",
                "【双方的回合】[每回合1次]当双方卡组中的卡牌因我方效果增加时，可以消灭对方的1只数码宝贝。",
            ),
        },
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
            ],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Security A. +1＞ ＜Reboot＞ ＜Blocker＞ ",
                "≪Sアタック+1≫≪再起動≫≪ブロッカー≫",
                "《S攻擊+1》《再起動》《格擋》",
                "《安防攻击+1》《重启》《阻挡者》",
            ),
        },
    ],
    effects: &[
        Effect::new(When::OnPlay, RETURN),
        Effect::new(When::WhenDigivolving, RETURN),
        Effect::new(
            When::DeckIncreased,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.event
                        .placements()
                        .iter()
                        .any(|p| p.increases_deck_by(ctx.controller))
                })),
                run: |ctx| {
                    if !ctx.activation_gate(&DELETE_GATE)? {
                        return Ok(Outcome::Nothing);
                    }
                    Ok(Outcome::Sequence(
                        ctx.pick_from_iids_prompt(
                            ctx.all_digimons(Filter::opponent_digimon()),
                            1,
                            1,
                            &DELETE_PICK,
                        )?
                        .into_iter()
                        .map(|iid| Op::Delete { iid })
                        .collect(),
                    ))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    static BASE: CardDef = CardDef {
        number: "T554060-B",
        name: "クロノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        ..CardDef::EMPTY
    };
    static DIGIMON: CardDef = CardDef {
        number: "T554060-D",
        name: "target",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    fn board() -> (Game, Registry) {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle = vec![Instance::new(1, vec![BASE.number.into()])];
        for p in &mut g.players {
            p.deck = vec![DIGIMON.number.into(); 8];
            p.security = vec![SecCard::down(DIGIMON.number.into()); 3];
        }
        g.players[1].battle = [7, 4, 1]
            .iter()
            .enumerate()
            .map(|(i, n)| Instance::new(i as crate::Iid + 10, vec![DIGIMON.number.into(); *n]))
            .collect();
        (g, Registry::new(vec![&CARD, &BASE, &DIGIMON]))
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
    fn each_target_returns_up_to_five_then_deck_increase_can_delete() {
        for evolve in [true, false] {
            for skip in [true, false] {
                let (g, r) = board();
                let mut e = Engine::new(g, &r);
                let step = e.act(if evolve {
                    Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1,
                    }
                } else {
                    Action::PlayFromHand { player: 0, idx: 0 }
                });
                finish(&mut e, step, skip);
                assert_eq!(
                    e.committed().players[1].deck.len(),
                    if evolve { 16 } else { 15 }
                );
                assert_eq!(
                    e.committed().players[1].battle.len(),
                    if skip { 3 } else { 2 }
                );
                assert_eq!(
                    e.committed().players[1].trash.len(),
                    if skip { 0 } else { 2 }
                );
                if skip {
                    assert_eq!(
                        e.committed().players[1]
                            .battle
                            .iter()
                            .map(|i| i.stack().len())
                            .collect::<Vec<_>>(),
                        vec![2, 1, 1]
                    );
                }
            }
        }
    }
    #[test]
    fn ordering_pause_roundtrips_with_identical_state_and_events() {
        let (g, r) = board();
        let mut e = Engine::new(g, &r);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        for _ in 0..4 {
            let kind = &e.decision().unwrap().kind;
            if matches!(kind.selection_kind(), DecisionKind::OrderCards { .. }) {
                break;
            }
            let answer = crate::card_test_choices::first_complete_selection(kind);
            assert_eq!(e.answer_choice(answer), StepResult::AwaitDecision);
        }
        assert!(matches!(
            e.decision().unwrap().kind.selection_kind(),
            DecisionKind::OrderCards { .. }
        ));
        let snapshot = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&snapshot).unwrap(), &r);
        assert_eq!(e.decision(), restored.decision());
        finish(&mut e, StepResult::AwaitDecision, false);
        finish(&mut restored, StepResult::AwaitDecision, false);
        assert_eq!(
            serde_json::to_value(e.committed()).unwrap(),
            serde_json::to_value(restored.committed()).unwrap()
        );
        assert_eq!(e.events(), restored.events());
    }
    #[test]
    fn lone_cards_do_not_increase_deck_or_offer_deletion() {
        let (mut g, r) = board();
        for i in &mut g.players[1].battle {
            i.stack_mut().truncate(1);
        }
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        finish(&mut e, step, false);
        assert_eq!(e.committed().players[1].deck.len(), 8);
        assert_eq!(e.committed().players[1].battle.len(), 3);
    }
}
