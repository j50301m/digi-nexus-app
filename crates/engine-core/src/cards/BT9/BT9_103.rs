//! BT9-103 Kongou（金剛） — Black Option, play cost 2.
//! Effect: [Main] Until the end of your opponent's turn, your opponent's Digimon with play costs of
//!         7 or less can't attack players, and cards can't be added to security stacks by your
//!         opponent's effects.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Both boxes share ONE run (`[Security]` = "Activate this card's [Main]
//! effect", M4):
//! - `[Main]` / `[Security]` emit TWO halves, both lasting "until the end of your opponent's turn"
//!   (`Duration::UntilNextTurn` for the attack half; the security-add lock resets at the locked
//!   player's turn handover). Half (a): "your opponent's Digimon with play costs of 7 or less can't
//!   attack players" — a continuous whole-side processing with a live qualification (§15-11-2-2):
//!   `Op::AddTimedPlayCostRestriction { max_play_cost: 7, AttackPlayers, UntilNextTurn }`, read on
//!   every check, so a Digimon entering later is covered. `AttackPlayers` is a strict subset of
//!   `Attack` (the Digimon may still attack a Digimon, §11-2-7). Half (b): "cards can't be added to
//!   security stacks by your opponent's effects" — `Op::SetOpponentCantAddSecurityByEffect { player:
//!   opp }`, where `opp = 1 - controller` (the LOCKED player is the Kongou controller's OPPONENT).
//!   Q1908: this applies regardless of card type/level (it is NOT limited to the ≤7 Digimon — that
//!   limit is only the attack half), the opponent's effects still RUN but the add is no-op'd, and a
//!   §13 security CHECK is never locked.

use crate::cards::prelude::*;

