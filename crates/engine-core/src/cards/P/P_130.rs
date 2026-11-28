//! P-130 Lui Ohwada (大和田ルイ) — tamer; white; play 3.
//! Level: None; DP: None; Form: None; Attribute: None; Traits: .
//! Digivolve: [].
//! [効果]: 【登場時】育成エリアのLv.3以上の自分のデジモン1体をバトルエリアに移動できる。
//! 【自分のターン】自分のデジモンが育成エリアからバトルエリアに移動したとき、このテイマーをレストさせることで、メモリー+1。
//! [セキュリティ効果]: 【セキュリティ】このカードをコストを支払わずに登場させる。
//! Inherited / Security: see quoted fields above.
//! Q&A: Q4242, Q4243.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_130::*;

fn on_play(ctx: &ActivationCtx) -> RunResult {
    let candidates = ctx
        .game
        .breeding(ctx.controller)
        .filter(|i| {
            ctx.game
                .live_field_top(ctx.registry, &i.iid())
                .is_some_and(|card| card.effective_level().matches(|level| level >= 3))
        })
        .map(|i| i.iid())
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&MOVE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(candidates, 1, 1, &MOVE)?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveBreedingInstanceToBattle {
            iid,
        }]))
    })
    .map(|outcome| outcome.unwrap_or(Outcome::Nothing))
}
static ON_MOVE: EffectStage = EffectStage::By(CostClause {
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
    number: "P-130",
    name: "大和田ルイ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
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
                "[On Play] You may move 1 of your level 3 or higher Digimon from the breeding area to the battle area.",
                "【登場時】育成エリアのLv.3以上の自分のデジモン1体をバトルエリアに移動できる。",
                "【登場時】我方1隻育成區Lv.3以上的數碼寶貝可以移動到戰鬥區。",
                "【登场时】可以将我方养成区中1只Lv.3或更高等级的数码宝贝移动到战斗区。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon moves from the breeding area to the battle area, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】自分のデジモンが育成エリアからバトルエリアに移動したとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】我方數碼寶貝從育成區移動到戰鬥區時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方的数码宝贝从养成区移动到战斗区时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenDigimonMovesToBattle,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(ctx.event,Event::MovedToBattle{owner,..} if owner==ctx.controller),
                )),
                stages: &ON_MOVE,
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
    fn on_play_moves_a_real_breeding_digimon_and_pays_for_memory() {
        let r = registry();
        let mut g = board();
        g.players[0].breeding = vec![inst(1, &["ST1-03"], false)];
        g.players[0].hand = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        assert!(e.game().players[0].breeding.is_empty());
        assert!(has(e.game(), 0, "ST1-03"));
        assert_eq!(e.game().memory, 8);
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().is_some_and(|n| n == CARD.number))
                .unwrap()
                .suspended
        );
    }
    #[test]
    fn absent_level_cannot_move_and_rested_tamer_cannot_pay() {
        let r = registry();
        assert!(!crate::cards::card_ex2_007::CARD.level.exists());
        let mut g = board();
        g.players[0].breeding = vec![inst(1, &["EX2-007"], false)];
        g.players[0].hand = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(e.game().players[0].breeding.len(), 1);
        assert_eq!(e.game().memory, 7);
        let mut g = board();
        g.phase = Phase::Breeding;
        g.players[0].breeding = vec![inst(1, &["ST1-03"], false)];
        g.players[0].battle = vec![inst(2, &[CARD.number], true)];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::AdvancePhase));
        assert_eq!(step, StepResult::AwaitDecision);
        let step = answer(&mut e, &r, Answer::Number(1));
        finish(&mut e, &r, step);
        assert_eq!(e.game().memory, 10);
    }
    #[test]
    fn security_check_plays_rui_then_moves_the_breeding_card() {
        let r = registry();
        let mut g = board();
        g.turn = 1;
        g.memory = -10;
        g.players[0].breeding = vec![inst(1, &["ST1-03"], false)];
        g.players[0].security = vec![CARD.number.into()];
        g.players[1].battle = vec![inst(10, &["ST1-03"], false)];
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
        assert!(has(e.game(), 0, "ST1-03"));
        assert_eq!(e.game().memory, -10);
    }

    #[test]
    fn optional_move_can_be_declined_and_opposing_breeding_is_not_a_candidate() {
        let r = registry();
        for own in [true, false] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[1].breeding = vec![inst(10, &["ST1-03"], false)];
            if own {
                g.players[0].breeding = vec![inst(1, &["ST1-03"], false)];
            }
            let mut e = Engine::new(g, &r);
            let mut step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
            if own {
                assert_eq!(step, StepResult::AwaitDecision);
                assert!(
                    matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }),
                    "decline the actual optional move: {:?}",
                    e.decision()
                );
                step = answer(&mut e, &r, Answer::Optional(None));
            }
            finish(&mut e, &r, step);
            assert_eq!(e.game().players[0].breeding.len(), usize::from(own));
            assert_eq!(e.game().players[1].breeding.len(), 1);
            assert!(!has(e.game(), 0, "ST1-03"));
            assert!(!has(e.game(), 1, "ST1-03"));
            assert_eq!(e.game().memory, 7);
        }
    }
    #[test]
    fn own_move_that_immediately_rule_deletes_still_pays_for_memory() {
        let r = registry();
        let mut g = board();
        g.memory = 5;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].breeding = vec![inst(1, &["ST1-03"], true)];
        g.players[1].battle = vec![inst(10, &["BT9-109", "BT16-101"], false)];
        let mut e = Engine::new(g, &r);
        act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        assert!(e.game().players[0].breeding.is_empty());
        assert!(!has(e.game(), 0, "ST1-03"));
        assert!(
            e.game().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "ST1-03")
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().is_some_and(|n| n == CARD.number))
                .unwrap()
                .suspended
        );
        // Rui gains 1; Rapidmon X Antibody gains 2 for the actual DP-zero deletion.
        assert_eq!(e.game().memory, 1);
    }
}
