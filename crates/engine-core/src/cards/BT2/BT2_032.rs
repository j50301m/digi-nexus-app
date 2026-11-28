//! BT2-032 UlforceVeedramon（アルフォースブイドラモン） — Blue Lv.6 Digimon, DP 11000, play cost 13, Mega,
//! [Holy Warrior][Royal Knight], Vaccine.
//! Digivolve: Lv.5 Blue, cost 3.
//! Effect: [Your Turn] When one of your blue Tamers becomes suspended, unsuspend this Digimon.
//!         [Your Turn][Once Per Turn] When this Digimon becomes unsuspended during your main phase,
//!         gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §15-14.

use crate::cards::prelude::*;

fn on_blue_tamer_suspended(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller && m.facts.is_tamer && m.facts.colors.contains(&Color::Blue)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

fn on_unsuspend_main(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller || ctx.game.phase() != Phase::Main {
        return Ok(Outcome::Nothing); // "[Your Turn] … during your main phase"
    }
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-032",
    name: "アルフォースブイドラモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your blue Tamers becomes suspended, unsuspend this Digimon.",
                "【自分のターン】青の自分のテイマーがレストしたとき、このデジモンをアクティブにする。",
                "【我方回合】我方藍色馴獸師休息時，此數碼寶貝置為活動狀態。",
                "【我方的回合】当我方的蓝色驯兽师转换为休息状态时，将此数码宝贝转换为活跃状态",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】［每回合1次］",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon becomes unsuspended during your main phase, gain 1 memory.",
                "【自分のターン】［ターンに1回］このデジモンがメインフェイズでアクティブになったとき、メモリーを+1する。",
                "【我方回合】［每回合1次］此數碼寶貝在主要階段為活動狀態時，記憶體+1。",
                "【我方的回合】［每回合1次］当此数码宝贝在主要阶段中转换为活跃状态时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_blue_tamer_suspended(ctx),
            },
        ),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_unsuspend_main(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER_BLUE: CardDef = CardDef {
        number: "T-TMB",
        name: "BlueTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER_RED: CardDef = CardDef {
        number: "T-TMR",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Main] card that suspends a chosen field card (drives the M-E broadcast).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                    let f = crate::FilterData::your_digimon().card_type(None);
                    let t = ctx.pick_digimon(f, false)?;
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Suspending a blue Tamer on your turn unsuspends UlforceVeedramon; because it unsuspends in
    // the main phase, box2 also gains 1 memory.
    #[test]
    fn blue_tamer_suspend_unsuspends_self_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &TAMER_BLUE, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT2-032"], true)); // suspended Ulforce
        g.players[0].battle.push(inst(2, &["T-TMB"], false)); // blue Tamer (the suspend target)
        g.players[0].battle.push(inst(3, &["T-SUSP"], false)); // Suspmon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2])); // suspend the blue Tamer
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        ); // unsuspended
        assert_eq!(c.memory, 3); // box2: +1 memory (2 → 3)
    }

    // Regression: "one of your blue Tamers" is the Tamer's CURRENT colour. A printed-red
    // Tamer an effect made blue (§2-2 gained colour, Q1728) IS a blue Tamer — suspending it
    // unsuspends Ulforce. (The printed read answered "red" and did nothing.)
    #[test]
    fn suspending_a_tamer_that_is_blue_only_by_effect_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &TAMER_RED, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT2-032"], true));
        let mut tamer = inst(2, &["T-TMR"], false); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].battle.push(inst(3, &["T-SUSP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 3 },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("Ulforce")
                .suspended,
            "the Tamer is blue NOW, so Ulforce unsuspended"
        );
        assert_eq!(c.memory, 3);
    }

    // Suspending a RED Tamer does not unsuspend Ulforce (the gate requires a BLUE Tamer).
    #[test]
    fn red_tamer_suspend_does_not_unsuspend_self() {
        let reg = Registry::new(vec![&CARD, &TAMER_RED, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT2-032"], true));
        g.players[0].battle.push(inst(2, &["T-TMR"], false)); // RED Tamer
        g.players[0].battle.push(inst(3, &["T-SUSP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended
        ); // still suspended
        assert_eq!(c.memory, 2); // no memory gain
    }
}
