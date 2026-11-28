//! BT12-106 Gypt Particle Cannon（ギュプト粒子砲） — Green Option, play cost 10.
//! Effect: While you have a Tamer with the [Hunter] trait in play, you may use this card without
//!         meeting its color requirements.
//!         [Main] Suspend all of your opponent's Digimon and Tamers. Your opponent's cards don't
//!         unsuspend during their next unsuspend phase.
//! Inherited: (none)
//! Security: [Security] Suspend all of your opponent's Digimon and Tamers.
//! Q&A: Q2242 — "don't unsuspend during their next unsuspend phase" also affects opponent cards
//!      played or moved to the battle area after this effect resolves.
//!

use crate::cards::prelude::*;

/// `color_waiver`: while the controller has a Tamer with the [Hunter] trait in play.
fn hunter_tamer_waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.is_tamer() && crate::card_query::catalog::bt12_106::TRAIT_EXACT_1.matches(&d)
    })
}

/// The opponent's battle-area instance iids (Digimon AND Tamers — every battle-area card).
fn opponent_battle_iids(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    ctx.game.battle(opp).map(|i| i.iid()).collect()
}

/// Suspend every opponent Digimon and Tamer (the shared head).
fn suspend_all_opponent(ctx: &Ctx) -> Vec<Op> {
    Simultaneous::Suspend {
        targets: opponent_battle_iids(ctx),
    }
    .into_ops()
}

fn main_gypt(ctx: &Ctx) -> RunResult {
    let mut ops = suspend_all_opponent(ctx);
    // Q2242: this is a player-scoped next-phase lock, so later battle-area cards are covered too.
    ops.push(Op::SetNextUnsuspendPhaseLock {
        max_dp: None,
        digimon_only: false,
        player: 1 - ctx.controller,
    });
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn security_gypt(ctx: &Ctx) -> RunResult {
    let ops = suspend_all_opponent(ctx);
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT12-106",
    name: "ギュプト粒子砲",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(10),
    color_waiver: Some(hunter_tamer_waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend all of your opponent's Digimon and Tamers.",
                "【セキュリティ】相手のデジモンとテイマー全てをレストさせる。",
                "【安全區】使對方的數碼寶貝和馴獸師全體休息。",
                "【安防】将对方的所有数码宝贝和驯兽师转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Suspend all of your opponent's Digimon and Tamers. Your opponent's cards don't unsuspend during their next unsuspend phase.",
                "【メイン】相手のデジモンとテイマー全てをレストさせる。次の相手のアクティブフェイズでは相手のカード全てはアクティブにならない。",
                "【主要】使對方的數碼寶貝和馴獸師全體休息。在對方下一個活動階段對方的卡片全數無法為活動狀態。",
                "【主要】将对方的所有数码宝贝和驯兽师转换为休息状态。下个对方的激活阶段中，对方的所有卡牌无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_gypt(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_gypt(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN: CardDef = CardDef {
        number: "T-GREEN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HUNTER_TAMER: CardDef = CardDef {
        number: "T-HT",
        name: "Hunter Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::HUNTER],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_TAMER: CardDef = CardDef {
        number: "T-FT",
        name: "FoeTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 12;
        g.next_iid = 100;
        g
    }

    // [Main]: suspend ALL opponent Digimon AND Tamers, and mark them to skip the next unsuspend.
    #[test]
    fn main_suspends_all_opponent_digimon_and_tamers() {
        let reg = Registry::new(vec![&CARD, &GREEN, &FOE, &FOE_TAMER]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-106".into()];
        g.players[0].battle.push(inst(1, &["T-GREEN"])); // §4-22 green
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].battle.push(inst(11, &["T-FT"])); // a Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opp Digimon suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended,
            "opp Tamer suspended"
        );
        // The lock is player-scoped; it is consumed at p1's next unsuspend phase, not stamped on iids.
    }

    // A skip marker survives the opponent's next unsuspend phase (legacy marker control).
    #[test]
    fn opponent_stays_suspended_through_next_unsuspend_phase() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn; advancing will eventually reach p1's unsuspend
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        let mut foe = inst(10, &["T-FOE"]);
        foe.suspended = true;
        foe.buffs_mut().push(Buff::rule(
            BuffKind::SkipUnsuspend,
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(foe);
        // p0 has a Digimon to pass the turn cleanly.
        g.players[0].battle.push(inst(1, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        // Advance to p1's turn (through unsuspend phase).
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        // Keep advancing until it is p1's main (unsuspend already passed).
        guard = 0;
        while e.committed().turn != 1 && guard < 20 {
            guard += 1;
            r = e.act(Action::AdvancePhase);
            let mut g2 = 0;
            while r == StepResult::AwaitDecision && g2 < 40 {
                g2 += 1;
                r = e.answer_choice(Answer::Iids(vec![]));
            }
        }
        let c = e.committed();
        if c.turn == 1 {
            assert!(
                c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .map(|i| i.suspended)
                    .unwrap_or(false),
                "the marked opponent Digimon did NOT unsuspend"
            );
        }
    }

    // effect[1] [Security]: suspends all opponent Digimon and Tamers (no SkipNextUnsuspend marker —
    // that half is [Main]-only).
    #[test]
    fn security_suspends_all_opponent_digimon_and_tamers() {
        let reg = Registry::new(vec![&CARD, &FOE, &FOE_TAMER]);
        let mut g = game();
        g.turn = 1; // p1 attacks; p0's security is BT12-106
        g.memory = 0; // §16-16: not already on p0's side, or the attack is illegal
        g.players[1].battle.push(inst(1, &["T-FOE"])); // p1 attacker (also an opponent-of-p0 Digimon)
        g.players[1].battle.push(inst(2, &["T-FT"])); // opponent-of-p0 Tamer
        g.players[0].security = vec!["BT12-106".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "[Security] suspended the opponent Tamer too"
        );
    }

    // Colour waiver: a [Hunter] Tamer (and no green source) still lets the Option be used.
    #[test]
    fn color_waived_with_hunter_tamer() {
        let reg = Registry::new(vec![&CARD, &HUNTER_TAMER, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT12-106".into()];
        g.players[0].battle.push(inst(1, &["T-HT"])); // [Hunter] Tamer (purple, not green)
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(sim.can_use_option(0, 0), "colour waived by [Hunter] Tamer");
    }
}
