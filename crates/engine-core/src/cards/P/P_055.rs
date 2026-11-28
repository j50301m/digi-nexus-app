//! P-055 HerculesKabuterimon（ヘラクルカブテリモン） — Digimon, green, Lv.6, DP 11000, play 12.
//! Mega / Vaccine / 昆虫型.
//! Digivolve: green Lv.5: Cost 3.
//! Effect: 【進化時】自分のテイマーがいるとき、相手のデジモン1体をレストさせる。 【自分のターン】このデジモンがバトルで相手のデジモンだけを消滅させたとき、メモリーを+1する。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_055::*;
fn own_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer())
    })
}
fn suspend(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND)? {
            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}
pub static CARD: CardDef = CardDef {
    number: "P-055",
    name: "ヘラクルカブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    traits: &[TypeTrait::INSECTOID],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] If you have a Tamer in play, suspend 1 of your opponent's Digimon.",
                "【進化時】自分のテイマーがいるとき、相手のデジモン1体をレストさせる。",
                "【進化時】場上存在我方馴獸師時，使對方1隻數碼寶貝休息。",
                "【进化时】当我方的场上存在驯兽师时，将对方的1只数码宝贝转换为休息状态。",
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
                "[Your Turn] When this Digimon deletes an opponent's Digimon in battle and survives, gain 1 memory.",
                "【自分のターン】このデジモンがバトルで相手のデジモンだけを消滅させたとき、メモリーを+1する。",
                "【我方回合】此數碼寶貝在對戰中只消滅對方的數碼寶貝時，記憶體+1。",
                "【我方的回合】当此数码宝贝通过战斗仅有对方的数码宝贝被消灭时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(own_tamer)),
                run: |ctx| suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                },
            },
        ),
    ],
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

    fn attack<'a>(e: &mut Engine<'a>, r: &'a Registry, attacker: u32) {
        act(
            e,
            r,
            Action::Attack {
                attacker,
                target: crate::AttackTargetData::Player,
            },
        );
    }

    #[test]
    fn digivolution_requires_own_live_tamer() {
        let r = registry();
        for tamer in [true, false] {
            let mut g = game();
            g.memory = 5;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle = vec![inst(1, &[HOST.number])];
            if tamer {
                g.players[0].battle.push(inst(2, &["BT1-085"]));
            }
            g.players[1].battle = vec![inst(10, &[HOST.number])];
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
            assert_eq!(e.committed().players[1].battle[0].suspended, tamer);
        }
    }

    #[test]
    fn only_surviving_battle_win_gains_memory_not_security_or_double_ko() {
        let r = registry();
        for (foe, expected) in [(HOST.number, 6), (CARD.number, 5), ("BT5-085", 5)] {
            let mut g = game();
            g.memory = 5;
            g.players[0].battle = vec![inst(1, &[CARD.number])];
            g.players[1].battle = vec![inst(10, &[foe]).with_suspended(true)];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10),
                },
            );
            assert_eq!(e.committed().memory, expected);
        }
        let mut g = game();
        g.memory = 5;
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1);
        assert_eq!(e.committed().memory, 5);
    }
    #[test]
    fn winning_as_a_blocker_on_opponent_turn_does_not_gain_memory() {
        let r = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -5;
        g.players[0].battle = vec![inst(1, &["ST5-11", CARD.number])];
        g.players[1].battle = vec![inst(10, &[HOST.number])];
        let mut e = Engine::new(g, &r);
        let a = Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&a)
        );
        let mut s = e.act(a);
        while s == StepResult::AwaitDecision {
            let a = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![1]),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                other => panic!("unexpected {other:?}"),
            };
            s = answer(&mut e, &r, a);
        }
        assert_eq!(s, StepResult::Idle);
        assert_eq!(e.committed().memory, -5);
        assert!(e.committed().players[1].battle.is_empty());
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1));
    }
}
