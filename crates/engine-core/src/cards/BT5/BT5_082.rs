//! BT5-082 Tactimon（タクティモン） — Purple Digimon, Lv.6, DP 11000, play cost 12, Mega, [Wizard], Data.
//! Digivolve: Purple Lv.5: Cost 3.
//! Effect: [When Attacking] Activate 1 of the effects below. If you have no other Digimon in play,
//!         activate all of the effects below instead.
//!         ・Gain 1 memory.
//!         ・This Digimon gets +2000 DP for the turn.
//!         ・Delete up to 3 of your opponent's level 3 Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1350, Q1351, §4-3-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_082::DELETE_PICK;
use crate::decision::prompt::catalog::bt5_082::MODE_DELETE_LV3;
use crate::decision::prompt::catalog::bt5_082::MODE_GAIN_MEMORY;
use crate::decision::prompt::catalog::bt5_082::MODE_PROMPT;
use crate::decision::prompt::catalog::bt5_082::MODE_SELF_DP;

// (a) Gain 1 memory.
fn op_gain_memory(ctx: &Ctx) -> Op {
    Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }
}

// (b) This Digimon gets +2000 DP for the turn.
fn op_self_dp(me: Iid) -> Op {
    Op::ModifyDp {
        iid: me,
        delta: 2000,
        duration: Duration::ThisTurn,
    }
}

// (c) Delete up to 3 of your opponent's level 3 Digimon (mass pick, label-only).
fn delete_up_to_3(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let targets = ctx.pick_from_iids_prompt(
        ctx.all_digimons(Filter::opponent_digimon().min_level(3).max_level(3)),
        0,
        3,
        &DELETE_PICK,
    )?;
    Ok(Simultaneous::Delete { targets }.into_ops())
}

fn when_attacking_modal(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let has_other = !ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me.clone())))
        .is_empty();
    if has_other {
        let mode = ctx.pick_mode_prompt(
            &[&MODE_GAIN_MEMORY, &MODE_SELF_DP, &MODE_DELETE_LV3],
            &MODE_PROMPT,
        )?;
        Ok(Outcome::Sequence(mode_ops(ctx, me, mode)?))
    } else {
        remaining_modes(ctx, me, vec![0, 1, 2])
    }
}

fn mode_ops(ctx: &Ctx, me: Iid, mode: usize) -> Result<Vec<Op>, NeedDecision> {
    match mode {
        0 => Ok(vec![op_gain_memory(ctx)]),
        1 => Ok(vec![op_self_dp(me)]),
        _ => delete_up_to_3(ctx),
    }
}

