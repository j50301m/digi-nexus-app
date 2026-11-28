//! P-044 HerculesKabuterimon（ヘラクルカブテリモン） — Digimon, green, Lv.6, DP 11000, play 11.
//! Mega / Vaccine / 昆虫型.
//! Digivolve: green Lv.5: Cost 3.
//! Effect: 【進化時】相手のデジモン1体か、DP5000以下の相手のデジモン2体をレストさせる。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_044::*;
fn suspend(ctx: &Ctx) -> RunResult {
    let all = ctx.all_digimons(Filter::opponent_digimon());
    let low = ctx.all_digimons(Filter::opponent_digimon().max_dp(5000));
    let mut pairs: Vec<_> = all.into_iter().map(|i| (i, None)).collect();
    for first in &low {
        for second in &low {
            if first != second {
                pairs.push((first.clone(), Some(second.clone())));
            }
        }
    }
    let Some((first, second)) = ctx.pick_field_pairs_prompt(&pairs, &SUSPEND, &SUSPEND_SECOND)?
    else {
        return Ok(Outcome::Nothing);
    };
    let mut targets = vec![first];
    targets.extend(second);
    Ok(Outcome::Sequence(
        Simultaneous::Suspend { targets }.into_ops(),
    ))
}
pub static CARD: CardDef = CardDef {
    number: "P-044",
    name: "ヘラクルカブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[TypeTrait::INSECTOID],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Suspend 1 of your opponent's Digimon, or 2 of your opponent's Digimon with 5000 DP or less.",
            "【進化時】相手のデジモン1体か、DP5000以下の相手のデジモン2体をレストさせる。",
            "【進化時】使對方1隻數碼寶貝，或對方2隻DP值5000以下的數碼寶貝休息。",
            "【进化时】将对方1只数码宝贝或2只DP不高于5000的数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| suspend(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    // Artificial support cards isolate the authored effect while public actions execute normally.
    static FILL: CardDef = CardDef {
        number: "T-P-LATE-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-P-LATE-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST]);
        Registry::new(cards)
    }
    fn inst(iid: u32, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|s| s.to_string()).collect())
    }
    fn game() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), r);
        let result = e.resume(a.clone());
        assert_eq!(restored.resume(a), result);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(restored.events()).unwrap()
        );
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.committed(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(restored.committed(), seat, r).unwrap())
                    .unwrap()
            );
        }
        *e = restored;
        result
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut step: StepResult) {
        for _ in 0..40 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let a = if matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::ChooseMode { .. } => Answer::Number(0),
                    DecisionKind::ChooseCards { min, .. } => {
                        Answer::Indices((0..usize::from(*min)).collect())
                    }
                    DecisionKind::ChooseDigimon { options, min, .. } => {
                        Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                    }
                    DecisionKind::ChooseGrouped { .. } => Answer::Indices(vec![0]),
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                    DecisionKind::YesNo => Answer::Bool(false),
                    DecisionKind::Confirm => Answer::Bool(true),
                    other => panic!("unexpected {other:?}"),
                }
            };
            step = answer(e, r, a);
        }
        panic!("did not finish: {:?}", e.decision());
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action) {
        assert!(crate::legal_actions(e.committed(), r).unwrap().contains(&a));
        let s = e.act(a);
        finish(e, r, s);
    }

    #[test]
    fn one_any_target_or_two_low_targets_are_valid_complete_alternatives() {
        let r = registry();
        for two in [false, true] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle = vec![inst(1, &[HOST.number])];
            g.players[1].battle = vec![
                inst(10, &["ST1-05"]),
                inst(11, &["ST1-05"]),
                inst(12, &[HOST.number]),
            ];
            let mut e = Engine::new(g, &r);
            let a = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(
                crate::legal_actions(e.committed(), &r)
                    .unwrap()
                    .contains(&a)
            );
            assert_eq!(e.act(a), StepResult::AwaitDecision);
            assert!(matches!(
                e.decision().unwrap().kind.selection_kind(),
                DecisionKind::ChooseGrouped { .. }
            ));
            let s = answer(
                &mut e,
                &r,
                Answer::Indices(if two { vec![0, 3] } else { vec![2] }),
            );
            finish(&mut e, &r, s);
            assert_eq!(
                e.committed().players[1]
                    .battle
                    .iter()
                    .filter(|i| i.suspended)
                    .count(),
                if two { 2 } else { 1 }
            );
        }
    }

    #[test]
    fn a_low_target_can_be_chosen_alone_even_when_two_exist() {
        let r = registry();
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle = vec![inst(1, &[HOST.number])];
        g.players[1].battle = vec![inst(10, &[FILL.number]), inst(11, &[FILL.number])];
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
        assert!(e.committed().players[1].battle[0].suspended);
        assert!(!e.committed().players[1].battle[1].suspended);
    }
}
