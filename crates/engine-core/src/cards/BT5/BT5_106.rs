//! BT5-106 Demonic Disaster（デモンズディザスター） — Purple Option, play cost 1.
//! Effect: [Main] You may delete 1 of your Digimon to unsuspend 1 of your purple Digimon.
//! Inherited: (none)
//! Security: [Security] You may play 1 level 3 purple Digimon card from your trash without paying its
//!           memory cost. Any [On Play] effects on Digimon played with this effect don't activate.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_106::DELETE_PICK;
use crate::decision::prompt::catalog::bt5_106::MAIN_GATE;
use crate::decision::prompt::catalog::bt5_106::SEC_GATE;
use crate::decision::prompt::catalog::bt5_106::SEC_PICK;
use crate::decision::prompt::catalog::bt5_106::UNSUSPEND_PICK;

const MAIN_BODY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            // §15-7-5: offered whenever the delete cost is payable — owning no purple Digimon just leaves
            // the unsuspend half with nothing to do.
            let cost_cands = ctx.all_digimons(Filter::your_digimon());
            if cost_cands.is_empty() {
                return Vec::new();
            }
            cost_cands
        },
        prompt: &DELETE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // §15-8-3-7: read after the delete — the sacrifice itself may have been the purple one.
        let benefit_cands = ctx.all_digimons(Filter::your_digimon().color(Color::Purple));
        if benefit_cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(uns) = ctx
            .pick_from_iids_prompt(benefit_cands, 1, 1, &UNSUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: uns }]))
    }),
});

fn level3_purple_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && d.printed_colors().contains(&Color::Purple)
}

fn security_body(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(level3_purple_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SEC_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pick) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &SEC_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: false, // "Any [On Play] effects … don't activate"
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-106",
    name: "デモンズディザスター",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(1),
    effect_texts: &[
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
                "[Main] You may delete 1 of your Digimon to unsuspend 1 of your purple Digimon.",
                "【メイン】自分のデジモン1体を消滅させることで、紫の自分のデジモン1体をアクティブにする。",
                "【主要】消滅我方1隻數碼寶貝，並將我方1隻紫色的數碼寶貝置為活動狀態。",
                "【主要】可消灭我方的1只数码宝贝，并将我方的1只紫色数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 level 3 purple Digimon card from your trash without paying its memory cost. Any [On Play] effects on Digimon played with this effect don't activate.",
                "【セキュリティ】自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
                "【安全區】從我方廢卡區中，使1張紫色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
                "【安防】可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_BODY_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE3: CardDef = CardDef {
        number: "T-P3",
        name: "Purple3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        // an [On Play] +5 memory — to prove suppression in the [Security] branch.
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 5,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Foddermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(true)
    }

    // box1: delete a fodder Digimon, unsuspend a purple Digimon.
    #[test]
    fn main_deletes_to_unsuspend_purple() {
        let reg = Registry::new(vec![&CARD, &PURPLE3, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 1;
        g.players[0].battle.push(on_field(1, "T-FOD")); // the fodder (suspended is fine)
        g.players[0].battle.push(on_field(2, "T-P3")); // a suspended purple to unsuspend
        g.players[0].hand = vec!["BT5-106".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1])) // delete the fodder
                }
                DecisionKind::ChooseDigimon { options, .. } if options == vec![2] => {
                    e.answer_choice(Answer::Iids(vec![2])) // unsuspend the purple
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "fodder deleted"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "purple unsuspended"
        );
    }

    // §15-7-5 (ruling 99): the delete is offered with no purple Digimon to unsuspend — the
    // unsuspend half then finds nothing. The Digimon really dies and no §15-7-2 line is emitted.
    #[test]
    fn the_delete_gate_is_offered_with_no_purple_to_unsuspend() {
        // A purple TAMER supplies the §4-22 colour to use the Option without being a purple Digimon.
        static PTAMER: CardDef = CardDef {
            number: "T-PTAM",
            name: "Purpletamer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FODDER, &PTAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 1;
        g.players[0].battle.push(on_field(1, "T-FOD")); // the only Digimon — RED, not purple
        g.players[0].battle.push(on_field(2, "T-PTAM")); // §4-22 purple source, not a Digimon
        g.players[0].hand = vec!["BT5-106".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision,
            "the delete cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);

        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::Idle,
            "the unsuspend half asks nothing — no purple Digimon"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // box2 [Security]: play a Lv.3 purple from trash for free with [On Play] suppressed.
    #[test]
    fn security_plays_from_trash_onplay_suppressed() {
        let reg = Registry::new(vec![&CARD, &PURPLE3, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        let mut atk = on_field(1, "T-FOD"); // p0 attacker
        atk.suspended = false;
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].security = vec!["BT5-106".into()];
        g.players[1].trash = vec!["T-P3".into()]; // a Lv.3 purple to play
        let before_mem = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P3")),
            "the Lv.3 purple was played from trash"
        );
        // its [On Play] (+5 memory to p1) was suppressed → p1's memory did not gain 5 from it.
        // (memory is p0-signed; an unsuppressed +5 to p1 would shift it by -5.)
        assert_eq!(
            c.memory, before_mem,
            "[On Play] suppressed (no memory change from the played card)"
        );
    }
}
