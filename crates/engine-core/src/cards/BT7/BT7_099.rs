//! BT7-099 Electric Rush（エレキラッシュ） — Yellow Option, play cost 2.
//! Effect: [Main] 1 of your Digimon gets +3000 DP for the turn. Then, if you have 3 security cards,
//!         unsuspend 1 of your Digimon.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - `[Main]` (`ActiveAt::Hand`): a mandatory labeled pick of 1 of your Digimon for +3000 DP this
//!   turn (`Op::ModifyDp`). Then "if you have 3 security cards" — read at this point (after the +DP
//!   pick) — unsuspend 1 of your Digimon (a second labeled pick). EXACTLY 3 (not "3 or more"): the
//!   wording is the printed §-condition "if you have 3 security cards". No candidate for either step
//!   ⇒ that step is a no-op (do-what-you-can).
//! - `[Security]`: `Op::ReturnThisSecurityCard` adds the revealed card to its owner's hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_099::DP_PICK;
use crate::decision::prompt::catalog::bt7_099::UNSUSPEND_PICK;

fn electric_rush(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "1 of your Digimon gets +3000 DP for the turn."
    if let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)? {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        unsuspend_at_three(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            unsuspend_at_three(ctx)
        }))
    }
}

fn unsuspend_at_three(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, if you have 3 security cards, unsuspend 1 of your Digimon." — EXACTLY 3.
    let has_three = ctx.game.security_len(ctx.controller) == 3;
    if has_three
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PICK)?
    {
        ops.push(Op::Unsuspend { iid: target });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT7-099",
    name: "エレキラッシュ",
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
                "[Main] 1 of your Digimon gets +3000 DP for the turn. Then, if you have 3 security cards, unsuspend 1 of your Digimon.",
                "【メイン】このターンの間、自分のデジモン1体のDPを+3000する。その後、自分のセキュリティが3枚のとき、自分のデジモン1体をアクティブにする。",
                "【主要】此回合內，我方1隻數碼寶貝的DP值+3000。之後，我方的安全區有3張卡片時，將我方1隻數碼寶貝置為活動狀態。",
                "【主要】本回合中，我方1只数码宝贝的DP+3000。此后，当我方持有3张安防卡牌时，将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| electric_rush(ctx),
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

    // A yellow Digimon on the user's field satisfies the §4-22 colour requirement for this yellow
    // Option and is the +DP / unsuspend target.
    static YOURS: CardDef = CardDef {
        number: "T-YOU",
        name: "Yoursmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        // A printed DP so a FILLER-topped field Digimon isn't trashed by the §17-1-3-2-1 DP-less sweep.
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base(security: usize) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-099".into()];
        g.players[0].security = vec!["T-FILL".into(); security];
        g
    }

    // [Main] with EXACTLY 3 security: +3000 DP to a Digimon AND unsuspend a suspended Digimon.
    #[test]
    fn main_buffs_and_unsuspends_with_three_security() {
        let reg = Registry::new(vec![&CARD, &YOURS, &FILLER]);
        let mut g = base(3);
        g.players[0].battle.push(inst(1, &["T-YOU"], true)); // suspended → unsuspend target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if guard == 2 {
                assert_eq!(
                    crate::effective_dp(e.game(), &reg, 1),
                    8000,
                    "DP bonus precedes unsuspend choice"
                );
            }
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000 + 3000,
            "+3000 DP for the turn"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "unsuspended"
        );
    }

    // [Main] with NOT exactly 3 security (here 2): only the +3000 DP happens, no unsuspend step.
    #[test]
    fn main_only_buffs_without_three_security() {
        let reg = Registry::new(vec![&CARD, &YOURS, &FILLER]);
        let mut g = base(2);
        g.players[0].battle.push(inst(1, &["T-YOU"], true)); // stays suspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 1), 5000 + 3000);
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "no unsuspend (≠3 sec)"
        );
    }

    // [Security]: the revealed card returns to its owner's hand.
    #[test]
    fn security_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"], false));
        g.players[0].security = vec!["BT7-099".into()];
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
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "BT7-099"),
            "added to its owner's hand from security"
        );
    }
}
