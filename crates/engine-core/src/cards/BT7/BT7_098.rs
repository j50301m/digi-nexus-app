//! BT7-098 Ultra Turbulence（ウルトラタービュレンス） — Yellow Option, play cost 2.
//! Effect: [Main] 1 of your opponent's Digimon and all of your opponent's Security Digimon get -3000
//!         DP for the turn.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! Whole-card ownership: two boxes.
//! - `[Main]`: pick 1 opponent Digimon (skip the field-Digimon part if none) → `Op::ModifyDp { -3000,
//!   ThisTurn }`, AND debuff ALL of the OPPONENT's Security Digimon by -3000 for the turn
//!   (`Op::ModifySecurityDp { player: opponent, -3000, ThisTurn }` — lands on the stack cards, applied
//!   in the §13-1-8-3 Security-Digimon battle). The security debuff is UNCONDITIONAL (no pick); the
//!   field-Digimon -3000 is skipped only when the opponent has no battle-area Digimon. Q1666: a Security
//!   Digimon whose DP this reduces to 0 still BATTLES the checker (this is a DP modifier, not a
//!   rule-check delete) — the engine's `ModifySecurityDp` already applies only inside that battle, so no
//!   extra handling is needed.
//! - `[Security]`: "add this card to its owner's hand" — `Op::ReturnThisSecurityCard`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_098::DEBUFF_PICK;

fn main_debuff(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // 1 opponent Digimon -3000 (skip only if the opponent has no battle-area Digimon).
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -3000,
            duration: Duration::ThisTurn,
        });
    }
    // ALL of the opponent's Security Digimon -3000 for the turn (unconditional).
    let opponent = 1 - ctx.controller;
    ops.push(Op::ModifySecurityDp {
        player: opponent,
        delta: -3000,
        duration: Duration::ThisTurn,
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-098",
    name: "ウルトラタービュレンス",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] 1 of your opponent's Digimon and all of your opponent's Security Digimon get -3000 DP for the turn.",
                "【メイン】このターンの間、相手のデジモン1体と相手のセキュリティデジモン全てのDPを-3000する。",
                "【主要】此回合內，對方1隻數碼寶貝和對方安全區數碼寶貝全體的DP值-3000。",
                "【主要】本回合中，对方1只数码宝贝和对方所有安防数码宝贝的DP-3000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_debuff(ctx),
        }),
        // [Security]: add this card to its owner's hand.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Security Digimon whose DP gets debuffed so it loses to a weak checker.
    static SECDIGI: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000), // 4000 − 3000 = 1000 → loses to a 2000 checker
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static YELLOWFIELD: CardDef = CardDef {
        number: "T-YF",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: 1 opponent Digimon gets -3000 DP this turn.
    #[test]
    fn main_debuffs_one_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE, &YELLOWFIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-YF"], false)); // yellow field card (colour req)
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // 7000 target
        g.players[0].hand = vec!["BT7-098".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            4000,
            "7000 − 3000 = 4000 for the turn"
        );
    }

    // [Main]: the opponent's Security Digimon also get -3000, so a weak checker can win the §13-1-8-3
    // battle (Q1666: a Security Digimon at reduced DP still battles).
    #[test]
    fn main_debuffs_opponent_security_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE, &SECDIGI, &YELLOWFIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // p0: a yellow field card + a 2000 checker that will attack into p1's security.
        g.players[0].battle.push(inst(1, &["T-YF"], false)); // colour req + the checker
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // a field Digimon to satisfy the pick
        g.players[1].security = vec!["T-SEC".into()]; // 4000 Security Digimon → 1000 after -3000
        g.players[0].hand = vec!["BT7-098".into()];
        let mut e = Engine::new(g, &reg);
        // Use the Option: pick the opponent field Digimon; the security debuff is unconditional.
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // Now the 2000 checker attacks the player → reveals the 4000-base Security Digimon, which
        // battles at 4000 − 3000 = 1000 and LOSES to the 2000 checker (deleted from security).
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].security.is_empty(),
            "the debuffed Security Digimon (1000) lost the battle to the 2000 checker and left security"
        );
        // The checker (iid 1) survives the security battle (1000 < 2000).
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the checker survived"
        );
    }

    // [Security]: the revealed card is added to its owner's hand (not trashed).
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks; p0's revealed [Security] = this card
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FOE"], false));
        g.players[0].security = vec!["BT7-098".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT7-098"),
            "the card was added to hand"
        );
        assert_eq!(c.players[0].hand.len(), hand_before + 1);
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT7-098"),
            "added to hand, not trashed"
        );
    }
}
