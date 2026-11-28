//! EX7-069 Wind Slicer（ウィンドスライサー） — Green Option, play cost 2, [LIBERATOR].
//! [Effect]
//!   [Main] You may suspend 1 level 6 or lower Digimon. If this effect suspended your Digimon, 1 of
//!     your Digimon unsuspends.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effects.
//!
//! References: §1-3-3, §13.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_069::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex7_069::SUSPEND_PICK;
use crate::decision::prompt::catalog::ex7_069::UNSUSPEND_PICK;

/// `[Main]`/`[Security]` (shared): may suspend 1 level-≤6 Digimon; if it suspended YOUR Digimon,
/// unsuspend 1 of your Digimon.
fn main_body(ctx: &ActivationCtx) -> RunResult {
    // "You may suspend 1 level 6 or lower Digimon." — single optional labeled gate + mandatory pick.
    let candidates = ctx.all_digimons(Filter::any_digimon().max_level(6));
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::any_digimon().max_level(6), false, &SUSPEND_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        let yours = effect_suspends_your_digimon(ctx, target.clone());
        Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid: target }],
            move |ctx, applied| {
                if !yours || !applied.took_effect(0) {
                    return Ok(Outcome::Nothing);
                }
                // The recipient is read after the suspend; the just-suspended Digimon is eligible.
                Ok(
                    match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PICK)? {
                        Some(iid) => Outcome::Sequence(vec![Op::Unsuspend { iid }]),
                        None => Outcome::Nothing,
                    },
                )
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-069",
    name: "ウィンドスライサー",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "[Security] Activate this card's [Main] effects.",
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
                "[Main] You may suspend 1 level 6 or lower Digimon. If this effect suspended your Digimon, 1 of your Digimon unsuspends.",
                "【メイン】Lv.6以下のデジモン1体をレストできる。この効果で自分のデジモンがレストしたなら、自分のデジモン1体をアクティブにする。",
                "【主要】1隻Lv.6以下的數碼寶貝可以休息。若我方數碼寶貝因此效果休息，將我方1隻數碼寶貝置為活動狀態。",
                "【主要】可以将1只等级不高于Lv.6的数码宝贝转换为休息状态。若通过此效果将我方的数码宝贝转换为休息状态，则将我方的1只数码宝贝转换为活跃状态。",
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
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7), // > 6 → not a suspend target
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTAM",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static NO_SUSPEND: CardDef = CardDef {
        number: "T-NOSUS",
        name: "Nosusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Restrict(Restriction::Suspend)]
            }),
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: suspend an OPPONENT Digimon → the "your Digimon" clause does NOT fire (no unsuspend).
    #[test]
    fn suspend_opponent_does_not_unsuspend() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-MINE"], true)); // YOUR suspended Digimon
        g.players[0].hand = vec!["EX7-069".into()];
        g.players[1].battle.push(inst(2, &["T-OPP"], false)); // an opponent Digimon to suspend
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // suspend opp
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "opponent suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "your Digimon stays suspended — the unsuspend clause did not fire"
        );
    }

    // [Main]: suspend YOUR Digimon → the clause fires and unsuspends 1 of your Digimon. Revert-proof:
    // drop the `effect_suspends_your_digimon` gate and an opponent-suspend would wrongly unsuspend too.
    #[test]
    fn suspend_your_digimon_triggers_unsuspend() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // iid 1: your unsuspended Digimon (the suspend target). iid 2: your suspended Digimon (to wake).
        g.players[0].battle.push(inst(1, &["T-MINE"], false));
        g.players[0].battle.push(inst(2, &["T-MINE"], true));
        g.players[0].hand = vec!["EX7-069".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        // Both picks (`Filter::any_digimon()` suspend, `Filter::your_digimon()` unsuspend) offer iids
        // 1 AND 2, so route by ORDER: the FIRST ChooseDigimon is the suspend (→ iid 1), the SECOND is
        // the unsuspend (→ iid 2).
        let mut suspended_yet = false;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } if !suspended_yet => {
                    suspended_yet = true;
                    e.answer_choice(Answer::Iids(vec![1])) // suspend iid 1
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // unsuspend iid 2
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "iid 1 suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "iid 2 unsuspended (the effect suspended your Digimon)"
        );
    }

    // [Main]: a level-7 Digimon is NOT a valid suspend target (max_level 6). With only a Lv.7 present
    // and no ≤6 Digimon, the effect offers nothing.
    #[test]
    fn level_7_not_suspendable() {
        let reg = Registry::new(vec![&CARD, &BIG, &GREEN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[1].battle.push(inst(2, &["T-BIG"], false)); // Lv.7 only
        g.players[0].battle.push(inst(1, &["T-GTAM"], false)); // legal green option source
        g.players[0].hand = vec!["EX7-069".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("no ≤6 target → the suspend gate must not be offered")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "Lv.7 not suspended"
        );
    }

    // [Security]: activates the [Main] effects (suspend + conditional unsuspend).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-OPP"], false)); // attacker + a suspend target
        g.players[0].security = vec!["EX7-069".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if !options.is_empty() => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        // The attacker (iid 1) may have been suspended by the [Security] body — just assert no panic /
        // the option was consumed.
        assert!(
            e.committed().players[0].security.is_empty(),
            "the security card was consumed"
        );
    }

    #[test]
    fn a_barred_own_suspend_does_not_offer_unsuspend() {
        let reg = Registry::new(vec![&CARD, &MINE, &NO_SUSPEND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-NOSUS"], false));
        g.players[0].battle.push(inst(2, &["T-MINE"], true));
        g.players[0].hand = vec!["EX7-069".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![1]))))],
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "a barred suspend offers no unsuspend"
        );
    }
}
