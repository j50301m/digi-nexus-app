//! BT20-032 Bulkmon（バルクモン） — Digimon / Yellow·Green (DUAL) / Lv.4 / DP 6000 / play cost 6 / Champion /
//!   Vaccine / [Dragonkin]/[Abadin Electronics]/[SEEKERS].
//! Digivolve: Purple Lv.3: Cost 3 / Green Lv.3: Cost 3 (the digivolve-requirement colours are
//!   PURPLE/GREEN — a cross-colour DUAL, distinct from the card's yellow·green identity; §4-24 two
//!   single-colour OR lines, NEVER `colors:&[Purple,Green]`).
//! [Special Digivolution Condition] [Digivolve] [Pulsemon] or Lv.3 w/[SEEKERS] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] If you have 3 or more security cards, you may add your top security
//!     card to the hand. Then, if you have 2 or fewer security cards, ＜Recovery +1 ≪Deck≫＞.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1
//!     memory.
//! [Security] (none)
//! Q&A: Q4325 — the inherited can't activate when the opponent's Digimon and the Digimon carrying this
//!   are deleted at the SAME timing (the carrier didn't survive → `WhenWinningBattle` doesn't fire).
//!
//! - DUAL: the card's colours are yellow·green, but its digivolve line is PURPLE·GREEN (two single-colour
//!   OR lines — purple Lv.3 cost 3 AND green Lv.3 cost 3, NEVER `colors:&[Purple,Green]`).
//! - special digivolve line `[Pulsemon] or Lv.3 w/[SEEKERS] trait: Cost 2` — a `name_exact: "パルスモン"`
//!   bare-bracket Lv.3 line PLUS a colourless Lv.3 `traits: ["シーカーズ"]` line, both cost 2.
//! - effect[0]/[1] share a body: optionally take the top security at >=3, then independently
//!   check the actual security count for Recovery. Taking from 3 leaves 2, so both can apply.
//! - inherited `[All Turns][OPT]` `When::WhenWinningBattle` (BT20-029 idiom): on a battle deletion of an
//!   opponent's Digimon by THIS Digimon, gain 1 memory. The `WhenWinningBattle` trigger only fires when
//!   the carrier survived the battle (Q4325 satisfied for free).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_032::ADD_GATE;

/// Resolve the optional take before checking the independent Recovery condition.
fn security_branch(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let sec = ctx.game.security_len(p);
    if sec >= 3 && ctx.pick_yesno_prompt(&ADD_GATE)? {
        return Ok(Outcome::then_sequence(
            vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Security,
                indices: vec![sec - 1],
            }],
            |ctx, _taken| recover_if_two_or_fewer(ctx),
        ));
    }
    recover_if_two_or_fewer(ctx)
}

fn recover_if_two_or_fewer(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.security_len(ctx.controller) <= 2 {
        Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }])
    } else {
        Outcome::Nothing
    })
}

