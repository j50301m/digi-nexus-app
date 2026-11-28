//! BT9-069 Baihumon（バイフーモン） — Black Digimon, Lv.6, DP 13000, play cost 13, Mega, [Holy Beast]/[Four
//! Sovereigns], Data.
//! Digivolve: Black Lv.5: Cost 5.
//! Effect: [When Digivolving] Unsuspend up to 2 Digimon and/or Tamers. Then, gain 1 memory for each
//!         of your opponent's unsuspended Digimon and Tamers.
//!         [End of Your Turn][Once Per Turn] For every 2 unsuspended Digimon and/or Tamers your
//!         opponent has in play, trash 1 card from the top of your opponent's security stack.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A: Q1858, Q1859, Q1860, Q1861.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_069::UNSUSPEND_PICK;

/// Q1858–Q1860: either player's Digimon or Tamers, in any combination.
fn digimon_or_tamer_candidates(ctx: &Ctx) -> Vec<Iid> {
    let mut pool = Vec::new();
    for __seat in 0..2usize {
        for inst in ctx.game.battle(__seat) {
            let ok = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer());
            if ok {
                pool.push(inst.iid());
            }
        }
    }
    pool
}

/// Current active opponent Digimon and Tamers, including those already active before this effect.
fn opponent_unsuspended_count(ctx: &Ctx) -> i32 {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|inst| {
            !inst.suspended()
                && top_card_def(ctx.game, ctx.registry, inst.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .count() as i32
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let pool = digimon_or_tamer_candidates(ctx);
    if !pool.is_empty() {
        let chosen = ctx.pick_from_iids_prompt(pool, 0, 2, &UNSUSPEND_PICK)?;
        if !chosen.is_empty() {
            return Ok(Outcome::then_sequence(
                Simultaneous::Unsuspend { targets: chosen }.into_ops(),
                |ctx, _| gain_per_active_opponent(ctx),
            ));
        }
    }
    gain_per_active_opponent(ctx)
}

fn gain_per_active_opponent(ctx: &Ctx) -> RunResult {
    let delta = opponent_unsuspended_count(ctx);
    Ok(if delta > 0 {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta,
        }])
    } else {
        Outcome::Nothing
    })
}