fn remaining_modes(ctx: &Ctx, me: Iid, mut remaining: Vec<usize>) -> RunResult {
    if remaining.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let all = [&MODE_GAIN_MEMORY, &MODE_SELF_DP, &MODE_DELETE_LV3];
    let labels: Vec<_> = remaining.iter().map(|&index| all[index]).collect();
    let index = ctx.pick_mode_prompt(&labels, &MODE_PROMPT)?;
    let mode = remaining.remove(index);
    let ops = mode_ops(ctx, me.clone(), mode)?;
    if remaining.is_empty() {
        Ok(Outcome::Sequence(ops))
    } else if ops.is_empty() {
        remaining_modes(ctx, me, remaining)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            remaining_modes(ctx, me, remaining)
        }))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT5-082",
    name: "タクティモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Activate 1 of the effects below. If you have no other Digimon in play, activate all of the effects below instead.・Gain 1 memory.・This Digimon gets +2000 DP for the turn.・Delete up to 3 of your opponent's level 3 Digimon.",
            "【アタック時】以下の効果から1つを発揮する。他の自分のデジモンがいないとき、代わりに以下の効果全てを発揮する。・メモリーを+1する。・このターンの間、このデジモンのDPを+2000する。・Lv.3の相手のデジモン3体までを消滅させる。",
            "【攻擊時】發揮以下其中1種効果。場上沒有我方其他數碼寶貝時，則發揮以下所有效果。・記憶體+1。・此回合內，此數碼寶貝的DP值+2000。・消滅對方至多3隻Lv.3的數碼寶貝。",
            "【攻击时】发动以下的1个效果。当我方的场上不存在其它数码宝贝时，则改为发动以下所有的效果。\n・内存值+1。\n・本回合中，此数码宝贝的DP+2000。\n・消灭对方最多3只Lv.3的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_modal(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }
    fn has_dp_buff(inst: &Instance, delta: i32) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Dp(d) if d == delta))
    }

    // With another Digimon in play: choose ONE effect (mode 0 = gain 1 memory).
    #[test]
    fn with_other_digimon_choose_one() {
        let reg = Registry::new(vec![&CARD, &OTHER, &OPP3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["BT5-082"], false)); // attacker
        g.players[0].battle.push(stack_of(2, &["T-OTH"], false)); // another Digimon
        g.players[1].battle.push(stack_of(10, &["T-O3"], true)); // a suspended lv3 target
        g.players[1].security = vec!["T-FILL".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // gain 1 memory
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before + 1,
            "mode 0: +1 memory"
        );
        // The other two effects did NOT fire: no +2000 on the attacker, the lv3 opponent survives.
        assert!(!has_dp_buff(
            c.players[0].battle.iter().find(|i| i.iid == 1).unwrap(),
            2000
        ));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10));
    }

    // No other Digimon in play: ALL three fire (gain memory + self +2000 + delete the lv3).
    #[test]
    fn no_other_digimon_activates_all() {
        let reg = Registry::new(vec![&CARD, &OPP3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["BT5-082"], false)); // the sole Digimon
        g.players[1].battle.push(stack_of(10, &["T-O3"], true)); // a suspended lv3 target
        g.players[1].security = vec!["T-FILL".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // All three fire in the selected order. The mass delete chooses iid 10.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before + 1,
            "gain 1 memory fired"
        );
        assert!(
            has_dp_buff(
                c.players[0].battle.iter().find(|i| i.iid == 1).unwrap(),
                2000
            ),
            "self +2000 fired"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lv3 opponent was deleted"
        );
    }
    #[test]
    fn all_modes_follow_the_chosen_order() {
        for (first, skip_delete) in [
            (&MODE_DELETE_LV3, false),
            (&MODE_SELF_DP, false),
            (&MODE_DELETE_LV3, true),
        ] {
            let reg = Registry::new(vec![&CARD, &OPP3, &FILLER]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 1;
            g.memory = 3;
            g.players[0].battle.push(stack_of(1, &["BT5-082"], false));
            g.players[1].battle.push(stack_of(10, &["T-O3"], true));
            g.players[1].security = vec!["T-FILL".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            assert!(matches!(
                e.decision().map(|d| &d.kind),
                Some(DecisionKind::ChooseMode { .. })
            ));
            let mut picked = 0;
            for _ in 0..12 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseMode { labels, .. } => {
                        if picked == 1 {
                            if first.en == MODE_DELETE_LV3.en {
                                assert_eq!(
                                    e.game().players[1].battle.iter().any(|i| i.iid == 10),
                                    skip_delete
                                );
                            } else {
                                assert_eq!(crate::effective_dp(e.game(), &reg, 1), 13000);
                            }
                            assert_eq!(crate::memory_from(e.game(), 0), 3);
                        }
                        let wanted = if picked == 0 {
                            first
                        } else {
                            &MODE_GAIN_MEMORY
                        };
                        let index = labels
                            .iter()
                            .position(|label| label.en == wanted.en)
                            .unwrap();
                        picked += 1;
                        e.answer_choice(Answer::Number(index as i32))
                    }
                    DecisionKind::ChooseDigimon { .. } => {
                        e.answer_choice(Answer::Iids(if skip_delete { vec![] } else { vec![10] }))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(picked, 2);
            assert_eq!(crate::memory_from(e.committed(), 0), 4);
            assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 13000);
            assert_eq!(
                e.committed().players[1].battle.iter().any(|i| i.iid == 10),
                skip_delete
            );
        }
    }
}
