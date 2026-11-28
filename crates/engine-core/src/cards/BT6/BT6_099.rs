//! BT6-099 Acid Injection（アシッドインジェクション） — Yellow Option, play cost 1.
//! Effect: [Main] Trash the top card of your security stack. Then, 1 of your opponent's Digimon gets
//!         -5000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - effect[0] `[Main]` (`ActiveAt::Hand`): trash the top of YOUR OWN security (`Op::TrashSecurityTop
//!   { player: controller, n: 1 }` — a no-op with 0 security), then -5000 DP to 1 opponent Digimon.
//!   Q1485: the DP-reduction half occurs EVEN WITH 0 security to trash, so the two ops are
//!   independent (the trash never gates the debuff).
//! - effect[1] `[Security]`: add the revealed card to its owner's hand (`Op::ReturnThisSecurityCard`,
//!   M3) — not trashed by the §13 check.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_099::DP_PICK;

fn main_body(ctx: &Ctx) -> RunResult {
    // "Trash the top card of your security stack." — your OWN security (no-op with 0 cards).
    Ok(Outcome::then_sequence(
        vec![Op::TrashSecurityTop {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _| reduce_dp(ctx),
    ))
}

fn reduce_dp(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, 1 of your opponent's Digimon gets -5000 DP" — Q1485: happens regardless of the trash.
    if let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -5000,
            duration: Duration::ThisTurn,
        });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-099",
    name: "アシッドインジェクション",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(1),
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
                "[Main] Trash the top card of your security stack. Then, 1 of your opponent's Digimon gets -5000 DP for the turn.",
                "【メイン】自分のセキュリティを上から1枚破棄する。その後、このターンの間、相手のデジモン1体のDPを-5000する。",
                "【主要】從我方安全區最上面廢除1張卡片。之後，在這個回合，對方1隻數碼寶貝的DP值-5000。",
                "【主要】丢弃我方安防区最上方的1张卡牌。此后，本回合中，对方1只数码宝贝的DP-5000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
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

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A YELLOW Digimon on the user's field satisfies the §4-22 colour requirement for this Yellow Option.
    static USER_YELLOW: CardDef = CardDef {
        number: "T-UYEL",
        name: "Useryellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: trash own security top + -5000 DP (6000 → 1000, survives).
    #[test]
    fn main_trashes_security_and_reduces_dp() {
        let reg = Registry::new(vec![&CARD, &OPP, &USER_YELLOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT6-099".into()];
        g.players[0].battle.push(stack_of(1, &["T-UYEL"])); // §4-22: a yellow Digimon to use the yellow Option
        g.players[0].security = vec!["T-OPP".into(), "T-OPP".into()]; // 2 → 1 after trash
        g.players[1].battle.push(stack_of(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.game().players[0].security.len(),
            1,
            "trash precedes DP choice"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "own security top trashed");
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            6000 - 5000,
            "-5000 DP applied"
        );
    }

    // Q1485: with 0 security, the trash no-ops but the -5000 DP still happens.
    #[test]
    fn dp_reduction_happens_with_zero_security() {
        let reg = Registry::new(vec![&CARD, &OPP, &USER_YELLOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT6-099".into()];
        g.players[0].battle.push(stack_of(1, &["T-UYEL"])); // §4-22: a yellow Digimon to use the yellow Option
        g.players[0].security = vec![]; // none
        g.players[1].battle.push(stack_of(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            6000 - 5000,
            "the debuff still applies (Q1485)"
        );
    }

    // [Security]: add this card to its owner's hand (not trashed).
    #[test]
    fn security_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(stack_of(1, &["T-OPP"]));
        g.players[0].security = vec!["BT6-099".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT6-099"),
            "returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT6-099"),
            "not trashed"
        );
    }
}
