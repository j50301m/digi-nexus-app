//! BT25-020 Marsmon.
//! digimon; red, green; play cost 12; level 6; DP 12000.
//! Traits: Shaman, Olympos XII, Iliad, TS.
//! Form: Mega. Attribute: Vaccine.
//! Digivolve:
//! red/green Lv.5: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[TS] trait: Cost 3
//! When this card would be played, if there is a Digimon with 13000 DP or more, reduce the cost by 5.[On Play] [When Digivolving] [When Attacking] 1 of your Digimon gets +3000 DP for the turn. Then, 1 of your Digimon may battle 1 of your opponent's Digimon.[All Turns] [Once Per Turn] When any of your [TS] trait Digimon win a battle, trash your opponent's top security card.
//! Inherited:
//! None.
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_020::DP_PICK;

use crate::decision::prompt::catalog::bt25_020::BATTLE_OPP;
use crate::decision::prompt::catalog::bt25_020::BATTLE_YOURS;

/// `When::WouldBePlayed`: −5 while ANY Digimon (either side) has ≥13000 effective DP (mandatory).
fn would_be_played_discount(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != CARD.number {
        return Ok(Outcome::Nothing);
    }
    // "if there is a Digimon with 13000 DP or more" — EITHER side (JA has no side word).
    if ctx
        .all_digimons(Filter::any_digimon().min_dp(13000))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

/// The shared `[On Play]`/`[When Digivolving]`/`[When Attacking]` body: +3000 to 1 of your
/// Digimon, then 1 of your Digimon may battle 1 of the opponent's (C1 `Op::BattleByEffect`).
fn buff_then_battle(ctx: &Ctx) -> RunResult {
    // The [When Attacking] registration is a subject-keyed self-trigger; gate defensively on
    // the attacker being Marsmon (the play/digivolve events skip this arm).
    if let Event::Attacking { iid, .. } = ctx.event.clone()
        && ctx.self_iid.clone() != Some(iid)
    {
        return Ok(Outcome::Nothing);
    }
    let yours = ctx.all_digimons(Filter::your_digimon());
    if yours.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(yours, 1, 1, &DP_PICK)?
        .first()
        .cloned()
    else {
        return then_may_battle(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: Duration::ThisTurn,
        }],
        |ctx, _applied| then_may_battle(ctx),
    ))
}

/// "Then, 1 of your Digimon may battle 1 of your opponent's Digimon." — both sides read on the
/// board the +3000 left (§15-8-3-7); the "may" is a labeled gate, both picks mandatory after it.
fn then_may_battle(ctx: &Ctx) -> RunResult {
    let yours = ctx.all_digimons(Filter::your_digimon());
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    if yours.is_empty() || opps.is_empty() {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(yours, 0, 1, &BATTLE_YOURS)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Sequence(Vec::new()));
    };
    Ok(Outcome::Sequence(
        ctx.pick_from_iids_prompt(opps, 1, 1, &BATTLE_OPP)?
            .first()
            .map(|target| {
                vec![Op::BattleByEffect {
                    attacker,
                    target: target.clone(),
                    comparison: BattleComparison::Rules,
                }]
            })
            .unwrap_or_default(),
    ))
}