/// inherited `[All Turns][OPT]` `When::WhenWinningBattle`: this Digimon deleted an opponent's Digimon
/// in battle → gain 1 memory.
fn inherited_battle_delete_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-032",
    name: "バルクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // DUAL digivolve requirement = two single-colour OR lines: PURPLE/GREEN Lv.3 cost 3.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Pulsemon] (bare-bracket exact name): Cost 2.
        DigivolveReq {
            cost: 2,
            name_exact: Some("パルスモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[SEEKERS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["シーカーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DRAGONKIN,
        crate::TypeTrait::ABADIN_ELECTRONICS,
        crate::TypeTrait::SEEKERS,
    ],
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
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1 memory.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、メモリー+1。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，記憶體+1。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，内存值+1。",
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
                "[On Play] [When Digivolving] If you have 3 or more security cards, you may add your top security card to the hand. Then, if you have 2 or fewer security cards, ＜Recovery +1 ≪Deck≫＞.",
                "【登場時】【進化時】自分のセキュリティが3枚以上なら、自分のセキュリティを上から1枚手札に加えられる。その後、自分のセキュリティが2枚以下なら、≪リカバリー+1《デッキ》≫。",
                "【登場時】【進化時】若我方安全區卡片有3張以上，可以從我方安全區最上面將1張卡片加入手牌。之後，若我方安全區卡片在2張以下，《復活+1《卡組》》。",
                "【登场时】【进化时】若我方持有3张或更多的安防卡牌，则可以将我方安防区最上方的1张卡牌加入手牌。此后，若我方持有的安防卡牌不多于2张，则《恢复+1〈卡组〉》。",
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
                run: |ctx| security_branch(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_branch(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_battle_delete_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GRN3: CardDef = CardDef {
        number: "T-G3",
        name: "Grn3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SECCARD: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_lines_are_purple_green_plus_pulsemon_seekers_special() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "DUAL = single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("パルスモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["シーカーズ"] && r.cost == 2)
        );
    }

    // [When Digivolving]: taking from three leaves two, so Recovery follows.
    #[test]
    fn with_three_security_adds_top_to_hand_then_recovers() {
        let reg = Registry::new(vec![&CARD, &GRN3, &SECCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G3"])); // a green Lv.3 source
        g.players[0].hand = vec!["BT20-032".into()];
        g.players[0].deck = vec!["T-SEC".into(), "T-SEC".into()]; // §8-1-3 draw, then Recovery
        // security bottom→top: index 0 = bottom, index 2 = top (the one added).
        g.players[0].security = vec!["T-G3".into(), "T-G3".into(), "T-SEC".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // add the top security card
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SEC"),
            "top security added to hand"
        );
        assert_eq!(
            c.players[0].security.len(),
            3,
            "take reduced security to two, then Recovery restored it"
        );
    }

    // box0 [On Play] (same body as box1): with ≥3 security, optionally add the top security card to
    // hand, via a real play (not a digivolve).
    #[test]
    fn on_play_with_three_security_adds_top_to_hand() {
        let reg = Registry::new(vec![&CARD, &SECCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-032".into()];
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SEC"),
            "top security added to hand"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "empty deck cannot recover after the take"
        );
    }

    // [On Play] with ≤2 security: the add branch is skipped (count < 3); ＜Recovery +1 ≪Deck≫＞ fires.
    #[test]
    fn with_two_security_recovers_no_add() {
        let reg = Registry::new(vec![&CARD, &GRN3, &SECCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G3"]));
        g.players[0].hand = vec!["BT20-032".into()];
        g.players[0].deck = vec!["T-SEC".into(), "T-SEC".into()]; // §8-1-3 draw first, then Recovery
        g.players[0].security = vec!["T-G3".into(), "T-G3".into()]; // exactly 2 → Recovery
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // No add gate is ever offered (count < 3); only the digivolve draw etc.
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            3,
            "＜Recovery +1＞ added a security card (2 → 3)"
        );
    }

    // Inherited [All Turns][OPT]: Bulkmon buried under a winner → on a battle deletion of an opponent,
    // gain 1 memory.
    #[test]
    fn inherited_gains_memory_on_battle_delete() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-032", "T-HOST"])); // Bulkmon buried, 9000 winner on top
        let mut foe = inst(10, &["T-FOE"]); // weak (will be deleted)
        foe.suspended = true; // §A-11: only a SUSPENDED opponent Digimon is a legal attack target
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp deleted in battle"
        );
        assert!(
            crate::memory_from(c, 0) >= 1,
            "gained 1 memory from the inherited box"
        );
    }
    #[test]
    fn real_play_and_digivolve_recheck_security_after_take() {
        let reg = Registry::new(
            ["BT20-032", "ST4-03", "ST1-02", "ST1-03", "ST1-04"]
                .into_iter()
                .map(|n| crate::cards::card(n).unwrap())
                .collect(),
        );
        for digivolve in [false, true] {
            for security in [0, 2, 3, 4] {
                for take in [false, true] {
                    let mut g = Game::new();
                    g.turn = 0;
                    g.phase = Phase::Main;
                    g.turn_count = 4;
                    g.memory = 10;
                    g.next_iid = 30;
                    g.players[0].hand = vec!["BT20-032".into()];
                    g.players[0].security = vec!["ST1-03".into(); security];
                    g.players[0].deck = vec!["ST1-02".into(), "ST1-04".into(), "ST1-02".into()];
                    let action = if digivolve {
                        g.players[0].battle.push(inst(1, &["ST4-03"]));
                        Action::Digivolve {
                            player: 0,
                            hand_idx: 0,
                            target: 1,
                        }
                    } else {
                        Action::PlayFromHand { player: 0, idx: 0 }
                    };
                    let mut e = Engine::new(g, &reg);
                    assert!(
                        crate::legal_actions(e.committed(), &reg)
                            .expect("board query settles")
                            .contains(&action)
                    );
                    let result = e.act(action);
                    let taken = security >= 3 && take;
                    if security >= 3 {
                        assert_eq!(result, StepResult::AwaitDecision);
                        assert!(matches!(e.decision().unwrap().kind, DecisionKind::YesNo));
                        assert_eq!(e.game().players[0].security.len(), security);
                        assert_eq!(e.answer_choice(Answer::Bool(take)), StepResult::Idle);
                    } else {
                        assert_eq!(result, StepResult::Idle);
                    }
                    let after_take = security - usize::from(taken);
                    let recovered = after_take <= 2;
                    let c = e.committed();
                    assert_eq!(
                        c.players[0].security.len(),
                        after_take + usize::from(recovered)
                    );
                    assert_eq!(
                        c.players[0].deck.len(),
                        3 - usize::from(digivolve) - usize::from(recovered)
                    );
                    assert_eq!(
                        c.players[0]
                            .hand
                            .iter()
                            .filter(|c| c.as_str() == "ST1-03")
                            .count(),
                        usize::from(taken)
                    );
                    if recovered {
                        assert_eq!(
                            c.players[0].security.last().unwrap(),
                            if digivolve { "ST1-04" } else { "ST1-02" }
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("パルスモン"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 2);
    }
}