fn main_kongou(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![
        // (a) §15-11-2-2: a continuous whole-side processing — opponent Digimon with play cost ≤7,
        // including those that enter later, can't attack players until the end of their turn.
        Op::AddTimedPlayCostRestriction {
            controller: ctx.controller,
            max_play_cost: 7,
            restriction: Restriction::AttackPlayers,
            side: AuraSide::Opponent,
            duration: Duration::UntilNextTurn,
        },
        // (b) "cards can't be added to security by your opponent's effects" — the locked player is
        // the controller's opponent. Always emitted (Q1908: not limited to the ≤7 Digimon).
        Op::SetOpponentCantAddSecurityByEffect { player: opp },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-103",
    name: "金剛",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] Until the end of your opponent’s turn, your opponent’s Digimon with play costs of 7 or less can’t attack players, and cards can’t be added to security stacks by your opponent’s effects.",
                "【メイン】次の相手のターン終了まで、登場コスト7以下の相手のデジモン全てはプレイヤーにアタックできず、相手の効果でお互いのセキュリティは増やせない。",
                "【主要】在下一個對方回合結束前，對方全數登場消耗值7以下的數碼寶貝無法攻擊玩家，無法以對方的效果增加雙方安全區卡片。",
                "【主要】直到下个对方的回合结束为止，对方所有登场费用不高于7的数码宝贝无法攻击玩家，双方的安防卡牌无法因对方的效果而增加。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_kongou(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_kongou(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with play cost 7 (≤7 → restricted) and one with play cost 8 (not).
    static D7: CardDef = CardDef {
        number: "T-D7",
        name: "Sevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static D8: CardDef = CardDef {
        number: "T-D8",
        name: "Eightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: the ≤7 opponent Digimon can no longer attack the PLAYER (but the cost-8 one still can);
    // and the opponent's effect-driven security adds are locked. Asserted by observable behaviour
    // (a player-attack by the restricted Digimon is a no-op) + the lock field.
    #[test]
    fn main_restricts_le_7_and_locks_security_adds() {
        let reg = Registry::new(vec![&CARD, &BLACK, &D7, &D8]);
        let mut g = Game::new();
        g.turn = 0; // p0 (controller) uses the option on their turn; the lock targets p1
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-103".into()];
        g.players[0].battle.push(inst(1, "T-BLK")); // §4-22 colour source
        g.players[1].battle.push(inst(10, "T-D7")); // play cost 7 → restricted
        g.players[1].battle.push(inst(11, "T-D8")); // play cost 8 → not restricted
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::Idle, "no decisions — a pure board lock");
        // The security-add lock targets the opponent (p1).
        assert_eq!(
            e.committed().no_effect_security_adds_for,
            Some(1),
            "the opponent's effect-driven security adds are locked"
        );
        let c = e.committed();
        assert!(crate::restriction_active(
            c,
            &reg,
            10,
            Restriction::AttackPlayers
        ));
        assert!(!crate::restriction_active(
            c,
            &reg,
            11,
            Restriction::AttackPlayers
        ));
        // §15-11-2-2: the qualification is read live — a cost-7 Digimon entering later is covered.
        let mut later = c.clone();
        later.players[1].battle.push(inst(60, "T-D7"));
        later.players[1].battle.push(inst(61, "T-D8"));
        assert!(crate::restriction_active(
            &later,
            &reg,
            60,
            Restriction::AttackPlayers
        ));
        assert!(!crate::restriction_active(
            &later,
            &reg,
            61,
            Restriction::AttackPlayers
        ));
    }

    // The restricted cost-7 Digimon can't attack a PLAYER but can still attack a DIGIMON
    // (AttackPlayers is a strict subset of Attack). Driven on the opponent's turn so it may declare.
    #[test]
    fn restricted_digimon_cant_attack_player_but_can_attack_digimon() {
        let reg = Registry::new(vec![&CARD, &BLACK, &D7, &D8]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-103".into()];
        g.players[0].battle.push(inst(1, "T-BLK"));
        g.players[1].battle.push(inst(10, "T-D7")); // restricted opponent Digimon
        let mut e = Engine::new(g, &reg);
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        // Hand the turn to p1 so its restricted Digimon could attempt to attack.
        let mut g2 = e.committed().clone();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.memory = -3; // p1's turn: memory on p1's side (else §16-16 `turn_should_end` bars the attack)
        g2.players[1].battle[0].entered_turn = 0; // not summoning-sick
        let mut defender = inst(20, "T-D8"); // p0 has a Digimon to be attacked
        defender.suspended = true; // a Digimon target must be suspended to be attackable
        g2.players[0].battle.push(defender);
        g2.players[0].security = vec!["T-BLK".into(); 2];
        let mut e2 = Engine::new(g2, &reg);
        // Attack the PLAYER → restricted → a no-op (no security check).
        let r_player = e2.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(
            r_player,
            StepResult::Idle,
            "the restricted Digimon can't attack the player"
        );
        assert_eq!(
            e2.committed().players[0].security.len(),
            2,
            "no security was checked (the player-attack was blocked)"
        );
        // Attack a DIGIMON → still legal (proceeds to resolve).
        let r_digi = e2.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(20),
        });
        assert!(
            matches!(r_digi, StepResult::Idle | StepResult::AwaitDecision),
            "Digimon-vs-Digimon attacks remain legal"
        );
    }

    // The same split, driven so the attacks are provably gated by the RESTRICTION and not by
    // §16-16: memory sits on the CURRENT turn holder's (p1's) side, so the player-attack block
    // can only come from `Restriction::AttackPlayers`, and the Digimon-attack really resolves
    // (the 9000 DP restricted attacker loses the §14 battle to the 11000 DP defender).
    #[test]
    fn restriction_blocks_player_attack_while_a_real_digimon_attack_resolves() {
        let reg = Registry::new(vec![&CARD, &BLACK, &D7, &D8]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-103".into()];
        g.players[0].battle.push(inst(1, "T-BLK"));
        g.players[1].battle.push(inst(10, "T-D7")); // restricted opponent Digimon
        let mut e = Engine::new(g, &reg);
        e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        // Hand the turn to p1 with memory on p1's side (§16-16) so its attacks stay legal.
        let mut g2 = e.committed().clone();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.memory = -3;
        g2.players[1].battle[0].entered_turn = 0; // not summoning-sick
        let mut defender = inst(20, "T-D8");
        defender.suspended = true; // a Digimon target must be suspended to be attackable
        g2.players[0].battle.push(defender);
        g2.players[0].security = vec!["T-BLK".into(); 2];
        let mut e2 = Engine::new(g2, &reg);
        // Attack the PLAYER → blocked by the restriction alone → a no-op (no security check).
        let r_player = e2.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(
            r_player,
            StepResult::Idle,
            "the restricted Digimon can't attack the player"
        );
        assert_eq!(
            e2.committed().players[0].security.len(),
            2,
            "no security was checked (the player-attack was blocked)"
        );
        // Attack a DIGIMON → legal, and the battle really happens: 9000 loses to 11000.
        let r_digi = e2.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(20),
        });
        assert_eq!(r_digi, StepResult::Idle, "the Digimon attack resolved");
        let c = e2.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 9000 DP attacker lost the battle and was deleted (the attack really happened)"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 20),
            "the 11000 DP defender survived"
        );
    }

    // [Security]: the same lock fires when Kongou is hit as a security card. The controller is p1
    // (it's p1's security), so the lock targets p0 (p1's opponent = the attacker).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &BLACK, &D7]);
        let mut g = Game::new();
        g.turn = 0; // p0 attacks p1's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-BLK")); // p0 attacker
        g.players[0].battle.push(inst(10, "T-D7")); // p0's cost-7 Digimon → restricted by p1's [Security]
        g.players[1].security = vec!["BT9-103".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().no_effect_security_adds_for,
            Some(0),
            "the [Security] locked p0's effect-driven security adds"
        );
    }
}
