//! P-137 Flamedramon (フレイドラモン) — digimon; red/blue; play 5.
//! Level: 4; DP: 5000; Form: Armor Form; Attribute: Free; Traits: 竜人型.
//! Digivolve: [{"colors": ["red", "blue"], "cost": 3, "level": 3}].
//! [特殊進化]: 〔進化〕「ブイモン」:コスト2
//! [効果]: ≪アーマー解除≫≪突進≫
//! 【自分のターン】[ターンに1回]このデジモンのアタックの対象が変更されたとき、相手は相手のセキュリティを上から1枚手札に加える。
//! Inherited / Security: see quoted fields above.

use crate::cards::prelude::*;

fn switched(ctx: &Ctx) -> RunResult {
    let p = 1 - ctx.controller;
    let Some(top) = ctx.game.security_len(p).checked_sub(1) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Security,
        indices: vec![top],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-137",
    name: "フレイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    form: Form::Armor,
    attribute: Attribute::Free,
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::DRAGONKIN],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ブイモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::ArmorPurge, Property::Raid],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "main-keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Special Digivolution Condition] [Digivolve] [Veemon]",
                "[特殊進化]",
                "",
                "",
            )),
            text: PromptText::new(
                "[Special Digivolution Condition] [Digivolve] [Veemon]: Cost 2\n＜Armor Purge＞ ＜Raid＞",
                "[特殊進化] 〔進化〕「ブイモン」:コスト2\n≪アーマー解除≫≪突進≫",
                "〔進化〕「V仔獸」:消耗值2《解除裝甲》《突進》",
                "〔进化〕“V仔兽”：费用2\n《突进》《装甲解除》\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】［每回合1次］",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon's attack target is switched, your opponent adds the top card of their security stack to the hand.",
                "【自分のターン】[ターンに1回]このデジモンのアタックの対象が変更されたとき、相手は相手のセキュリティを上から1枚手札に加える。",
                "【我方回合】［每回合1次］此數碼寶貝的攻擊對象變更時，對方從對方安全區最上面將1張卡片加入手牌。",
                "【我方的回合】［每回合1次］当此数码宝贝的攻击对象被变更时，对方将其安防区最上方的1张卡牌加入手牌。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::TargetSwitched,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(|ctx| {
                ctx.self_iid.as_ref().is_some_and(
                    |me| matches!(&ctx.event,Event::TargetSwitched{attacker} if attacker==me),
                )
            })),
            run: |ctx| switched(ctx),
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
    fn raid_switch_adds_security_once_while_initial_declaration_does_not() {
        let r = registry();
        for switched in [true, false] {
            let mut g = board();
            g.players[0].battle = vec![inst(1, &["ST9-02", CARD.number], false)];
            g.players[1].battle = vec![inst(10, &["ST1-05"], !switched)];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: if switched {
                        crate::AttackTargetData::Player
                    } else {
                        crate::AttackTargetData::Digimon(10)
                    },
                },
            );
            assert_eq!(e.game().players[1].hand.len(), usize::from(switched));
            assert_eq!(
                e.game().players[1].security.len(),
                5 - usize::from(switched)
            );
        }
    }
    #[test]
    fn armor_purge_survives_actual_lost_battle_as_veemon() {
        let r = registry();
        let mut g = board();
        g.players[0].battle = vec![inst(1, &["ST9-02", CARD.number], false)];
        g.players[1].battle = vec![inst(10, &["ST1-11"], true)];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
        );
        assert!(has(e.game(), 0, "ST9-02"));
        assert!(
            e.game().players[0]
                .trash
                .iter()
                .any(|card| card.number() == CARD.number)
        );
    }
    #[test]
    fn exact_veemon_evolution_uses_two_not_other_veemon_named_cards() {
        let r = registry();
        let mut g = board();
        g.players[0].battle = vec![inst(1, &["ST9-02"], false)];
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
        assert_eq!(e.game().memory, 8);
        assert!(has(e.game(), 0, CARD.number));
    }
}
