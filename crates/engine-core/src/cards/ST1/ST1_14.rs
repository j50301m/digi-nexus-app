//! ST1-14 Starlight Explosion（スターライトエクスプロージョン） — Red Option, play cost 2.
//! Effect: [Main] All of your Security Digimon get +7000 DP until the end of your
//!         opponent's next turn.
//! Security: [Security] All of your Security Digimon get +7000 DP for the turn.
//! Inherited: (none)
//!
//! Implemented (A5 + A3): "your Security Digimon" are buffed via
//! `Op::ModifySecurityDp` — a stack-wide DP modifier on the controller's security stack,
//! read in a §13-1-8-3 Security-Digimon battle. The `[Main]` lasts
//! `UntilEndOfOpponentsNextTurn`; the `[Security]` (defending) lasts `ThisTurn`.

use crate::cards::prelude::*;

/// `[Main]`: +7000 to your Security Digimon until the end of your opponent's next turn.
fn main_buff(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ModifySecurityDp {
        player: ctx.controller,
        delta: 7000,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

/// `[Security]`: +7000 to your Security Digimon for the turn.
fn sec_buff(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ModifySecurityDp {
        player: ctx.controller,
        delta: 7000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST1-14",
    name: "スターライトエクスプロージョン",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    effect_texts: &[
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
                "[Main] All of your Security Digimon get +7000 DP until the end of your opponent's next turn.",
                "【メイン】次の相手のターン終了時まで、自分のセキュリティデジモン全てのDPを+7000する。",
                "【主要】直到下一個對方回合結束為止，我方安全區數碼寶貝全體的DP值+7000。",
                "【主要】直到下个对方的回合结束时为止，我方所有安防数码宝贝的DP+7000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] All of your Security Digimon get +7000 DP for the turn.",
                "【セキュリティ】このターンの間、自分のセキュリティデジモン全てのDPを+7000する。",
                "【安全區】此回合內，我方安全區數碼寶貝全體的DP值+7000。",
                "【安防】本回合中，我方所有安防数码宝贝的DP+7000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_buff(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| sec_buff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATKR: CardDef = CardDef {
        number: "T-ATKR",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000), // weak: loses a Security-Digimon battle without the +7000
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SECD: CardDef = CardDef {
        number: "T-SECD",
        name: "Secdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000), // a Security Digimon: 3000 base, +7000 ⇒ 10000
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Red Tamer so p0 satisfies the Red Option's §4-22 color requirement.
    static TMR: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_buffs_security_digimon_for_a_security_battle() {
        // A5: p0 uses Starlight Explosion → p0's Security Digimon get +7000. On p1's turn
        // p1 attacks the player and reveals p0's 3000 Security Digimon: 3000+7000 = 10000
        // beats the 2000 checker → the checker is deleted.
        let reg = Registry::new(vec![&CARD, &ATKR, &SECD, &TMR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST1-14".into()];
        g.players[0].battle.push(on_field(99, "T-TMR")); // Red Tamer (§4-22 color req)
        g.players[0].security = vec!["T-SECD".into()]; // p0's Security Digimon (3000)
        g.memory = 10; // keep memory on p0's side (don't end the turn mid-test)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].security_buffs.len(), 1); // +7000 applied

        // Now p1 attacks p0 (the player); the 2000 checker hits p0's boosted Security
        // Digimon (10000) → the checker loses the Security-Digimon battle and is deleted.
        // (Set the turn to p1 and place p1's attacker.)
        let mut g2 = e.committed().clone();
        g2.turn = 1;
        g2.phase = Phase::Main;
        // On p1's turn, memory sits on p1's side (negative from p0's view) — the realistic state.
        // (Without this the §16-16 Blitz timing gate would treat p1's turn as already over.)
        g2.memory = -1;
        g2.players[1].battle.push(on_field(1, "T-ATKR")); // p1's 2000 checker
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(
            e2.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e2.committed().players[1].battle.len(), 0); // checker deleted by 10000 SD
        assert!(e2.committed().players[0].security.is_empty()); // SD trashed by the check
    }

    // effect[1] [Security]: when THIS card is itself the (only) checked security card, its own
    // body buffs the controller's Security Digimon for the turn — asserted directly via the
    // `security_buffs` state (the A5/A3 idiom this file's [Main] tests already use).
    #[test]
    fn security_buffs_security_digimon_for_the_turn() {
        let reg = Registry::new(vec![&CARD, &ATKR]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -1; // p1's side
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-ATKR")); // p1's checker
        g.players[0].security = vec!["ST1-14".into()]; // the only security card
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security_buffs.len(),
            1,
            "the +7000 buff was applied via [Security]"
        );
    }

    #[test]
    fn opponents_next_turn_duration_outlives_one_transition() {
        // A3: the [Main] +7000 lasts until the end of the OPPONENT's NEXT turn. Applied on
        // p0's own turn it survives p0's own end-of-turn transition (still present at the
        // start of p1's turn). It would expire at the end of p1's turn.
        let reg = Registry::new(vec![&CARD, &TMR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST1-14".into()];
        g.players[0].battle.push(on_field(99, "T-TMR")); // color req
        // Both turn draws need a card: an empty deck is a §1-2-3-2 loss at the draw phase, and a
        // decided game runs no further phase (§1-2-2).
        g.players[0].deck = vec!["T-TMR".into(); 2];
        g.players[1].deck = vec!["T-TMR".into(); 2];
        // Memory starts on p0's side (so the option is usable); paying its cost (2) pushes it to
        // −1 (p1's side), ending p0's turn. (A7 §16-16 forbids Main actions once memory has crossed.)
        g.memory = 1;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        // p0's turn ended (memory was on p1's side); the security buff survived the
        // transition (it expires only at the end of the opponent's NEXT turn).
        assert_eq!(e.committed().turn, 1);
        assert_eq!(e.committed().players[0].security_buffs.len(), 1); // still active

        // A3 lifecycle completion: advance through p1's (the opponent's NEXT) turn to its
        // end. Now the buff must be aged off — it lived for exactly one opponent turn.
        let mut g2 = e.committed().clone();
        g2.phase = Phase::Main;
        g2.memory = 1; // toward p0 → p1's (turn==1) end condition (`memory > 0`) is met
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(e2.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e2.committed().turn, 0); // handed back to p0
        assert_eq!(e2.committed().players[0].security_buffs.len(), 0); // expired
    }
}
