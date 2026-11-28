//! P-101 Raremon（レアモン） — black, purple Digimon, Lv.4, DP 4000, play cost 4.
//! Champion / Virus / アンデッド型.
//! Digivolve: black/purple Lv.3, cost 3.
//! Effect: ⟨Rule⟩ Trait: Also treated as having the [Cyborg] type.[On Play][When Digivolving] By trashing 1 card in your hand, ＜Draw 2＞.
//! 〈ルール〉特徴:タイプ「サイボーグ型」を持つ。【登場時】【進化時】自分の手札を1枚破棄することで、≪2ドロー≫。
//! Inherited: [When Attacking] By trashing 1 card in your hand, delete 1 of your opponent's level 3 Digimon.
//! 【アタック時】自分の手札を1枚破棄することで、Lv.3の相手のデジモン1体を消滅させる。
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_101::*;

static DRAW_STAGES: EffectStage = EffectStage::By(trash_one_in_hand_draw_two(
    |_, _| true,
    &DRAW_GATE,
    &TRASH_PICK,
));
static DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DELETE_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(iid) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().min_level(3).max_level(3),
            false,
            &DELETE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-101",
    name: "レアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    form: Form::Champion,
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::UNDEAD],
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
    ],
    rule_traits: &["サイボーグ型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] By trashing 1 card in your hand, ＜Draw 2＞.",
                "【登場時】【進化時】自分の手札を1枚破棄することで、≪2ドロー≫。",
                "【登場時】【進化時】廢除我方手牌1張，並《2抽》。",
                "【登场时】【进化时】可丢弃我方的1张手牌，并《抽2张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By trashing 1 card in your hand, delete 1 of your opponent's level 3 Digimon.",
                "【アタック時】自分の手札を1枚破棄することで、Lv.3の相手のデジモン1体を消滅させる。",
                "【攻擊時】廢除我方手牌1張，並消滅對方1隻Lv.3的數碼寶貝。",
                "【攻击时】可丢弃我方的1张手牌，并消灭对方1只Lv.3的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlayOrDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DRAW_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &DELETE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_p_079::{act, answer, board, finish, idle_restore, inst, registry};
    #[test]
    fn on_play_and_when_digivolving_trash_one_then_draw_two() {
        let r = registry();
        for evolve in [false, true] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into(), "ST1-03".into()];
            if evolve {
                g.players[0].battle.push(inst(1, &["ST6-03"]));
            }
            let mut e = Engine::new(g, &r);
            let action = if evolve {
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }
            } else {
                Action::PlayFromHand { player: 0, idx: 0 }
            };
            let result = act(&mut e, &r, action);
            finish(&mut e, &r, result);
            assert_eq!(
                e.committed().players[0].hand.len(),
                if evolve { 3 } else { 2 }
            );
            assert_eq!(e.committed().players[0].trash.as_slice(), &["ST1-03"]);
            assert_eq!(
                e.committed().players[0].deck.len(),
                if evolve { 13 } else { 14 }
            );
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn empty_hand_cannot_pay_and_declining_does_not_draw() {
        let r = registry();
        for decline in [false, true] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            if decline {
                g.players[0].hand.push("ST1-03".into());
            }
            let mut e = Engine::new(g, &r);
            let result = act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
            let result = if decline {
                answer(&mut e, &r, Answer::Optional(None))
            } else {
                result
            };
            finish(&mut e, &r, result);
            assert_eq!(e.committed().players[0].hand.len(), usize::from(decline));
            assert!(e.committed().players[0].trash.is_empty());
            assert_eq!(e.committed().players[0].deck.len(), 16);
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn inherited_trash_cost_deletes_level_three_but_not_level_four() {
        let r = registry();
        for pay in [true, false] {
            let mut g = board();
            g.players[0].battle.push(inst(1, &[CARD.number, "ST1-11"]));
            if pay {
                g.players[0].hand = vec!["ST1-03".into()];
            }
            g.players[1]
                .battle
                .extend([inst(10, &["ST1-03"]), inst(11, &["ST1-05"])]);
            let mut e = Engine::new(g, &r);
            let result = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish(&mut e, &r, result);
            assert_eq!(
                e.committed().players[1].battle.iter().any(|i| i.iid == 10),
                !pay
            );
            assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 11));
            assert_eq!(e.committed().players[0].trash.len(), usize::from(pay));
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn rule_cyborg_trait_applies_in_breeding_and_admits_trait_evolution() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec!["BT20-052".into()];
        g.players[0].breeding = vec![inst(1, &[CARD.number])];
        let mut e = Engine::new(g, &r);
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&action)
        );
        let result = act(&mut e, &r, action);
        finish(&mut e, &r, result);
        assert_eq!(e.committed().memory, 7);
        assert_eq!(
            e.committed().players[0]
                .breeding
                .first()
                .unwrap()
                .stack_top()
                .map(String::as_str),
            Some("BT20-052")
        );
        idle_restore(&e, &r);
        let mut negative = board();
        negative.players[0].hand = vec!["BT20-052".into()];
        negative.players[0].breeding = vec![inst(1, &["BT6-074"])];
        assert!(
            !crate::legal_actions(&negative, &r)
                .unwrap()
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                })
        );
    }
    static COLOR_CONTROL: CardDef = CardDef {
        number: "T-P101-COLOR-CONTROL",
        name: "Color control fixture",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                    Ok(Outcome::Sequence(vec![Op::OverrideCardInfo {
                        targets: vec![ctx.game.test_reference(1)],
                        name: None,
                        colors: vec![Color::Blue],
                        base_dp: None,
                        duration: Duration::ThisTurn,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn ordinary_color_requirements_are_or_and_read_current_colors() {
        let r = registry();
        for source in ["ST5-03", "ST6-03"] {
            let mut g = board();
            g.players[0].battle.push(inst(1, &[source]));
            g.players[0].hand = vec![CARD.number.into()];
            let mut e = Engine::new(g, &r);
            let result = act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
            );

            finish(&mut e, &r, result);
            assert_eq!(e.committed().memory, 7);
            assert_eq!(
                e.committed().players[0]
                    .battle
                    .first()
                    .unwrap()
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            idle_restore(&e, &r);
        }
        let mut g = board();
        g.players[0].battle.push(inst(1, &["ST2-03"]));
        g.players[0].hand = vec![CARD.number.into()];
        let e = Engine::new(g, &r);
        assert!(
            !crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                })
        );
        let mut cards = crate::cards::all_cards();
        cards.push(&COLOR_CONTROL);
        let r = Registry::new(cards);
        let mut g = board();
        g.players[0]
            .battle
            .extend([inst(1, &["ST5-03"]), inst(2, &[COLOR_CONTROL.number])]);
        g.players[0].hand = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        let evolution = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&evolution)
        );
        let result = act(&mut e, &r, Action::ActivateMain { iid: 2 });
        finish(&mut e, &r, result);
        assert_eq!(
            crate::effective_colors(e.committed(), &r, 1),
            vec![Color::Blue]
        );
        assert!(
            !crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&evolution)
        );
        idle_restore(&e, &r);
    }
}
