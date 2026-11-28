//! BT6-103 Blasted Disaster（ブラステッドディザスター） — Green Option, play cost 6.
//! Effect: [Main] Suspend all of your opponent's Digimon. Then, gain 1 memory for each of your
//!         opponent's suspended Digimon.
//! Inherited: (none)
//! Security: [Security] Suspend 1 of your opponent's Digimon.
//!
//! - effect[0] `[Main]` (`ActiveAt::Hand`): suspend EVERY opponent field Digimon (`Op::Suspend` ×N,
//!   no pick), then gain 1 memory for each of the opponent's SUSPENDED Digimon. After the mass
//!   suspend, Then reads the actual suspended pool, including already suspended Digimon and
//!   excluding targets whose suspension failed. The count is not the number of newly suspended targets.
//! - effect[1] `[Security]`: a mandatory labeled pick of 1 opponent Digimon → `Op::Suspend`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_103::SECURITY_SUSPEND_PICK;

fn main_suspend_all_then_gain(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    if opps.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let ops = Simultaneous::Suspend { targets: opps }.into_ops();
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        let count = ctx
            .all_digimons(Filter::opponent_digimon().suspended(true))
            .len();
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: count as i32,
        }]))
    }))
}

fn security_suspend_one(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SECURITY_SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-103",
    name: "ブラステッドディザスター",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(6),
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
                "[Security] Suspend 1 of your opponent's Digimon.",
                "【セキュリティ】相手のデジモン1体をレストさせる。",
                "【安全區】使對方1隻數碼寶貝休息。",
                "【安防】将对方的1只数码宝贝转换为休息状态。",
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
                "[Main] Suspend all of your opponent's Digimon. Then, gain 1 memory for each of your opponent's suspended Digimon.",
                "【メイン】相手のデジモン全てをレストさせる。その後、レスト状態の相手のデジモン1体ごとに、メモリーを+1する。",
                "【主要】使對方全體數碼寶貝休息。之後，對方每有1隻休息狀態的數碼寶貝，記憶體+1。",
                "【主要】将对方所有的数码宝贝转换为休息状态。此后，对方场上每存在1只休息状态的数码宝贝，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_suspend_all_then_gain(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_suspend_one(ctx),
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
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // §4-22 colour source: a green Digimon for p0 so this green Option can be USED.
    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: suspend all 3 opp Digimon → gain 3 memory.
    #[test]
    fn main_suspends_all_and_gains_per_suspended() {
        let reg = Registry::new(vec![&CARD, &OPP, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // Deep on p0's side so paying the cost-6 Option (and gaining 3) never drives memory to the
        // opponent's side — otherwise the turn would hand over and p1's start-of-turn unsuspend would
        // un-suspend the very Digimon this Option just suspended.
        g.memory = 10;
        g.players[0].hand = vec!["BT6-103".into()];
        g.players[0].battle.push(stack_of(1, &["T-GRN"], false)); // green colour source for §4-22
        g.players[1].battle.push(stack_of(20, &["T-OPP"], false));
        g.players[1].battle.push(stack_of(21, &["T-OPP"], false));
        g.players[1].battle.push(stack_of(22, &["T-OPP"], true)); // already suspended — still counts
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.suspended),
            "all opp Digimon suspended"
        );
        assert_eq!(
            c.memory,
            10 - 6 + 3,
            "10 − 6 cost + 3 gain (1 per opp suspended Digimon)"
        );
    }

    // [Security]: suspend 1 opp Digimon.
    #[test]
    fn security_suspends_one() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0; // p0 attacks; p1's security resolves against p0
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["T-OPP"], false)); // p0 attacker
        g.players[0].battle.push(stack_of(2, &["T-OPP"], false)); // p0 target for the security suspend
        g.players[1].security = vec!["BT6-103".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            // The [Security] suspends 1 of the resolver's (p1's) opponent = p0's Digimon (iid 2).
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
    }
    #[test]
    fn failed_suspension_does_not_count_but_already_suspended_does() {
        let reg = Registry::new(vec![&CARD, &OPP, &GREEN]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0]
            .battle
            .push(stack_of(1, &[GREEN.number], false));
        let mut locked = stack_of(20, &[OPP.number], false);
        locked.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(locked);
        g.players[1].battle.push(stack_of(21, &[OPP.number], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 5, "10 - 6 + one actually suspended");
        assert!(!e.committed().players[1].battle[0].suspended);
        assert!(e.committed().players[1].battle[1].suspended);
    }
}
