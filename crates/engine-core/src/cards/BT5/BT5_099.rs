//! BT5-099 Spiral Masquerade（スパイラルマスカレード） — Yellow Option, play cost 4.
//! Effect: [Main] For each Digimon you have in play, activate the effect below.
//!           ・1 of your opponent's Digimon gets -3000 DP for the turn.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - the `[Main]` body (shared with `[Security]`): count YOUR field Digimon N, then loop N labeled
//!   mandatory picks of "-3000 DP for the turn" on an opponent Digimon (the same target may be
//!   picked repeatedly → stacking, Q1374). Direct precedent: BT2-041 ShineGreymon. N is snapshot at
//!   activation (a pure-run read of the board before any op).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_099::DEBUFF_PICK;

fn main_body(ctx: &Ctx) -> RunResult {
    let n = ctx.all_digimons(Filter::your_digimon()).len();
    if n == 0 || ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    reduce_dp(ctx, n)
}

fn reduce_dp(ctx: &Ctx, remaining: usize) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    let ops = vec![Op::ModifyDp {
        iid: target,
        delta: -3000,
        duration: Duration::ThisTurn,
    }];
    if remaining == 1 {
        Ok(Outcome::Sequence(ops))
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            reduce_dp(ctx, remaining - 1)
        }))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT5-099",
    name: "スパイラルマスカレード",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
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
                "[Main] For each Digimon you have in play, activate the effect below.・1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【メイン】自分のデジモン1体ごとに、以下の効果を発揮する。・このターンの間、相手のデジモン1体のDPを-3000する。",
                "【主要】我方每有1隻數碼寶貝，發揮以下的效果。・此回合內，對方1隻數碼寶貝的DP值-3000。",
                "【主要】我方的场上每存在1只数码宝贝，发动1次以下效果。\n・本回合中，对方1只数码宝贝的DP-3000。",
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
                run: |ctx| main_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // box1 (Q1374): 2 of your Digimon → two -3000, both stackable onto one target = -6000.
    #[test]
    fn two_debuffs_stack_on_one_target() {
        static LOW: CardDef = CardDef {
            number: "T-LOW51",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        };
        for foe in [&FOE, &LOW] {
            let reg = Registry::new(vec![&CARD, &MINE, foe]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 1;
            g.memory = 4;
            g.players[0].battle.push(on_field(1, "T-MINE"));
            g.players[0].battle.push(on_field(2, "T-MINE")); // 2 of your Digimon
            g.players[0].hand = vec!["BT5-099".into()];
            g.players[1].battle.push(on_field(10, foe.number)); // 9000 DP
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            let mut picks = 0;
            while r == StepResult::AwaitDecision {
                assert_eq!(
                    crate::effective_dp(e.game(), &reg, 10),
                    (foe.dp.test_value() - 3000 * picks).max(0)
                );
                assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
                picks += 1;
                r = e.answer_choice(Answer::Iids(vec![10])); // both picks target iid 10
            }
            assert_eq!(picks, 2);
            assert_eq!(r, StepResult::Idle);
            if foe.number == FOE.number {
                assert_eq!(
                    crate::effective_dp(e.committed(), &reg, 10),
                    3000,
                    "9000 − 3000×2 = 3000"
                );
            } else {
                assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
            }
        }
    }

    // box #1 [Security]: activates the [Main] body from a security check — 1 of your Digimon → one
    // -3000 DP pick on the opponent (attacker).
    #[test]
    fn security_activates_main_body() {
        let reg = Registry::new(vec![&CARD, &MINE, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, "T-MINE")); // p0's own Digimon (n=1)
        g.players[1].battle.push(on_field(10, "T-FOE")); // the attacker
        g.players[0].security = vec!["BT5-099".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            6000,
            "9000 − 3000 from the security-triggered [Main] body"
        );
    }
}
