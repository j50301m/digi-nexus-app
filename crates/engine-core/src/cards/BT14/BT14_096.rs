//! BT14-096 Blooming of Sincerity（純真の開花） — Option / Green / play 3
//! [Effect]
//!   [Main] Suspend 1 of your opponent's Digimon. Then, if you have a Tamer with [Mimi Tachikawa] in
//!     its name, 1 of your opponent's Digimon doesn't unsuspend until the end of their turn.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect. Then, add this card to the hand.
//! Q&A: Q2472 the "doesn't unsuspend" is locked at activation — if your [Mimi Tachikawa] later leaves,
//!   the targeted Digimon STILL doesn't unsuspend (`Op::Restrict { Restriction::Unsuspend }` until their
//!   turn ends is applied once and no longer reads the board).

use crate::card_query::catalog::bt14_096 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_096::NO_UNSUSPEND_PICK;
use crate::decision::prompt::catalog::bt14_096::SUSPEND_PICK;

/// A battle-area Tamer with [Mimi Tachikawa] in its name.
fn controls_mimi(ctx: &Ctx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.is_tamer() && d.matches_name(&query::NAME_CONTAINS_1)
    })
}

fn main_suspend_then_lock(ctx: &Ctx) -> RunResult {
    suspend_then_lock(ctx, false)
}

fn security_activate_main_add_self(ctx: &Ctx) -> RunResult {
    suspend_then_lock(ctx, true)
}

fn suspend_then_lock(ctx: &Ctx, return_security: bool) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            move |ctx, _| lock_then_return(ctx, return_security),
        ));
    }
    lock_then_return(ctx, return_security)
}

fn lock_then_return(ctx: &Ctx, return_security: bool) -> RunResult {
    let mut ops = Vec::new();
    if controls_mimi(ctx)
        && let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &NO_UNSUSPEND_PICK)?
    {
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        });
    }
    if return_security {
        ops.push(Op::ReturnThisSecurityCard);
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT14-096",
    name: "純真の開花",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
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
                "[Security] Activate this card's [Main] effect. Then, add this card to the hand.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。その後、このカードを手札に加える。",
                "【安全區】發揮此張卡片的【主要】效果。之後，將這張卡片加入手牌。",
                "【安防】发动此卡牌的【主要】效果。此后，此卡牌加入手牌。",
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
                "[Main] Suspend 1 of your opponent's Digimon. Then, if you have a Tamer with [Mimi Tachikawa] in its name, 1 of your opponent's Digimon doesn't unsuspend until the end of their turn.",
                "【メイン】相手のデジモン1体をレストさせる。その後、名称に「太刀川ミミ」を含む自分のテイマーがいるなら、相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
                "【主要】使對方1隻數碼寶貝休息。之後，若場上存在我方名稱包含「太刀川美美」的馴獸師，在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
                "【主要】将对方的1只数码宝贝转换为休息状态。此后，若我方场上存在名称中包含“太刀川美美”的驯兽师，则直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_suspend_then_lock(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_activate_main_add_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MIMI: CardDef = CardDef {
        number: "T-MIMI",
        name: "太刀川ミミ",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GRN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] with Mimi: suspend 1 opp, then lock 1 opp from unsuspending.
    #[test]
    fn main_suspends_then_locks_with_mimi() {
        let reg = Registry::new(vec![&CARD, &MIMI, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-MIMI")); // Mimi (also green §4-22 colour)
        g.players[0].hand = vec!["BT14-096".into()];
        g.players[1].battle.push(inst(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut picks = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    if picks == 1 {
                        assert!(e.game().players[1].battle[0].suspended);
                    }
                    picks += 1;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(foe.suspended, "the opponent Digimon was suspended");
        // The unsuspend lock rode with the return; verify the restriction exists now.
        assert!(
            foe.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
            "the opp Digimon carries the don't-unsuspend marker"
        );
    }

    // [Main] without Mimi: only the suspend happens (no lock).
    #[test]
    fn main_without_mimi_only_suspends() {
        let reg = Registry::new(vec![&CARD, &GRN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-GRN")); // green §4-22 colour (NOT Mimi)
        g.players[0].hand = vec!["BT14-096".into()];
        g.players[1].battle.push(inst(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let foe = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert!(foe.suspended, "suspended");
        assert!(
            !foe.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
            "without Mimi, no don't-unsuspend marker"
        );
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK96",
        name: "Attackmon96",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [Security]: activate the [Main] effect, then add this card to the hand.
    #[test]
    fn security_activates_main_then_returns_to_hand() {
        for with_mimi in [false, true] {
            let reg = Registry::new(vec![&CARD, &ATTACKER, &MIMI]);
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 0;
            g.next_iid = 50;
            g.players[1].battle.push(inst(1, "T-ATK96"));
            g.players[1].battle.push(inst(2, "T-ATK96")); // another opp Digimon, not the attacker
            g.players[0].security = vec!["BT14-096".into()];
            if with_mimi {
                g.players[0].battle.push(inst(3, "T-MIMI"));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            let mut picks = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { .. } => {
                        if picks == 1 {
                            assert!(
                                e.game().players[1]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid == 2)
                                    .unwrap()
                                    .suspended
                            );
                            assert!(e.game().players[0].hand.is_empty());
                        }
                        picks += 1;
                        e.answer_choice(Answer::Iids(vec![2]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert!(
                c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .is_some_and(|i| i.suspended),
                "the [Security] activation suspended a chosen opp Digimon"
            );
            assert!(
                c.players[0].hand.iter().any(|x| x == "BT14-096"),
                "returned to the hand"
            );
            assert_eq!(picks, if with_mimi { 2 } else { 1 });
            assert_eq!(
                c.players[0]
                    .hand
                    .iter()
                    .filter(|c| *c == "BT14-096")
                    .count(),
                1
            );
        }
    }
}
