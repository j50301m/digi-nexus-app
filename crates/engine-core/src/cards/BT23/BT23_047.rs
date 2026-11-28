//! BT23-047 Examon（エグザモン） — Digimon / Green·Red·Blue / Lv.7 / DP 15000 / play 15 / Mega / Data /
//!   [Holy Warrior]·[Royal Knight]·[CS].
//! Digivolve: Green·Red·Blue Lv.6: Cost 5. [Special Digivolution Condition] [Digivolve] Lv.6
//!   w/[CS] trait: Cost 5. [DNA Digivolve] Green Lv.6 + blue Lv.6: Cost 0.
//! [Effect]
//!   ＜Piercing＞ ＜Security A. +1＞ ＜Partition＞ (green Lv.5 & blue Lv.5)
//!   [On Play] [When Digivolving] Suspend 5 of your opponent's Digimon or Tamers. None of your
//!     opponent's Digimon can unsuspend in their next unsuspend phase. Then, this Digimon may attack.
//!   [Your Turn] [Once Per Turn] When your opponent's security stack is removed from, trash 1 of
//!     their Option cards in the battle area. Then, delete 1 of their suspended Digimon or Tamers.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q5313 — on a security check, [Security] effects activate first (no pending), then the turn
//!   player's triggers. Q5314 — "trash 1 Option card in the battle area"
//!   trashes an Option placed by a "place this card in the battle area" effect.
//!
//! References: §15-10-2-1, §15-16.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_047::DELETE_PICK;
use crate::decision::prompt::catalog::bt23_047::SUSPEND5_PICK;
use crate::decision::prompt::catalog::bt23_047::TRASH_OPTION_PICK;

/// The opponent's battle-area Digimon AND Tamers (Tamers have no `Filter` constructor — the
/// BT20-037 idiom).
fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

