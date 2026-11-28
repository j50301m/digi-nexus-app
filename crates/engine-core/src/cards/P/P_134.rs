//! P-134 Shoemon (シューモン) — digimon; yellow; play 3.
//! Level: 3; DP: 1000; Form: Rookie; Attribute: Virus; Traits: パペット型/リベレイター.
//! Digivolve: [{"colors": ["yellow"], "cost": 0, "level": 2}].
//! [効果]: 【登場時】相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫（このデジモンがチェックする枚数-1）を与える。
//! [進化元効果]: 【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。
//! Inherited / Security: see quoted fields above.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_134::*;
fn on_play(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::SecurityAttack(-1),
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}
fn attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}
pub static CARD: CardDef = CardDef {
    number: "P-134",
    name: "シューモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    form: Form::Rookie,
    attribute: Attribute::Virus,
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::PUPPET, TypeTrait::LIBERATOR],
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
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
                "[On Play] 1 of your opponent's Digimon gains ＜Security A. -1＞ until the end of their turn.",
                "【登場時】相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫（このデジモンがチェックする枚数-1）を与える。",
                "【登場時】在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》（此數碼寶貝進行確認的張數-1）。",
                "【登场时】直到对方的回合结束为止，给予对方1只数码宝贝《安防攻击-1》（此数码宝贝判定的张数-1）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| attacking(ctx),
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

    #[test]
    fn reduced_security_checks_last_through_opponent_turn_then_expire() {
        let r = registry();
        let mut g = board();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![inst(10, &["ST1-05"], false)];
        let mut e = Engine::new(g, &r);
        act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        act(&mut e, &r, Action::Pass);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        assert_eq!(e.game().players[0].security.len(), 5);
        act(&mut e, &r, Action::Pass);
        act(&mut e, &r, Action::Pass);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        assert_eq!(e.game().players[0].security.len(), 4);
    }
    #[test]
    fn inherited_dp_deletion_is_actual_and_once_per_turn() {
        let r = registry();
        let mut g = board();
        g.players[0].battle = vec![inst(1, &[CARD.number, "ST1-05"], false)];
        g.players[1].battle = vec![inst(10, &["ST1-03"], false)];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        assert!(e.game().players[1].battle.is_empty());
        assert!(
            e.game().players[1]
                .trash
                .iter()
                .any(|card| card.number() == "ST1-03")
        );
    }

    #[test]
    fn inherited_second_actual_attack_does_not_repeat_the_dp_reduction() {
        let r = registry();
        let mut g = board();
        g.players[0].battle = vec![inst(1, &[CARD.number, "BT1-039"], false)];
        g.players[0].hand = vec!["BT1-010".into(); 6];
        g.players[1].battle = vec![inst(10, &["ST1-05"], false)];
        let mut e = Engine::new(g, &r);
        for _ in 0..2 {
            act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            assert_eq!(crate::effective_dp(e.game(), &r, 10), 3000);
        }
        assert_eq!(e.game().players[1].battle.len(), 1);
        assert!(e.game().players[0].hand.is_empty());
    }
}
