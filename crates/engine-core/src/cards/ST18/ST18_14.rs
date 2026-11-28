//! ST18-14 Shoto Kazama（風真照人） — Green Tamer, play cost 4, [LIBERATOR].
//! Effect: [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!         [Your Turn] When any of your Digimon attack your opponent's Digimon, by suspending this
//!         Tamer, you may change the attack target to another of your opponent's Digimon or a player.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//!
//! References: §11-2-7-2/3, §15-7, §6-2-1-1.

use crate::cards::prelude::*;

// Three sequential decisions in on_you_attack: each needs a distinct prompt so the player sees
// which step they are on (suspend cost → switch destination type → pick new target).
use crate::decision::prompt::catalog::st18_14::SUSPEND_TAMER_PROMPT;
use crate::decision::prompt::catalog::st18_14::SWITCH_MODE_PROMPT;
// Mode labels: index 0 = another Digimon, 1 = the player (order preserved).
use crate::decision::prompt::catalog::st18_14::MODE_SWITCH_DIGIMON;
use crate::decision::prompt::catalog::st18_14::MODE_SWITCH_PLAYER;
use crate::decision::prompt::catalog::st18_14::NEW_TARGET_PROMPT;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

const ON_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "When any of your Digimon attack your opponent's Digimon" — the current target is a Digimon.
        let Event::Attacking {
            target: AttackTarget::Digimon(_),
            ..
        } = &ctx.event
        else {
            return false;
        };

        // §15-7 cost = suspend THIS Tamer: unavailable if it is already suspended.
        let tamer_suspended = is_suspended(ctx.game, me);
        if tamer_suspended {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_TAMER_PROMPT),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Attacking {
                target: AttackTarget::Digimon(cur),
                ..
            } = &ctx.event
            else {
                return Ok(Outcome::Nothing);
            };
            let cur = cur.clone();

            // "change the attack target to ANOTHER of your opponent's Digimon or a player."
            let others: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon().exclude(Some(cur)));
            let to_player = if others.is_empty() {
                true
            } else {
                ctx.pick_mode_prompt(
                    &[&MODE_SWITCH_DIGIMON, &MODE_SWITCH_PLAYER],
                    &SWITCH_MODE_PROMPT,
                )? == 1
            };
            let new_target = if to_player {
                AttackTarget::Player
            } else {
                match ctx
                    .pick_from_iids_prompt(others, 1, 1, &NEW_TARGET_PROMPT)?
                    .into_iter()
                    .next()
                {
                    Some(iid) => AttackTarget::Digimon(iid),
                    None => return Ok(Outcome::Nothing),
                }
            };
            Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
                target: new_target,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST18-14",
    name: "風真照人",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon attack your opponent's Digimon, by suspending this Tamer, you may change the attack target to another of your opponent's Digimon or a player.",
                "【自分のターン】自分のデジモンが相手のデジモンにアタックしたとき、このテイマーをレストさせることで、アタックの対象を他の相手のデジモンかプレイヤーに変更する。",
                "【我方回合】我方數碼寶貝攻擊對方的數碼寶貝時，使此馴獸師休息，將攻擊對象變為對方其他的數碼寶貝或玩家。",
                "【我方的回合】当我方数码宝贝攻击对方的数码宝贝时，可将此驯兽师转换为休息状态，并将攻击对象变更为对方的其它数码宝贝或玩家。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_YOU_ATTACK_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SUSP_TGT: CardDef = CardDef {
        number: "T-CUR",
        name: "Curmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // p0's Atkmon (5000) declares an attack on p1's suspended Curmon (3000); Shoto redirects the
    // attack (by suspending itself) to the OTHER opponent Digimon Othmon (2000), which is deleted.
    #[test]
    fn switches_attack_target_to_another_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &SUSP_TGT, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-ATK"], false), inst(9, &["ST18-14"], false)];
        g.players[1].battle = vec![inst(2, &["T-CUR"], true), inst(3, &["T-OTH"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay: suspend the Tamer
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // → another Digimon
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&3), "Othmon is a switch candidate");
                    assert!(!options.contains(&2), "the current target is excluded");
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        // The §11-2-7-2/3 target switch is re-announced as a second AttackDeclared
        // (the display fact the log/animation replay) — the declared target first, then the
        // switched one. (Revert announce_target_switch → fails.)
        let declared: Vec<_> = e
            .events()
            .iter()
            .filter_map(|ev| match ev {
                ClientEvent::AttackDeclared {
                    target, switched, ..
                } => Some((target.as_ref().and_then(|t| t.iid), *switched)),
                _ => None,
            })
            .collect();
        assert_eq!(
            declared,
            vec![(Some(2), false), (Some(3), true)],
            "declared then switched target are both announced, the re-announce marked switched"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "the switched target Othmon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "the original (suspended) target survives"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended,
            "the Tamer paid its cost"
        );
    }

    // Declining the cost leaves the original attack target intact.
    #[test]
    fn declining_keeps_the_original_target() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &SUSP_TGT, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-ATK"], false), inst(9, &["ST18-14"], false)];
        g.players[1].battle = vec![inst(2, &["T-CUR"], true), inst(3, &["T-OTH"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the switch
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the original 3000 target was battled & deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "Othmon untouched"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .suspended,
            "the Tamer was not suspended"
        );
    }

    // A defender card that deletes the attacker on `[When Attacking]` — used to drive the
    // attacker-leaves-during-settle abort path.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if let crate::LiveEvent::Attacking { iid, .. } = &ctx.event {
                        return Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: iid.clone(),
                        }]));
                    }
                    Ok(crate::OutcomeData::Nothing)
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // V5 regression (P2): if Shoto switches the target AND the attacker is deleted in the SAME
    // `[When Attacking]` settle, the attack aborts — but `Game::current_attack` must be RESTORED to
    // `None`, never leaking the in-flight attack into a later one. Asserting the committed field is
    // `None` proves the `attack` wrapper restores it on the abort path; revert that restore (clear
    // only on success) → it stays `Some` → this fails.
    #[test]
    fn switch_does_not_leak_when_attacker_dies_during_settle() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &SUSP_TGT, &OTHER, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-ATK"], false), inst(9, &["ST18-14"], false)];
        // p1's Killer deletes the attacker on declaration; the rest are switch candidates.
        g.players[1].battle = vec![
            inst(2, &["T-CUR"], true),
            inst(3, &["T-OTH"], false),
            inst(4, &["T-KILL"], false),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // Shoto pays → sets the switch
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker was deleted during the settle"
        );
        assert!(
            c.current_attack.is_none(),
            "the in-flight attack must be restored to None (not leak past the aborted attack)"
        );
    }

    // Box coverage: effect[0] `[Start of Your Turn]` — ≤2 memory is set to 3; above that
    // it is left alone.
    #[test]
    fn start_of_turn_sets_memory_to_three_only_when_low() {
        let reg = Registry::new(vec![&CARD]);
        let base = |memory: i32| {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
            g.turn_count = 3;
            g.memory = memory;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["ST18-14"], false));
            g
        };
        let mut e = Engine::new(base(2), &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(e.committed().memory, 3, "2 ≤ 2 → set to 3");

        let mut e2 = Engine::new(base(5), &reg);
        act_scripted(&mut e2, Action::AdvancePhase, &[]);
        assert_eq!(e2.committed().memory, 5, "5 > 2 → untouched");
    }

    // Box coverage: effect[2] `[Security]` — the checked Tamer is played for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"], false));
        g.players[0].security = vec!["ST18-14".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["ST18-14".to_string()]),
            "Shoto entered the field as a Tamer from security"
        );
        assert!(c.players[0].security.is_empty(), "the security card left");
    }
}
