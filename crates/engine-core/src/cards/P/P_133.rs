//! P-133 Shoto Kazama (風真照人) — tamer; green; play 3.
//! Level: None; DP: None; Form: None; Attribute: None; Traits: リベレイター.
//! Digivolve: [].
//! [効果]: 【登場時】自分の手札から、「プテロモン」1枚をコストを支払わずに登場できる。
//! 【自分のターン】[ターンに1回]自分のデジモンが特徴に「鳥」を含むデジモンに進化したとき、このテイマーをレストさせることで、メモリー+1。
//! [セキュリティ効果]: 【セキュリティ】このカードをコストを支払わずに登場させる。
//! Inherited / Security: see quoted fields above.

use crate::card_query::catalog::p_133 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_133::*;

fn evolving(ctx: &Ctx) -> bool {
    let Event::Digivolved { iid, .. } = ctx.event.clone() else {
        return false;
    };
    ctx.game
        .live_top(ctx.registry, &iid)
        .is_some_and(|card| card.is_digimon() && query::EVOLVED_TRAIT.matches(&card))
}
static MEMORY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SUSPEND),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-133",
    name: "風真照人",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::LIBERATOR],
    effect_texts: &[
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
                "[On Play] You may play 1 [Pteromon] from your hand without paying the cost.",
                "【登場時】自分の手札から、「プテロモン」1枚をコストを支払わずに登場できる。",
                "【登場時】從我方手牌中，1張「翼角獸」不需耗費消耗值即可登場。",
                "【登场时】可以从我方的手牌中，不支付费用登场1张“飞翼兽”。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When one of your Digimon digivolves into a Digimon with [Avian] or [Bird] in one of its traits, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】[ターンに1回]自分のデジモンが特徴に「鳥」を含むデジモンに進化したとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】［每回合1次］我方數碼寶貝進化成含有「鳥」特徵的數碼寶貝時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】[每回合1次]当我方数码宝贝进化成特征中包含“鸟”的数码宝贝时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    play_one_card_from_zones_gated(
                        ctx,
                        &[Zone::Hand],
                        |d| d.is_digimon_card() && query::ROOKIE.matches(&d),
                        &PLAY,
                    )
                },
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(evolving)),
                stages: &MEMORY,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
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
    fn on_play_free_play_and_decline_preserve_memory() {
        let r = registry();
        for decline in [false, true] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into(), "P-131".into()];
            let mut e = Engine::new(g, &r);
            let mut step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
            if decline {
                assert_eq!(step, StepResult::AwaitDecision);
                step = answer(&mut e, &r, Answer::Optional(None));
            }
            finish(&mut e, &r, step);
            assert_eq!(has(e.game(), 0, "P-131"), !decline);
            assert_eq!(e.game().memory, 7);
        }
    }
    #[test]
    fn real_qualified_evolution_pays_suspend_and_unqualified_or_rested_does_not() {
        let r = registry();
        for state in [0, 1, 2] {
            let mut g = board();
            g.players[0].battle = vec![
                inst(1, &["P-131"], false),
                inst(2, &[CARD.number], state == 1),
            ];
            g.players[0].hand = vec![if state == 2 {
                "ST4-08".into()
            } else {
                "ST18-07".into()
            }];
            let mut e = Engine::new(g, &r);
            let cost = crate::cards::all_cards()
                .into_iter()
                .find(|c| c.number == if state == 2 { "ST4-08" } else { "ST18-07" })
                .unwrap()
                .digivolve[0]
                .cost;
            act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
            );
            assert_eq!(e.game().memory, 10 - cost + i32::from(state == 0));
            assert_eq!(e.game().players[0].battle[1].suspended, state != 2);
        }
    }
    #[test]
    fn real_security_check_plays_tamer_and_the_optional_rookie() {
        let r = registry();
        let mut g = board();
        g.turn = 1;
        g.memory = -10;
        g.players[1].battle = vec![inst(10, &["ST1-03"], false)];
        g.players[0].security = vec![CARD.number.into()];
        g.players[0].hand = vec!["P-131".into()];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        assert!(has(e.game(), 0, CARD.number));
        assert!(has(e.game(), 0, "P-131"));
    }
}
