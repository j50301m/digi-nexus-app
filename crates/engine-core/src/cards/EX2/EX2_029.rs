//! EX2-029 MegaGargomon（セントガルゴモン） — Digimon / Green / Lv.6 / DP 13000 / play 12 / digivolve Green 5 from Lv.5
//!   / Mega / Vaccine
//! Traits: Machine
//! [Effect]
//!   [When Digivolving] For each green Tamer you have in play, suspend 1 of your opponent's Digimon.
//!     They don't unsuspend during your opponent's next unsuspend phase.
//!   [When Attacking][Once Per Turn] Return 1 of your opponent's suspended Digimon with DP less than
//!     or equal to this Digimon's DP to its owner's hand.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: §1-3-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_029::RETURN_PICK;
use crate::decision::prompt::catalog::ex2_029::SUSPEND_PICK;

/// The number of battle-area green Tamers the controller has ("for each green Tamer you have").
fn green_tamer_count(ctx: &Ctx) -> u8 {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_tamer() && d.has_color(Color::Green))
        })
        .count()
        .min(u8::MAX as usize) as u8
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let n = green_tamer_count(ctx);
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    let k = (n as usize).min(cands.len()) as u8;
    if k == 0 {
        return Ok(Outcome::Nothing);
    }
    // "suspend 1 … for each green Tamer" — forced to the available maximum (min == max).
    let chosen = ctx.pick_from_iids_prompt(cands, k, k, &SUSPEND_PICK)?;
    let mut ops: Vec<Op> = Simultaneous::Suspend {
        targets: chosen.clone(),
    }
    .into_ops();
    // "They" refers to every selected target, even if its suspend failed.
    ops.extend(chosen.into_iter().map(|iid| Op::SkipNextUnsuspend { iid }));
    Ok(Outcome::Sequence(ops))
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Self-scoped [When Attacking]: fire only when THIS Digimon is the attacker.
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    // "DP less than or equal to this Digimon's DP" — a dynamic cap on the opponent's SUSPENDED Digimon
    // (effective DP, §2-5). No op alters self DP before this read.
    let self_dp = ctx.dp(&me);
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true).max_dp(self_dp),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing); // no qualifying suspended opponent → nothing
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-029",
    name: "セントガルゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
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
                "[When Digivolving] For each green Tamer you have in play, suspend 1 of your opponent's Digimon. They don't unsuspend during your opponent's next unsuspend phase.",
                "【進化時】緑の自分のテイマー1体ごとに、相手のデジモン1体をレストさせる。次の相手のアクティブフェイズでは、そのデジモンはアクティブにならない。",
                "【進化時】每有1隻我方綠色馴獸師，使對方1隻數碼寶貝休息。在對方下一個活動階段，該數碼寶貝無法為活動狀態。",
                "【进化时】我方的场上每存在1张绿色驯兽师，将对方的1只数码宝贝转换为休息状态。在下个对方的激活阶段中，该数码宝贝无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] Return 1 of your opponent's suspended Digimon with DP less than or equal to this Digimon's DP to its owner's hand.",
                "【アタック時】［ターンに1回］このデジモンのDP以下のレスト状態の相手のデジモン1体を手札に戻す。",
                "【攻擊時】［每回合1次］將對方1隻DP值低於此數碼寶貝且休息狀態的數碼寶貝放回手牌。",
                "【攻击时】[每回合1次]将对方1只DP不高于此数码宝贝且处于休息状态的数码宝贝放回到其手牌中。",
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTMR",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BIG_FOE: CardDef = CardDef {
        number: "T-BF",
        name: "Bigfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static SECTAMER: CardDef = CardDef {
        number: "T-STAM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving] with 2 green Tamers → suspend 2 opponent Digimon, each locked from the next
    // unsuspend phase (BuffKind::SkipUnsuspend).
    #[test]
    fn digivolving_suspends_one_per_green_tamer() {
        let reg = Registry::new(vec![&CARD, &BASE5, &GREEN_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B5"], false)); // the Lv.5 source
        g.players[0].battle.push(inst(2, &["T-GTMR"], false));
        g.players[0].battle.push(inst(3, &["T-GTMR"], false)); // 2 green Tamers → suspend 2
        g.players[0].hand = vec!["EX2-029".into()];
        g.players[0].deck = vec!["T-B5".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        g.players[1].battle.push(inst(12, &["T-FOE"], false));
        let answers = [Answer::Iids(vec![10, 11])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX2-029".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::Sequence(ops) = when_digivolving(&ctx).expect("chosen targets")
        else {
            panic!("suspend and lock are unconditional ordered operations");
        };
        assert!(matches!(&(ops.as_slice()), [
                crate::OpData::Simultaneous(crate::SimultaneousData::Suspend { targets }),
                crate::OpData::SkipNextUnsuspend { iid: expected_instance_0 },
                crate::OpData::SkipNextUnsuspend { iid: expected_instance_1 },
            ] if expected_instance_0.eq(&ctx.game.test_reference(10)) && expected_instance_1.eq(&ctx.game.test_reference(11)) && (targets == &[ctx.game.test_reference(10), ctx.game.test_reference(11)])));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10, 11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        for iid in [10, 11] {
            let f = c.players[1].battle.iter().find(|i| i.iid == iid).unwrap();
            assert!(f.suspended, "foe {iid} suspended");
            assert!(
                f.buffs()
                    .iter()
                    .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend)),
                "foe {iid} won't unsuspend next unsuspend phase"
            );
        }
        let unchosen = c.players[1].battle.iter().find(|i| i.iid == 12).unwrap();
        assert!(!unchosen.suspended);
        assert!(
            !unchosen
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend))
        );
    }

    // Regression: "each green Tamer you have in play" counts CURRENT colour — a
    // printed-blue Tamer an effect made green (§2-2 gained colour, Q1728) counts, so 1 opponent
    // Digimon is suspended and locked. (The printed read counted 0 and asked nothing.)
    #[test]
    fn digivolving_counts_a_tamer_that_is_green_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &BASE5, &SECTAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B5"], false));
        let mut tamer = inst(2, &["T-STAM"], false); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["EX2-029".into()];
        g.players[0].deck = vec!["T-B5".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let f = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe");
        assert!(f.suspended, "the Tamer is green NOW ⇒ 1 suspend");
    }

    // [When Attacking]: return 1 opponent suspended Digimon with DP ≤ 13000; the 15000 one is out.
    #[test]
    fn attacking_returns_le_dp_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE, &BIG_FOE, &SECTAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX2-029"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // 7000 suspended → candidate
        g.players[1].battle.push(inst(11, &["T-BF"], true)); // 15000 suspended → out of ≤13000 scope
        g.players[1].security = vec!["T-STAM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10), "≤13000 suspended foe is a candidate");
                    assert!(!options.contains(&11), "15000 foe is out of scope");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤13000 suspended foe was bounced"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-FOE"),
            "returned to the owner's hand"
        );
    }

    #[test]
    fn already_rested_target_still_receives_phase_lock() {
        let registry = crate::card_registry();
        for seat in [0, 1] {
            let mut game = crate::cards::common::choice_obligation_game(10, 100);
            for p in &mut game.players {
                p.deck = vec!["ST1-03".into(); 12];
            }
            game.players[0]
                .battle
                .push(Instance::new(1, vec!["BT3-054".into()]));
            game.players[0].hand.push("EX2-029".into());
            game.players[0]
                .battle
                .push(Instance::new(2, vec!["BT2-088".into()]));
            game.players[1]
                .battle
                .push(Instance::new(10, vec!["ST1-03".into()]).with_suspended(true));
            let mut engine = Engine::new(
                crate::cards::common::choice_obligation_seat(game, seat),
                &registry,
            );
            assert_eq!(
                engine.act(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision,
                "already-rested targets remain selectable for the separate lock"
            );
            assert_eq!(
                engine.decision().unwrap().kind.selection_kind(),
                &DecisionKind::ChooseDigimon {
                    options: vec![10],
                    min: 1,
                    max: 1,
                    allow_none: false,
                }
            );
            assert_eq!(
                engine.answer_choice(Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            assert!(
                engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended,
                "the selected target stays rested through its named phase"
            );
        }
    }
}
