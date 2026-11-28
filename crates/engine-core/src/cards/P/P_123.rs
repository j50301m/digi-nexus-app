//! P-123 Ukkomon (ウッコモン) — digimon; white; play 3.
//! Level: 3; DP: 2000; Form: Rookie; Attribute: Free; Traits: 古代妖精型.
//! Digivolve: [{"colors": [], "cost": 0, "level": 2}].
//! [効果]: 【自分のターン】[ターンに1回]自分のデジモンが育成エリアからバトルエリアに移動したとき、自分の育成エリアに孵化できる。その後、メモリー+1。
//! Inherited / Security: none.
//! Q&A: Q4236, Q4237, Q4238, Q4239.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_123::*;

fn moves(ctx: &Ctx) -> RunResult {
    let Event::MovedToBattle { owner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if owner != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let mut ops = Vec::new();
    if ctx.game.breeding(p).next().is_none()
        && ctx.game.egg_deck_len(p) > 0
        && ctx.pick_yesno_prompt(&HATCH)?
    {
        ops.push(Op::HatchDigiEgg { player: p });
    }
    // Q4236: the memory gain does not require hatching.
    ops.push(Op::GainMemory {
        player: p,
        delta: 1,
    });
    Ok(Outcome::Sequence(ops))
}
static MOVES: EffectBox = EffectBox {
    turn: TurnScope::YourTurn,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: Some(EffectCondition::AtTrigger(
        |ctx| matches!(ctx.event,Event::MovedToBattle{owner,..} if owner==ctx.controller),
    )),
    run: |ctx| moves(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "P-123",
    name: "ウッコモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    form: Form::Rookie,
    attribute: Attribute::Free,
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::ANCIENT_FAIRY],
    digivolve: &[DigivolveReq {
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When one of your Digimon moves from the breeding area to the battle area, you may hatch in your breeding area. Then, gain 1 memory.",
            "【自分のターン】[ターンに1回]自分のデジモンが育成エリアからバトルエリアに移動したとき、自分の育成エリアに孵化できる。その後、メモリー+1。",
            "【我方回合】［每回合1次］我方數碼寶貝從育成區移動到戰鬥區時，我方育成區可以進行孵化。之後，記憶體+1。",
            "【我方的回合】[每回合1次]当我方的数码宝贝从养成区移动到战斗区时，可以在我方的养成区中孵化。此后，内存值+1。",
        ),
    }],
    effects: &[
        MOVES.at(When::WhenDigimonMovesToBattle),
        MOVES.at(When::WhenMoving),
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
    fn own_move_hatches_or_declines_with_the_same_memory_and_shared_opt() {
        let r = registry();
        for self_move in [true, false] {
            for hatch in [true, false] {
                let mut g = board();
                g.memory = 5;
                g.phase = Phase::Breeding;
                g.players[0].breeding = vec![inst(
                    1,
                    &[if self_move { CARD.number } else { "ST1-03" }],
                    false,
                )];
                if !self_move {
                    g.players[0].battle = vec![inst(2, &[CARD.number], false)];
                }
                g.players[0].egg_deck = vec!["ST1-01".into()];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::AdvancePhase));
                assert_eq!(step, StepResult::AwaitDecision);
                let step = answer(&mut e, &r, Answer::Number(1));
                assert_eq!(step, StepResult::AwaitDecision);
                assert!(
                    matches!(
                        e.decision().unwrap().kind.selection_kind(),
                        DecisionKind::YesNo
                    ),
                    "answer the actual hatch question: {:?}",
                    e.decision()
                );
                let step = answer(&mut e, &r, Answer::Bool(hatch));
                finish(&mut e, &r, step);
                assert_eq!(e.game().memory, 6);
                assert_eq!(e.game().players[0].breeding.len(), usize::from(hatch));
                assert_eq!(e.game().phase, Phase::Main);
            }
        }
    }
    #[test]
    fn no_egg_still_gains_memory_and_opponent_move_does_not() {
        let r = registry();
        for turn in [0, 1] {
            let mut g = board();
            g.phase = Phase::Breeding;
            g.turn = turn;
            g.memory = if turn == 0 { 5 } else { -5 };
            g.players[turn].breeding = vec![inst(1, &["ST1-03"], false)];
            g.players[0].battle = vec![inst(2, &[CARD.number], false)];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::AdvancePhase));
            assert_eq!(step, StepResult::AwaitDecision);
            let step = answer(&mut e, &r, Answer::Number(1));
            finish(&mut e, &r, step);
            assert_eq!(e.game().memory, if turn == 0 { 6 } else { -5 });
        }
    }

    #[test]
    fn subsequent_same_turn_move_does_not_repeat_the_existing_ukkomon_box() {
        let r = registry();
        let mut g = board();
        g.memory = 5;
        g.phase = Phase::Breeding;
        g.players[0].battle = vec![inst(2, &[CARD.number], false)];
        g.players[0].breeding = vec![inst(1, &["ST1-03"], false)];
        g.players[0].egg_deck = vec!["ST1-01".into()];
        g.players[0].hand = vec![CARD.number.into(), "P-130".into()];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::AdvancePhase));
        assert_eq!(step, StepResult::AwaitDecision);
        let step = answer(&mut e, &r, Answer::Number(1));
        finish(&mut e, &r, step);
        assert_eq!(e.game().memory, 6);
        let egg = e.game().players[0].breeding[0].iid;
        act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: egg,
            },
        );
        act(&mut e, &r, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(e.game().memory, 5);
        assert_eq!(
            e.game().players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().is_some_and(|n| n == CARD.number))
                .count(),
            2
        );
    }
}