fn end_of_your_turn(ctx: &Ctx) -> RunResult {
    // [End of Your Turn]: only on the controller's turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // Q1861: total opponent unsuspended Digimon + Tamers / 2 (integer divide), NOT pairs.
    let count = opponent_unsuspended_count(ctx);
    let to_trash = (count / 2) as u8;
    if to_trash == 0 {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: to_trash,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-069",
    name: "バイフーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::FOUR_SOVEREIGNS,
    ],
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
                "[When Digivolving] Unsuspend up to 2 Digimon and/or Tamers. Then, gain 1 memory for each of your opponent's unsuspended Digimon and Tamers.",
                "【進化時】デジモンとテイマー2体までをアクティブにする。その後、アクティブ状態の相手のデジモンとテイマー1体ごとに、メモリー+1。",
                "【進化時】至多2隻數碼寶貝和馴獸師置為活動狀態。之後，對方每有1隻活動狀態的數碼寶貝和馴獸師，記憶體+1。",
                "【进化时】将最多2只数码宝贝和驯兽师转换为活跃状态。此后，对方场上每存在1只处于活跃状态的数码宝贝和驯兽师，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn][Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn][Once Per Turn] For every 2 unsuspended Digimon and/or Tamers your opponent has in play, trash 1 card from the top of your opponent’s security stack.",
                "【自分のターン終了時】[ターンに1回]アクティブ状態の相手のデジモンとテイマー2体ごとに、相手のセキュリティを上から1枚破棄する。",
                "【我方回合結束時】［每回合1次］對方每有2隻活動狀態的數碼寶貝和馴獸師，從對方安全區最上面廢除1張卡片。",
                "【我方的回合结束时】[每回合1次]对方场上每存在2只处于活跃状态的数码宝贝和驯兽师，丢弃对方安防区最上方的1张卡牌。",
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
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| end_of_your_turn(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OD",
        name: "OppD",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_T: CardDef = CardDef {
        number: "T-OT",
        name: "OppT",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 60;
        g
    }

    // [When Digivolving]: unsuspend 2 of the opponent's suspended Digimon/Tamer, then gain 1 memory
    // per opponent's unsuspended Digimon + Tamer (Q1858/1859/1860 — opponent cards are valid targets).
    #[test]
    fn unsuspend_opponent_then_gain_memory() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP_D, &OPP_T]);
        let mut g = base();
        g.players[0].battle.push(inst(1, "T-SRC", false));
        g.players[0].hand = vec!["BT9-069".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        // Opponent: a SUSPENDED Digimon + a SUSPENDED Tamer.
        g.players[1].battle.push(inst(10, "T-OD", true));
        g.players[1].battle.push(inst(11, "T-OT", true));
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision, "unsuspend pick (up to 2)");
        // Unsuspend both opponent cards (iids 10, 11).
        r = e.answer_choice(Answer::Iids(vec![10, 11]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle[0].suspended,
            "opponent Digimon unsuspended"
        );
        assert!(
            !c.players[1].battle[1].suspended,
            "opponent Tamer unsuspended"
        );
        // Net memory change for p0 = -5 (digivolve cost) + 2 (gain: 2 opponent unsuspended D/T) = -3.
        assert_eq!(
            start - crate::memory_from(c, 0),
            3,
            "5 paid − 2 gained = 3 net (gained 1 memory per opponent unsuspended D/T)"
        );
    }

    // [End of Your Turn]: opponent has 3 unsuspended Digimon + 1 unsuspended Tamer = 4 total →
    // 4/2 = 2 security cards trashed (Q1861 — total/2, not pairs).
    #[test]
    fn end_of_turn_trashes_count_over_two_security() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP_D, &OPP_T]);
        let mut g = base();
        g.turn = 0; // p0's turn; Pass flips at the genuine end.
        g.memory = 3; // deep on p0's side so Pass ends the turn immediately
        g.players[0].battle.push(inst(1, "BT9-069", false));
        // Opponent: 3 unsuspended Digimon + 1 unsuspended Tamer = 4 total.
        g.players[1].battle.push(inst(10, "T-OD", false));
        g.players[1].battle.push(inst(11, "T-OD", false));
        g.players[1].battle.push(inst(12, "T-OD", false));
        g.players[1].battle.push(inst(13, "T-OT", false));
        // Opponent security with 3 cards.
        g.players[1].security = vec!["T-OD".into(), "T-OD".into(), "T-OD".into()];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        // Pass to reach the genuine end of p0's turn → the [End of Your Turn] box fires.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            r = e.answer_choice(Answer::Bool(false)); // decline any incidental handover prompt
            guard += 1;
        }
        let c = e.committed();
        // 4 unsuspended opponent D/T → 4/2 = 2 security cards trashed.
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 2,
            "trashed total/2 = 2 opponent security cards (Q1861)"
        );
    }

    // Synthetic unsuspend prohibition; count the existing active foe, never the chosen failed one.
    #[test]
    fn failed_unsuspend_does_not_add_to_the_actual_active_count() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP_D, &OPP_T]);
        let mut g = base();
        g.players[0].battle.push(inst(1, SRC.number, false));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![SRC.number.into()];
        let mut blocked = inst(10, OPP_D.number, true);
        blocked.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Unsuspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(blocked);
        g.players[1].battle.push(inst(11, OPP_T.number, false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(e.committed().players[1].battle[0].suspended);
        assert_eq!(
            e.committed().memory,
            1,
            "5 - 5 + one actual active opponent"
        );
    }
    #[test]
    fn active_digimon_and_tamers_on_both_sides_remain_legal_unsuspend_targets() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP_D, &OPP_T]);
        for chosen in [vec![2, 3], vec![10, 11]] {
            let mut g = base();
            g.memory = 10;
            g.players[0].battle = vec![
                inst(1, SRC.number, false),
                inst(2, OPP_D.number, false),
                inst(3, OPP_T.number, false),
                inst(4, OPP_D.number, true),
                inst(5, OPP_T.number, true),
            ];
            g.players[1].battle = vec![
                inst(10, OPP_D.number, false),
                inst(11, OPP_T.number, false),
                inst(12, OPP_D.number, true),
                inst(13, OPP_T.number, true),
            ];
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![SRC.number.into(); 2];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(crate::legal_actions(&g, &reg).unwrap().contains(&action));
            let mut engine = Engine::new(g, &reg);
            assert_eq!(engine.act(action), StepResult::AwaitDecision);
            let decision = engine.decision().unwrap();
            let DecisionKind::ChooseDigimon {
                options, min, max, ..
            } = decision.kind.selection_kind()
            else {
                panic!("expected the optional two-target unsuspend choice");
            };
            assert_eq!((*min, *max), (0, 2));
            assert_eq!(*options, vec![1, 2, 3, 4, 5, 10, 11, 12, 13]);
            let answer = decision.kind.selected_answer(Answer::Iids(chosen));
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
            assert_eq!(engine.resume(answer), StepResult::Idle);
            let g = engine.committed();
            for player in &g.players {
                for instance in &player.battle {
                    assert_eq!(
                        instance.suspended,
                        [4, 5, 12, 13].contains(&instance.iid),
                        "choosing active cards does not unsuspend unchosen rested cards"
                    );
                }
            }
            assert_eq!(
                g.players[0].battle[0].stack().last().map(String::as_str),
                Some(CARD.number)
            );
            assert_eq!(
                g.memory, 7,
                "ten minus five evolution cost plus two active opponents"
            );
        }
    }

    #[test]
    fn state_selection_formal_baihumon_keeps_both_sides_and_counts_actual_active_cards() {
        use crate::state_selection_test_support::{input, instance};
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(
            registry
                .get("ST5-11")
                .expect("formal evolution source")
                .level,
            5
        );
        assert_eq!(
            registry.get("BT1-089").expect("formal Tamer").card_type,
            CardType::Tamer
        );
        for selected in [vec![2, 3], vec![10, 11], vec![12, 13], vec![]] {
            let mut game = base();
            game.memory = 10;
            game.players[0].battle = vec![
                instance(1, &["ST5-11"], false),
                instance(2, &["ST1-03"], false),
                instance(3, &["BT1-089"], false),
                instance(4, &["ST1-03"], true),
                instance(5, &["BT1-089"], true),
            ];
            game.players[1].battle = vec![
                instance(10, &["ST1-03"], false),
                instance(11, &["BT1-089"], false),
                instance(12, &["ST1-03"], true),
                instance(13, &["BT1-089"], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].deck = vec!["ST1-03".into(); 4];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                input(
                    &mut engine,
                    &registry,
                    Ok(Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1,
                    })
                ),
                StepResult::AwaitDecision
            );
            let decision = engine.decision().expect("actual unsuspend choice");
            let DecisionKind::ChooseDigimon {
                options, min, max, ..
            } = decision.kind.selection_kind()
            else {
                panic!("expected two-target selection");
            };
            assert_eq!(options, &vec![1, 2, 3, 4, 5, 10, 11, 12, 13]);
            assert_eq!((*min, *max), (0, 2));
            let answer = decision
                .kind
                .selected_answer(Answer::Iids(selected.clone()));
            assert_eq!(input(&mut engine, &registry, Err(answer)), StepResult::Idle);
            for player in &engine.committed().players {
                for field in &player.battle {
                    assert_eq!(
                        field.suspended,
                        [4, 5, 12, 13].contains(&field.iid) && !selected.contains(&field.iid),
                        "only a chosen rested target changes state"
                    );
                }
            }
            assert_eq!(
                engine.committed().memory,
                if selected.contains(&12) { 9 } else { 7 },
                "memory counts active opponents, including those already active"
            );
        }
    }
}