/// `[On Play]`/`[When Digivolving]`: suspend 5 + board-wide skip-next-unsuspend + optional attack.
fn suspend_five_then_attack(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    let cands = opponent_digimon_or_tamers(ctx);
    let n = cands.len().min(5) as u8;
    if n > 0 {
        let batch_targets = ctx.pick_from_iids_prompt(cands, n, n, &SUSPEND5_PICK)?;
        ops.extend(
            Simultaneous::Suspend {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    if ops.is_empty() {
        lock_then_attack(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| lock_then_attack(ctx)))
    }
}

fn lock_then_attack(ctx: &Ctx) -> RunResult {
    let mut ops = vec![Op::SetNextUnsuspendPhaseLock {
        player: 1 - ctx.controller,
        digimon_only: true,
        max_dp: None,
    }];
    // "Then, this Digimon may attack." — the op itself offers the target pick / decline.
    if let Some(me) = ctx.self_iid.clone() {
        ops.push(Op::EndOfTurnAttack {
            attacker: me,
            suspend: true,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[Your Turn][Once Per Turn]`: when the OPPONENT's security stack is removed from, trash 1 of
/// their battle-area Options, then delete 1 of their suspended Digimon or Tamers.
fn opponent_security_removed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    let mut ops: Vec<Op> = Vec::new();
    // "trash 1 of their Option cards in the battle area" (Q5314: a placed battle-area Option).
    let options: Vec<Iid> = ctx
        .game
        .battle(1 - ctx.controller)
        .filter(|i| ctx.game.is_battle_option(ctx.registry, &i.iid()))
        .map(|i| i.iid())
        .collect();
    if !options.is_empty()
        && let Some(opt) = ctx
            .pick_from_iids_prompt(options, 1, 1, &TRASH_OPTION_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::TrashOptionInBattle { iid: opt });
    }
    if ops.is_empty() {
        delete_suspended(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| delete_suspended(ctx)))
    }
}

fn delete_suspended(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, delete 1 of their suspended Digimon or Tamers."
    let del_cands: Vec<Iid> = opponent_digimon_or_tamers(ctx)
        .into_iter()
        .filter(|iid| is_suspended(ctx.game, iid))
        .collect();
    if !del_cands.is_empty()
        && let Some(target) = ctx
            .pick_from_iids_prompt(del_cands, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Delete { iid: target });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT23-047",
    name: "エグザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        // Printed "Green·Red·Blue Lv.6 cost 5" = §4-24 OR → three single-colour lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.6 w/[CS] trait: Cost 5.
        DigivolveReq {
            level: Some(6),
            cost: 5,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Green Lv.6 + blue Lv.6: Cost 0.
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(6),
        },
        cost: 0,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CS,
    ],
    properties: &[
        Property::Piercing,
        Property::SecurityAttack(1),
        // ＜Partition (green Lv.5 & blue Lv.5)＞ — the engine partition_reaction plays them back.
        Property::Partition {
            specs: &[
                PartitionSpec {
                    colors: &[Color::Green],
                    level: Some(5),
                    name: None,
                },
                PartitionSpec {
                    colors: &[Color::Blue],
                    level: Some(5),
                    name: None,
                },
            ],
        },
    ],
    effect_texts: &[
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
                "[On Play] [When Digivolving] Suspend 5 of your opponent's Digimon or Tamers. None of your opponent's Digimon can unsuspend in their next unsuspend phase. Then, this Digimon may attack.",
                "【登場時】【進化時】相手のデジモン/テイマー5体をレストさせる。次の相手のアクティブフェイズでは、相手のデジモン全てはアクティブにならない。その後、このデジモンでアタックできる。",
                "【登場時】【進化時】使對方5隻數碼寶貝/馴獸師休息。在下一個對方活動階段，對方全數數碼寶貝無法為活動狀態。之後，可使用此數碼寶貝進行攻擊。",
                "【登场时】【进化时】将对方的5只数码宝贝/驯兽师转换为休息状态。在下个对方的激活阶段中，对方的所有数码宝贝无法转换为活跃状态。此后，可以用此数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your opponent's security stack is removed from, trash 1 of their Option cards in the battle area. Then, delete 1 of their suspended Digimon or Tamers.",
                "【自分のターン】[ターンに1回]相手のセキュリティが減ったとき、バトルエリアの相手のオプションカード1枚を破棄する。その後、レスト状態の相手のデジモン/テイマー1体を消滅させる。",
                "【我方回合】［每回合1次］對方安全區卡片減少時，廢除對方1張戰鬥區的行動卡。之後，消滅對方1隻休息狀態的數碼寶貝/馴獸師。",
                "【我方的回合】[每回合1次]当对方的安防卡牌减少时，丢弃对方战斗区中的1张选项卡牌。此后，消灭对方1只休息状态的数码宝贝/驯兽师。",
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
                run: |ctx| suspend_five_then_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_five_then_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opponent_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN6: CardDef = CardDef {
        number: "T-G6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static BLUE6: CardDef = CardDef {
        number: "T-B6",
        name: "Blue6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_OPTION: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Main-phase helper that trashes the top of p1's security (fires SecurityRemoved).
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-ST",
        name: "Trashmon",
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
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop { player: 1, n: 1 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // DNA digivolve (green Lv.6 + blue Lv.6, cost 0) → [When Digivolving] suspends the opponent's
    // Digimon AND Tamer, marks all opponent Digimon skip-next-unsuspend, then declines the attack.
    #[test]
    fn dna_digivolve_suspends_and_marks_skip_unsuspend() {
        let reg = Registry::new(vec![&CARD, &GREEN6, &BLUE6, &FOE, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-G6"], false));
        g.players[0].battle.push(inst(2, &["T-B6"], false));
        g.players[0].hand = vec!["BT23-047".into()];
        g.players[0].deck = vec!["T-G6".into(); 3]; // §8-2-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        g.players[1].battle.push(inst(20, &["T-TAM"], false));
        g.players[1].security = vec![SecCard::down("T-FOE".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // 3 candidates < 5 → a forced pick of all 3 (do-what-you-can).
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                // The EndOfTurnAttack target pick: mode 0 = decline the optional attack.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        for &iid in &[10u32, 11, 20] {
            assert!(
                c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == iid as crate::Iid)
                    .is_some_and(|i| i.suspended),
                "opponent {iid} was suspended"
            );
        }
        let mut phase = c.clone();
        phase.turn = 1;
        phase.turn_count += 1;
        phase.phase = Phase::Unsuspend;
        for iid in [10, 11] {
            assert!(
                crate::state::restriction_active(&phase, &reg, iid, Restriction::Unsuspend),
                "opponent Digimon {iid} skips the phase"
            );
        }
        assert!(
            !crate::state::restriction_active(&phase, &reg, 20, Restriction::Unsuspend),
            "the Tamer is not restricted"
        );
    }

    // [On Play]: the identical suspend-5-then-attack body, driven via a hand play (into an EMPTY
    // battle area so it's legally payable — Examon's 15-cost play here needs high memory).
    #[test]
    fn on_play_suspends_and_marks_skip_unsuspend() {
        let reg = Registry::new(vec![&CARD, &FOE, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 15;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT23-047".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(20, &["T-TAM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        for &iid in &[10u32, 20] {
            assert!(
                c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == iid as crate::Iid)
                    .is_some_and(|i| i.suspended),
                "opponent {iid} was suspended"
            );
        }
        let mut phase = c.clone();
        phase.turn = 1;
        phase.turn_count += 1;
        phase.phase = Phase::Unsuspend;
        assert!(crate::state::restriction_active(
            &phase,
            &reg,
            10,
            Restriction::Unsuspend
        ));
        assert!(!crate::state::restriction_active(
            &phase,
            &reg,
            20,
            Restriction::Unsuspend
        ));
    }

    // [Your Turn][OPT]: the opponent's security is removed from → trash their battle-area Option,
    // then delete their suspended Digimon.
    #[test]
    fn security_removed_trashes_option_then_deletes_suspended() {
        let reg = Registry::new(vec![&CARD, &FOE, &OPP_OPTION, &SEC_TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["BT23-047"], false));
        g.players[0].battle.push(inst(5, &["T-ST"], false));
        g.players[1].battle.push(inst(30, &["T-OPT"], false)); // a placed battle-area Option
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // a suspended Digimon
        g.players[1].battle.push(inst(11, &["T-FOE"], false)); // unsuspended — not a delete candidate
        g.players[1].security = vec![SecCard::down("T-FOE".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 5 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&DELETE_PICK) {
                assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 30));
                assert!(e.game().players[1].trash.iter().any(|c| c == "T-OPT"));
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&30) {
                        e.answer_choice(Answer::Iids(vec![30]))
                    } else {
                        assert!(
                            !options.contains(&11),
                            "only SUSPENDED Digimon/Tamers are delete candidates"
                        );
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 30),
            "the battle-area Option left"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OPT".to_string()),
            "…to the trash (Q5314)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the unsuspended one stays"
        );
    }

    // §15-10 / §15-11-1: when a ＜Partition＞ slot has more than one specified card under the
    // host, WHICH one is played is the player's choice. Slot 0 is a non-qualifying filler, so the
    // second candidate is the THIRD slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_specified_card_partition_plays() {
        static PART_A1: CardDef = CardDef {
            number: "PBT23047A1",
            name: "PartmonA1",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_A2: CardDef = CardDef {
            number: "PBT23047A2",
            name: "PartmonA2",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_B: CardDef = CardDef {
            number: "PBT23047B",
            name: "Partmon7B",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_FILL: CardDef = CardDef {
            number: "PBT23047F",
            name: "Partmon7F",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        // A p1 [Main] Digimon that bounces p0's iid 1 — an opponent-effect, non-battle leave.
        static PART_BOUNCER: CardDef = CardDef {
            number: "PBT23047BNC",
            name: "Partbouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &PART_A1,
            &PART_A2,
            &PART_B,
            &PART_FILL,
            &PART_BOUNCER,
        ]);
        let mk = |iid: crate::Iid, cards: &[&str]| {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        };
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their effect makes the host leave
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 60;
        g.players[0].battle.push(mk(
            1,
            &[
                "PBT23047F",
                "PBT23047A1",
                "PBT23047A2",
                "PBT23047B",
                "BT23-047",
            ],
        ));
        g.players[1].battle.push(mk(20, &["PBT23047BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    options,
                    constraints,
                    min,
                    ..
                } if options.contains(&"PBT23047A1".to_string())
                    && options.contains(&"PBT23047A2".to_string()) =>
                {
                    candidates = options
                        .iter()
                        .filter(|card| {
                            card.as_str() == "PBT23047A1" || card.as_str() == "PBT23047A2"
                        })
                        .cloned()
                        .collect();
                    let chosen = options
                        .iter()
                        .position(|card| card == "PBT23047A2")
                        .unwrap();
                    e.answer_choice(Answer::Indices(
                        constraints.complete_selection(&[chosen], min).unwrap(),
                    ))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["PBT23047A1".to_string(), "PBT23047A2".to_string()],
            "both cards the slot admits were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT23047A2".to_string()]),
            "the specified card the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT23047A1".to_string()]),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT23047B".to_string()]),
            "the other slot's card was played too (＜Partition＞ is all-or-nothing)"
        );
    }

    #[test]
    fn whole_phase_lock_covers_later_board_arrivals() {
        let registry = crate::card_registry();
        for seat in [0, 1] {
            let mut game = crate::cards::common::choice_obligation_game(10, 100);
            for p in &mut game.players {
                p.deck = vec!["ST1-03".into(); 12];
            }
            game.players[0]
                .battle
                .push(Instance::new(1, vec!["BT3-057".into()]));
            game.players[0].hand.push("BT23-047".into());
            let mut engine = Engine::new(
                crate::cards::common::choice_obligation_seat(game, seat),
                &registry,
            );
            crate::cards::common::act_scripted(
                &mut engine,
                Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                },
                &[Answer::Number(0)],
            );
            // Explicit later-board fixture after the real effect resolved; not a claimed card-entry action.
            let mut later = engine.committed().clone();
            later.players[1 - seat].battle = vec![
                Instance::new(10, vec!["ST1-03".into()]).with_suspended(true),
                Instance::new(11, vec!["ST1-12".into()]).with_suspended(true),
            ];
            let mut engine = Engine::new(later, &registry);
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            assert!(
                engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended
            );
            assert!(
                !engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 11)
                    .unwrap()
                    .suspended
            );
        }
    }

    #[test]
    fn resting_selection_does_not_force_suspending_an_active_alternative() {
        use crate::card_deadline_test_support::{act, answer, mixed_suspension_game};
        let registry = crate::card_registry();
        for owner in 0..2 {
            let mut game = mixed_suspension_game(owner);
            game.players[1 - owner].battle[1] =
                crate::card_deadline_test_support::instance(11, &["ST1-03"]);
            game.players[owner].hand = vec![CARD.number.into()];
            for iid in 12..=15 {
                game.players[1 - owner].battle.push(
                    crate::card_deadline_test_support::instance(iid, &["ST5-02"])
                        .with_suspended(true),
                );
            }
            let mut engine = Engine::new(game, &registry);
            let mut result = act(
                &mut engine,
                &registry,
                Action::PlayFromHand {
                    player: owner,
                    idx: 0,
                },
            );
            assert_eq!(result, StepResult::AwaitDecision);
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref(),
                Some(&*SUSPEND5_PICK)
            );
            result = answer(
                &mut engine,
                &registry,
                Answer::Iids(vec![10, 12, 13, 14, 15]),
            );

            if result == StepResult::AwaitDecision {
                assert!(matches!(
                    engine.decision().unwrap().kind.selection_kind(),
                    DecisionKind::ChooseMode { .. }
                ));
                result = answer(&mut engine, &registry, Answer::Number(0));
            }
            assert_eq!(
                result,
                StepResult::Idle,
                "unexpected remaining decision: {:?}",
                engine.decision()
            );
            let active = engine.committed().players[1 - owner]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap();
            assert!(
                !active.suspended,
                "a legal resting target must not force a different active target"
            );
            assert!(
                engine.events().iter().all(|event| !matches!(
                    event,
                    crate::ClientEvent::SuspendChanged {
                        suspended: true,
                        ..
                    }
                )),
                "choosing an already-resting target creates no new suspension"
            );
            assert_eq!(engine.committed().turn, 1 - owner);
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .filter(|i| i.iid != 11)
                    .all(|i| i.suspended),
                "the next-phase restriction applies after all five suspensions were no-ops"
            );
        }
    }
}
