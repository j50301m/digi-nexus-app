//! BT24-049 Parrotmon（パロットモン） — Digimon / Green / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Giant Bird]/[Titan]/[TS].
//! Digivolve: Green Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3
//! [Effect]
//!   ＜Fortitude＞
//!   [On Play] [When Digivolving] You may suspend 1 of your opponent's Digimon. Then, if played by
//!     effects, you may return 1 of their suspended Digimon with the lowest DP to the hand.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash
//!     their top security card.
//! [Security] (none)
//! Q&A: Q5639 — the inherited effect can NOT activate when this Digimon and the opponent's Digimon
//!   are deleted at the same time.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_049::RETURN_PICK;
use crate::decision::prompt::catalog::bt24_049::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: you may suspend 1 of your opponent's Digimon.
fn may_suspend_one(ctx: &Ctx) -> RunResult {
    // §1-3-3: only an unsuspended Digimon can transition to suspended.
    let cands = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
    if cands.is_empty() {
        return effect_play_return_lowest(ctx);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 0, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return effect_play_return_lowest(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: target }],
        |ctx, _| effect_play_return_lowest(ctx),
    ))
}

fn effect_play_return_lowest(ctx: &Ctx) -> RunResult {
    if !matches!(&ctx.event, Event::Played { play, .. } if play.by_effect && Some(play.iid.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    let pool = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
    // "with the lowest DP" — min over live effective DP; every tied Digimon is a candidate.
    let min = CardNumber::lowest(pool.iter().map(|i| ctx.dp(i)));
    if !min.exists() {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<Iid> = pool.into_iter().filter(|i| ctx.dp(i) == min).collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 0, 1, &RETURN_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

/// Inherited `[All Turns][OPT]` `When::WhenWinningBattle`: trash the opponent's top security card.
fn win_battle_trash_security(ctx: &Ctx) -> RunResult {
    // [All Turns] — no turn gate (a blocker win on the opponent's turn also fires, Q5639's
    // simultaneous-deletion case never reaches here: the engine emits WonBattle only for a
    // SURVIVING winner).
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-049",
    name: "パロットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::GIANT_BIRD,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Fortitude],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may suspend 1 of your opponent's Digimon. Then, if played by effects, you may return 1 of their suspended Digimon with the lowest DP to the hand.",
                "【登場時】【進化時】相手のデジモン1体をレストできる。その後、効果で登場していたなら、最もDPの低いレスト状態の相手のデジモン1体を手札に戻せる。",
                "【登場時】【進化時】可使對方1隻數碼寶貝休息。之後，若因效果登場，可將對方1隻DP值最低休息狀態的數碼寶貝放回手牌。",
                "【登场时】【进化时】可以将对方的1只数码宝贝转换为休息状态。此后，若是通过效果登场，则可以将对方1只DP最低的休息状态数码宝贝放回到其手牌中。",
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
                run: |ctx| may_suspend_one(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| may_suspend_one(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| win_battle_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP3K: CardDef = CardDef {
        number: "T-O3K",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5K: CardDef = CardDef {
        number: "T-O5K",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TOP12K: CardDef = CardDef {
        number: "T-T12",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A p0 [Main] driver that plays BT24-049 from p0's hand BY AN EFFECT (free).
    static DRIVER: CardDef = CardDef {
        number: "T-DRV",
        name: "Drivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::Hand,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // Green Lv.4 digivolve target for the printed line (cost 3).
    static HOST4: CardDef = CardDef {
        number: "T-HOST4",
        name: "Host4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // A HARD play: the suspend half fires (gate yes → suspend the opponent), the "if played by
    // effects" return half must NOT (no bounce).
    #[test]
    fn hard_play_suspends_but_never_returns() {
        let reg = Registry::new(vec![&CARD, &OPP3K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-049".into()];
        g.players[1].battle.push(inst(10, &["T-O3K"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp still on field");
        assert!(opp.suspended, "the opponent's Digimon was suspended");
        assert!(
            c.players[1].hand.is_empty(),
            "hard play → no return-to-hand"
        );
    }

    // An EFFECT play: both halves fire — suspend the 3000 (unsuspended), then return the LOWEST-DP
    // suspended one (the just-suspended 3000, not the pre-suspended 5000).
    #[test]
    fn effect_play_suspends_then_returns_lowest() {
        for suspend in [true, false] {
            let reg = Registry::new(vec![&CARD, &OPP3K, &OPP5K, &DRIVER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 40;
            g.players[0].hand = vec!["BT24-049".into()];
            g.players[0].battle.push(inst(1, &["T-DRV"], false));
            g.players[1].battle.push(inst(10, &["T-O3K"], false));
            g.players[1].battle.push(inst(11, &["T-O5K"], true)); // pre-suspended 5000
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 1 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        if e.decision().unwrap().prompt.label.as_ref() == Some(&SUSPEND_PICK) =>
                    {
                        let first =
                            e.decision().unwrap().prompt.label.as_ref() == Some(&SUSPEND_PICK);
                        if !first {
                            assert_eq!(
                                e.game().players[1]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid == 10)
                                    .unwrap()
                                    .suspended,
                                suspend
                            );
                            e = Engine::restore(e.snapshot(), &reg);
                        }
                        e.answer_choice(Answer::Iids(if suspend { vec![10] } else { vec![] }))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        let target = if suspend { 10 } else { 11 };
                        assert_eq!(options, vec![target]);
                        e.answer_choice(Answer::Iids(vec![target]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        assert!(options.len() <= 1, "one OnPlay frame");
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            let returned = if suspend { 10 } else { 11 };
            let remaining = if suspend { 11 } else { 10 };
            assert!(!c.players[1].battle.iter().any(|i| i.iid == returned));
            assert_eq!(
                c.players[1].hand,
                vec![if suspend { "T-O3K" } else { "T-O5K" }]
            );
            assert!(c.players[1].battle.iter().any(|i| i.iid == remaining));
        }
    }

    // Inherited [All Turns][OPT]: winning a battle (and surviving) trashes the opponent's top
    // security card.
    #[test]
    fn inherited_win_battle_trashes_security_top() {
        let reg = Registry::new(vec![&CARD, &TOP12K, &OPP3K, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // Parrotmon buried under a 12000 top — the inherited box carrier.
        g.players[0]
            .battle
            .push(inst(1, &["BT24-049", "T-T12"], false));
        g.players[1].battle.push(inst(10, &["T-O3K"], true)); // suspended 3000 target
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "battle won"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "winner survived"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the top security card was trashed"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Parrotmon suspends an unsuspended opponent Digimon.
    #[test]
    fn when_digivolving_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &HOST4, &OPP3K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST4"], false));
        g.players[0].hand = vec!["BT24-049".into()];
        g.players[1].battle.push(inst(10, &["T-O3K"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp still on field");
        assert!(opp.suspended, "the opponent's Digimon was suspended");
    }
}
