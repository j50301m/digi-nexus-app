//! BT18-087 Owen Dreadnought（オーウェン・ドレッドノート） — tamer / red / Lv.— / DP — / play 4 / — / — / [LIBERATOR].
//! Digivolve: (none).
//! Effect: 【自分のターン開始時】メモリーが2以下なら、3にする。【お互いのターン】相手のセキュリティが減ったとき、このテイマーをレストさせることで、DP4000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードをコストを支払わずに登場させる。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_087::DELETE_PICK;
use crate::decision::prompt::catalog::bt18_087::SUSPEND_GATE;

/// `[Start of Your Turn]`: if memory ≤2, set it to 3.
fn start_turn_set_memory(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// `[All Turns]` (`When::WhenSecurityRemoved`): when the OPPONENT's security stack is removed from, by
/// suspending this Tamer, delete 1 opponent Digimon with ≤4000 DP.
const ON_OPPONENT_SECURITY_REMOVED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
            return false;
        };
        let opp = 1 - ctx.controller;
        if !players.contains(&opp) {
            return false; // "your OPPONENT's security stack"
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "by suspending this Tamer" — the cost needs THIS Tamer unsuspended.
        let already_suspended = crate::find_instance(ctx.game, me)
            .and_then(|(p, ix)| ctx.game.battle(p).nth(ix))
            .is_some_and(|i| i.suspended());
        if already_suspended {
            return false;
        }
        // §15-7-5: the ≤4000-DP Digimon to delete is the BENEFIT's candidate — an opponent board with
        // none does not withhold the cost's offer; the pick below then finds nothing.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: who is at 4000 DP or less is read on the post-cost board.
            let cands = ctx.all_digimons(
                Filter::opponent_digimon()
                    .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            );
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT18-087",
    name: "オーウェン・ドレッドノート",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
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
            registrations: &[1],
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
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When your opponent's security stack is removed from, by suspending this Tamer, delete 1 of your opponent's Digimon with 4000 DP or less.",
                "【お互いのターン】相手のセキュリティが減ったとき、このテイマーをレストさせることで、DP4000以下の相手のデジモン1体を消滅させる。",
                "【雙方回合】對方安全區卡片減少時，使此馴獸師休息，並消滅對方1隻DP值4000以下數碼寶貝。",
                "【双方的回合】当对方的安防卡牌减少时，可将此驯兽师转换为休息状态，并消灭对方1只DP不高于4000的数码宝贝。",
            ),
        },
    ],
    effects: &[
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
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_turn_set_memory(ctx),
            },
        ),
        Effect::staged(
            When::WhenSecurityRemoved,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_OPPONENT_SECURITY_REMOVED_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_LOW: CardDef = CardDef {
        number: "T-OL",
        name: "OppLowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OH",
        name: "OppHighmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT18-087"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            3,
            "memory set to 3 at start of your turn"
        );
    }

    // [All Turns]: when MY attack removes the opponent's security, suspend this Tamer to delete a
    // ≤4000-DP opponent Digimon.
    #[test]
    fn opponent_security_removal_deletes_low_dp_digimon() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &OPP_LOW, &OPP_HIGH, &SEC]);
        let mut g = Game::new();
        g.turn = 0; // my turn — I attack the opponent's security
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT18-087"], false)); // Owen (unsuspended)
        g.players[0].battle.push(inst(2, &["T-ATK"], false)); // my attacker
        g.players[1].battle.push(inst(10, &["T-OL"], false)); // 3000 ≤ 4000 → deletable
        g.players[1].battle.push(inst(11, &["T-OH"], false)); // 9000 → not deletable
        g.players[1].security = vec![SecCard {
            card: "T-SEC".into(),
            faceup: false,
        }];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤4000-DP opponent Digimon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Owen suspended itself as the cost"
        );
    }

    // §15-7-5: with no ≤4000-DP opponent Digimon, the benefit is empty — the cost's gate is still
    // offered, the Tamer really suspends, and no "processing condition unmet" is reported.
    #[test]
    fn the_suspend_gate_is_offered_with_no_low_dp_target() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &OPP_HIGH, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT18-087"], false));
        g.players[0].battle.push(inst(2, &["T-ATK"], false));
        g.players[1].battle.push(inst(11, &["T-OH"], false)); // 9000 — nothing at 4000 or less
        g.players[1].security = vec![SecCard {
            card: "T-SEC".into(),
            faceup: false,
        }];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                        e.answer_choice(Answer::Bool(true))
                    } else {
                        e.answer_choice(Answer::Bool(false))
                    }
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the suspend gate was still offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Security]: plays this Tamer for free from security.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"], false));
        g.players[0].security = vec!["BT18-087".into()];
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
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-087")),
            "the Tamer played from security for free"
        );
    }
}
