//! P-131 Pteromon (プテロモン) — digimon; green; play 3.
//! Level: 3; DP: 1000; Form: Rookie; Attribute: Data; Traits: 鳥竜型/リベレイター.
//! Digivolve: [{"colors": ["green"], "cost": 0, "level": 2}].
//! [効果]: 【登場時】相手のデジモン1体をレストさせる。
//! [進化元効果]: 【自分のターン】このデジモンをDP+2000。
//! Inherited / Security: see quoted fields above.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_131::*;
fn on_play(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)? {
            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}
pub static CARD: CardDef = CardDef {
    number: "P-131",
    name: "プテロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    form: Form::Rookie,
    attribute: Attribute::Data,
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::BIRD_DRAGON, TypeTrait::LIBERATOR],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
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
                "[On Play] Suspend 1 of your opponent's Digimon.",
                "【登場時】相手のデジモン1体をレストさせる。",
                "【登場時】使對方1隻數碼寶貝休息。",
                "【登场时】将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] This Digimon gets +2000 DP.",
                "【自分のターン】このデジモンをDP+2000。",
                "【我方回合】此數碼寶貝的DP值+2000。",
                "【我方的回合】此数码宝贝的DP+2000。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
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
    fn suspend_selection_retains_already_rested_targets_and_only_acts_on_opponents() {
        let r = registry();
        for rested in [false, true] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle = vec![inst(2, &["ST1-03"], false)];
            g.players[1].battle = vec![inst(10, &["ST1-03"], rested)];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
            assert_eq!(step, StepResult::AwaitDecision);
            finish(&mut e, &r, step);
            assert!(e.game().players[1].battle[0].suspended);
            assert!(!e.game().players[0].battle[0].suspended);
        }
    }
    #[test]
    fn inherited_dp_affects_actual_battle_and_is_off_on_opponent_turn() {
        let r = registry();
        let mut g = board();
        g.players[0].battle = vec![inst(1, &[CARD.number, "ST1-05"], false)];
        g.players[1].battle = vec![inst(10, &["ST1-05"], true)];
        assert_eq!(crate::effective_dp(&g, &r, 1), 7000);
        g.turn = 1;
        assert_eq!(crate::effective_dp(&g, &r, 1), 5000);
        g.turn = 0;
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
        );
        assert!(has(e.game(), 0, "ST1-05"));
        assert!(e.game().players[1].battle.is_empty());
    }
}
