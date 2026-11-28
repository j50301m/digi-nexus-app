//! BT14-053 Rosemon（ロゼモン） — Digimon / Green / Lv.6 / DP 11000 / play 11 / digivolve Green 3 from Lv.5
//! Traits: Fairy · Form Mega · Attribute Data
//! [Effect]
//!   [When Digivolving][When Attacking] Suspend 1 of your opponent's Digimon or Tamers.
//!   [Your Turn][Once Per Turn] When an effect suspends a Digimon or Tamer, you may unsuspend this Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: §15-9.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_053::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt14_053::UNSUSPEND_GATE;

/// Opponent Digimon OR Tamer field instances.
fn opp_digimon_or_tamer() -> Filter {
    Filter::opponent_digimon().digimon_or_tamer()
}

/// `[When Digivolving]`/`[When Attacking]`: suspend 1 opponent Digimon or Tamer.
fn suspend_one(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(opp_digimon_or_tamer(), false, &SUSPEND_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[Your Turn][Once Per Turn]` observer: when an EFFECT suspends ANY Digimon or Tamer, you may
/// unsuspend this Digimon.
fn on_effect_suspend(ctx: &ActivationCtx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.by_effect && (m.facts.is_digimon || m.facts.is_tamer))
    {
        return Ok(Outcome::Nothing);
    }
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-053",
    name: "ロゼモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[crate::TypeTrait::FAIRY],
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
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving][When Attacking] Suspend 1 of your opponent's Digimon or Tamers.",
                "【進化時】【アタック時】相手のデジモンかテイマー1体をレストさせる。",
                "【進化時】【攻擊時】使對方1隻數碼寶貝或馴獸師休息。",
                "【进化时】【攻击时】将对方的1只数码宝贝或1张驯兽师转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an effect suspends a Digimon or Tamer, you may unsuspend this Digimon.",
                "【自分のターン】［ターンに1回］デジモンかテイマーが効果でレストしたとき、このデジモンをアクティブにできる。",
                "【我方回合】［每回合1次］數碼寶貝或馴獸師因效果而休息時，此數碼寶貝可置為活動狀態。",
                "【我方的回合】[每回合1次]当数码宝贝或驯兽师因效果而转换为休息状态时，可以将此数码宝贝转换为活跃状态。",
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
                condition: None,
                run: |ctx| suspend_one(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_one(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_effect_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "ライラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_T: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Main] that suspends 1 opponent Digimon by EFFECT (drives the WhenSuspended observer).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: suspend an opponent Tamer.
    #[test]
    fn when_digivolving_suspends_opp_tamer() {
        let reg = Registry::new(vec![&CARD, &LV5, &OPP_T]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"], false));
        g.players[0].hand = vec!["BT14-053".into()];
        g.players[0].deck = vec!["T-L5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(9, &["T-OPPT"], false)); // opponent Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended,
            "opp Tamer suspended"
        );
    }

    // [Your Turn][OPT]: an effect suspends an opponent Digimon → may unsuspend Rosemon.
    #[test]
    fn unsuspends_self_when_an_effect_suspends() {
        let reg = Registry::new(vec![&CARD, &LV5, &OPP_D, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // Rosemon already suspended (the top of its stack) — the observer can unsuspend it.
        g.players[0]
            .battle
            .push(inst(1, &["T-L5", "BT14-053"], true));
        g.players[0].battle.push(inst(2, &["T-SUS"], false)); // the effect-suspender
        g.players[1].battle.push(inst(9, &["T-OPPD"], false)); // the opp Digimon it suspends
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // unsuspend Rosemon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended,
            "opp Digimon suspended by effect"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Rosemon unsuspended itself"
        );
    }

    // [When Attacking]: same suspend-1 effect, fired by declaring an attack instead of digivolving.
    #[test]
    fn when_attacking_suspends_opp_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-053"], false));
        g.players[1].battle.push(inst(9, &["T-OPPD"], false)); // opponent Digimon to suspend
        g.players[1].security = vec![];
        g.players[1].deck = vec!["T-OPPD".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended,
            "opp Digimon suspended by [When Attacking]"
        );
    }
}