/// `[All Turns][OPT]` (`When::WhenAllyBattleWinDetermined` — the D1 sweep includes the winner
/// itself): one of YOUR [TS] Digimon won a battle (at the WIN DETERMINATION — a prevented
/// loser deletion / a Security-Digimon battle win count) → trash the opponent's top security.
fn ts_win_trashes_security(ctx: &Ctx) -> RunResult {
    let Event::BattleWinDetermined { winner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The sweep only scans the winner controller's own board, so `winner` is already "yours";
    // gate on the winner being a [TS]-trait Digimon (§A7 effective-traits view of its live top).
    let is_ts_digimon = top_card_def(ctx.game, ctx.registry, winner).is_some_and(|d| {
        d.is_digimon() && crate::card_query::catalog::bt25_020::TRAIT_EXACT_1.matches(&d)
    });
    if !is_ts_digimon {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-020",
    name: "マルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking]",
                "【登場時】【進化時】【アタック時】",
                "【登場時】【進化時】【攻擊時】",
                "【登场时】【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] 1 of your Digimon gets +3000 DP for the turn. Then, 1 of your Digimon may battle 1 of your opponent's Digimon.",
                "【登場時】【進化時】【アタック時】ターン終了まで、自分のデジモン1体をDP+3000。その後、自分のデジモン1体と相手のデジモン1体でバトルできる。",
                "【登場時】【進化時】【攻擊時】在回合結束前，我方1隻數碼寶貝的DP值+3000。之後，我方1隻數碼寶貝可以與對方1隻數碼寶貝對戰。",
                "【登场时】【进化时】【攻击时】直到回合结束为止，我方1只数码宝贝的DP+3000。此后，可以用我方的1只数码宝贝和对方的1只数码宝贝进行战斗。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[4],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [TS] trait Digimon win a battle, trash your opponent's top security card.",
                "【お互いのターン】[ターン1回]特徴「TS」を持つ自分のデジモンがバトルに勝ったとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］我方擁有「TS」特徵的數碼寶貝在對戰中獲勝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当我方拥有“TS”特征的数码宝贝在战斗中胜利时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if there is a Digimon with 13000 DP or more, reduce the cost by 5.",
                "このカードが登場するとき、DP13000以上のデジモンがいるなら、支払うコスト-5。",
                "這張卡片登場時，若場上存在DP值13000以上的數碼寶貝，耗費的消耗值-5。",
                "当此卡牌将要登场时，若场上存在DP为13000或更高的数码宝贝，则需支付的费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_discount(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| buff_then_battle(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| buff_then_battle(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| buff_then_battle(ctx),
            },
        ),
        Effect::new(
            When::WhenAllyBattleWinDetermined,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| ts_win_trashes_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP3K: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG13: CardDef = CardDef {
        number: "T-B13",
        name: "Big13mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // A friendly NON-[TS] battler (its win must NOT fire the security trash).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 40;
        g
    }

    // [On Play]: +3000 to Marsmon itself, the granted battle kills the opponent's 3000, and
    // Marsmon's OWN win (it is a [TS] Digimon) fires the [All Turns] box → top security trashed.
    // This is the scope gotcha: the ally-win sweep must include the winner itself.
    #[test]
    fn on_play_battle_and_own_ts_win_trashes_security() {
        let reg = Registry::new(vec![&CARD, &OPP3K, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-020".into()];
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // take the battle
                DecisionKind::ChooseDigimon { options, .. } => {
                    if label.as_ref() == Some(&BATTLE_OPP) {
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        // +3000 target and the battler: Marsmon itself (iid 40).
                        assert!(options.contains(&40));
                        e.answer_choice(Answer::Iids(vec![40]))
                    }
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
            "the battle deleted the 3000"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 40),
            "Marsmon (15000 post-buff) survived the battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "Marsmon's own [TS] win fired the [All Turns] box (the sweep includes the winner)"
        );
        assert!(
            e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::BattleByEffect { .. })),
            "the effect battle is a visible log fact"
        );
    }

    // [When Digivolving] (effect index 2): digivolving into Marsmon also buffs and may battle.
    #[test]
    fn when_digivolving_buffs_and_battles() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP3K, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT25-020".into()];
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // take the battle
                DecisionKind::ChooseDigimon { options, .. } => {
                    if label.as_ref() == Some(&BATTLE_OPP) {
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        assert!(options.contains(&1));
                        e.answer_choice(Answer::Iids(vec![1]))
                    }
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
            "the battle deleted the 3000"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Marsmon survived the effect battle"
        );
    }

    // A NON-[TS] friendly winning the granted battle does NOT trash security.
    #[test]
    fn non_ts_win_does_not_trash_security() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &OPP3K, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-PLAIN"]));
        g.players[0].hand = vec!["BT25-020".into()];
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => {
                    if label.as_ref() == Some(&BATTLE_OPP) {
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        // Buff and battle with the NON-[TS] Plainmon.
                        e.answer_choice(Answer::Iids(vec![2]))
                    }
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
            "the battle was won"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "a non-[TS] winner never fires the security trash"
        );
    }

    // [When Attacking] (effect index 3): attacking also buffs (the "may battle" half declined).
    #[test]
    fn when_attacking_buffs_target() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-020"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![1])],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12000 + 3000,
            "+3000 for the turn from [When Attacking]"
        );
    }

    // WouldBePlayed: a 13000 Digimon on the OPPONENT's side → 12 − 5 = 7 paid.
    #[test]
    fn discount_with_any_side_13000() {
        let reg = Registry::new(vec![&CARD, &BIG13]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-020".into()];
        g.players[1].battle.push(inst(10, &["T-B13"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the battle
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![40])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(
            e.committed().memory,
            5,
            "12 − (12 − 5) = 5 — the −5 discount applied"
        );
    }

    // WouldBePlayed: no 13000 anywhere → the full cost 12.
    #[test]
    fn no_discount_without_a_13000() {
        let reg = Registry::new(vec![&CARD, &OPP3K]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-020".into()];
        g.players[1].battle.push(inst(10, &["T-O3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![40])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(e.committed().memory, 0, "full cost without a 13000 Digimon");
    }

    // "Then, … may battle" is asked on the board the +3000 left.
    #[test]
    fn battle_question_arrives_after_the_buff_applied() {
        let reg = Registry::new(vec![&CARD, &OPP3K, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-020".into()];
        g.players[1].battle.push(inst(10, &["T-O3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut checked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 40),
                        CARD.dp.test_value() + 3000,
                        "the +3000 is on the board when the battle question is asked"
                    );
                    checked = true;
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![40])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(checked);
        assert_eq!(r, StepResult::Idle);
    }
}
