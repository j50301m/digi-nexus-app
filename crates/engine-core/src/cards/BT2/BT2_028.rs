//! BT2-028 AeroVeedramon（エアロブイドラモン） — Blue Lv.5 Digimon, DP 7000, play cost 8, Ultimate, [Holy Dragon], Vaccine.
//! Digivolve: Lv.4 Blue, cost 3.
//! Effect: [When Digivolving] If you have a blue Tamer in play, unsuspend 1 of your blue Digimon.
//! Inherited: [Your Turn] When this Digimon becomes unsuspended during your main phase, it gains
//!            ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon) for the
//!            turn.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_028::UNSUSPEND_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "If you have a blue Tamer in play" — gate.
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.is_tamer() && d.has_color(Color::Blue)
    }) {
        return Ok(Outcome::Nothing);
    }
    let target = ctx.pick_digimon_prompt(
        Filter::your_digimon().color(Color::Blue),
        false,
        &UNSUSPEND_PICK,
    )?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::Unsuspend { iid })
            .collect(),
    ))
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
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::Jamming,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-028",
    name: "エアロブイドラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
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
    traits: &[crate::TypeTrait::HOLY_DRAGON],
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
                "[When Digivolving] If you have a blue Tamer in play, unsuspend 1 of your blue Digimon.",
                "【進化時】青の自分のテイマーがいるとき、青の自分のデジモン1体をアクティブにする。",
                "【進化時】場上存在我方藍色馴獸師時，將我方1隻藍色數碼寶貝置為活動狀態。",
                "【进化时】当我方的场上存在蓝色驯兽师时，将我方的1只蓝色数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon becomes unsuspended during your main phase, it gains ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon) for the turn.",
                "【自分のターン】このデジモンがメインフェイズでアクティブになったとき、このターンの間、このデジモンは≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）を得る。",
                "【我方回合】此數碼寶貝在主要階段為活動狀態時，在這個回合，此數碼寶貝獲得《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）。",
                "【我方的回合】当此数码宝贝在主要阶段中转换为活跃状态时，本回合中，此数码宝贝获得《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）效果。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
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

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE_DIGI: CardDef = CardDef {
        number: "T-BD",
        name: "BlueDigi",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER_BLUE: CardDef = CardDef {
        number: "T-TMB",
        name: "BlueTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Digivolving into AeroVeedramon WITH a blue Tamer in play unsuspends a chosen blue Digimon.
    #[test]
    fn when_digivolving_unsuspends_blue_with_tamer() {
        let reg = Registry::new(vec![&CARD, &BASE, &BLUE_DIGI, &TAMER_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BASE"], false)); // digivolve source
        g.players[0].battle.push(inst(2, &["T-BD"], true)); // a suspended blue Digimon
        g.players[0].battle.push(inst(3, &["T-TMB"], false)); // blue Tamer
        g.players[0].hand = vec!["BT2-028".into()];
        g.players[0].deck = vec!["T-BD".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        ); // unsuspended
    }

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    // A friendly effect whose [Main] unsuspends iid 1 (drives the inherited WhenUnsuspended trigger).
    static UNSUSPENDER: CardDef = CardDef {
        number: "T-UNS",
        name: "Unsuspendmon",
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
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Unsuspend {
                            iid: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // effect[1] inherited [Your Turn] WhenUnsuspended: the CARRIER unsuspending during your Main phase
    // gains ＜Jamming＞ for the turn.
    #[test]
    fn inherited_gains_jamming_on_unsuspend_during_your_main_phase() {
        let reg = Registry::new(vec![&CARD, &TOP, &UNSUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        // Carrier (top T-TOP) with AeroVeedramon buried, suspended.
        g.players[0]
            .battle
            .push(inst(1, &["BT2-028", "T-TOP"], true));
        g.players[0].battle.push(inst(2, &["T-UNS"], false));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert!(!carrier.suspended, "the carrier unsuspended");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Jamming),
            "gained ＜Jamming＞ for the turn"
        );
    }

    static TAMER_RED: CardDef = CardDef {
        number: "T-TMR",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Regression: "a blue Tamer in play" is the Tamer's CURRENT colour. A printed-red
    // Tamer an effect made blue (§2-2 gained colour, Q1728) IS a blue Tamer — the unsuspend
    // is offered. (The printed read answered "red" and did nothing.)
    #[test]
    fn when_digivolving_unsuspends_blue_with_a_tamer_that_is_blue_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &BASE, &BLUE_DIGI, &TAMER_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].battle.push(inst(2, &["T-BD"], true));
        let mut tamer = inst(3, &["T-TMR"], false); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT2-028".into()];
        g.players[0].deck = vec!["T-BD".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![2])],
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("blue Digimon")
                .suspended,
            "the Tamer is blue NOW, so the unsuspend fired"
        );
    }

    // No blue Tamer in play → the [When Digivolving] does nothing.
    #[test]
    fn when_digivolving_no_tamer_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &BLUE_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].battle.push(inst(2, &["T-BD"], true)); // suspended blue Digimon
        g.players[0].hand = vec!["BT2-028".into()];
        g.players[0].deck = vec!["T-BD".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle); // no prompt, no unsuspend
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
    }
}
