//! EX3-072 Megiddo Flame（メギドフレイム） — Purple Option, play cost 4, rarity U.
//! Effect: [Main] Delete 1 of your opponent's level 4 or lower Digimon. By deleting 1 of your
//!         Digimon, delete 1 of your opponent's level 6 or lower Digimon instead.
//! Inherited: (none — Options have no inherited box)
//! Security: [Security] You may play 1 [Guilmon] from your trash without paying the cost.
//!
//! - [Main]: choose a sacrifice or decline. Only a successful sacrifice upgrades the level cap;
//!   declining or failing the cost retains the base deletion (A−: §15-7-2 and Q4880).
//! - [Security]: optional free play of an exact-name [Guilmon] from trash.

use crate::card_query::catalog::ex3_072 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_072::DELETE_LE4_PICK;
use crate::decision::prompt::catalog::ex3_072::DELETE_LE6_PICK;
use crate::decision::prompt::catalog::ex3_072::SACRIFICE_PICK;
use crate::decision::prompt::catalog::ex3_072::SECURITY_GATE;

/// A Digimon card named [Guilmon] (A7 alias-aware, the ST15-08 "[Agumon]" idiom).
fn guilmon(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon && query::NAME_EXACT_GUILMON.matches(&def)
}

static MAIN: EffectStage = EffectStage::Instead {
    clause: CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Required,
        payment: CostPlan::One(CostPart::DeleteField {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
            prompt: &SACRIFICE_PICK,
            may_decline: true,
            read: None,
        }),
        benefit: &EffectStage::Process(|ctx, _| delete_opponent(ctx, true)),
    },
    otherwise: &EffectStage::Process(|ctx, _| delete_opponent(ctx, false)),
};

fn delete_opponent(ctx: &Ctx, upgraded: bool) -> RunResult {
    let (cap, prompt) = if upgraded {
        (6, &DELETE_LE6_PICK)
    } else {
        (4, &DELETE_LE4_PICK)
    };
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(cap), false, prompt)? {
            Some(victim) => Outcome::Sequence(vec![Op::Delete { iid: victim }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX3-072",
    name: "メギドフレイム",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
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
                "[Security] You may play 1 [Guilmon] from your trash without paying the cost.",
                "【セキュリティ】自分のトラッシュから、「ギルモン」1枚をコストを支払わずに登場できる。",
                "【安全區】從我方廢卡區中，1張「基爾獸」不需耗費消耗值即可登場。",
                "【安防】可以从我方的废弃区中，不支付费用登场1张“基尔兽”。",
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
                "[Main] Delete 1 of your opponent's level 4 or lower Digimon. By deleting 1 of your Digimon, delete 1 of your opponent's level 6 or lower Digimon instead.",
                "【メイン】Lv.4以下の相手のデジモン1体を消滅させる。自分のデジモン1体を消滅させることで、代わりに、Lv.6以下の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻Lv.4以下的數碼寶貝。消滅我方1隻數碼寶貝，則可消滅對方1隻Lv.6以下的數碼寶貝。",
                "【主要】消灭对方1只等级不高于Lv.4的数码宝贝。可消灭我方的1只数码宝贝，并将效果改为消灭对方1只等级不高于Lv.6的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    play_one_card_from_zones_gated(ctx, &[Zone::Trash], guilmon, &SECURITY_GATE)
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Purplesrc",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GUILMON: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] base: with no level 5/6 opponent Digimon, no upgrade gate — delete a ≤4 opponent Digimon.
    #[test]
    fn main_base_deletes_le4() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP3, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-SRC"));
        g.players[0].battle.push(inst(2, "T-ALLY")); // you have a Digimon, but no opp lv5/6
        g.players[0].hand = vec!["EX3-072".into()];
        g.players[1].battle.push(inst(10, "T-O3")); // level 3 → deletable base
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 1, .. } => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    // §15-7-4/-5: the upgrade is offered even with nothing above level 4 to hit —
                    // declining here leaves the base ≤Lv.4 deletion.
                    if d.prompt.label.as_ref() == Some(&SACRIFICE_PICK) {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Iids(vec![]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            saw_gate,
            "the upgrade was offered — its cost (one of your Digimon) is payable"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤4 opponent Digimon was deleted"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "declined — your Digimon was NOT sacrificed"
        );
    }

    // [Main] upgrade: pay by deleting your own Digimon → delete an opponent level 6 Digimon instead.
    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // An evaded sacrifice cannot buy the upgrade, so the base deletion still applies.
    #[test]
    fn an_evaded_sacrifice_keeps_the_base_deletion() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP3, &OPP6, &EVADER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-SRC"));
        g.players[0].battle.push(inst(2, "T-EVA"));
        g.players[0].hand = vec!["EX3-072".into()];
        g.players[1].battle.push(inst(10, "T-O3"));
        g.players[1].battle.push(inst(11, "T-O6"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Accept the ＜Evade＞ offer.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    assert_eq!(options, vec![10], "only the base ≤Lv.4 target is legal");
                    assert_eq!((min, max), (1, 1));
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "§15-7-2: the cost was not executed ⇒ the Lv.6 foe survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the unpaid upgrade leaves the base ≤Lv.4 deletion"
        );
    }

    #[test]
    fn main_upgrade_deletes_le6() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP3, &OPP6, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-SRC"));
        g.players[0].battle.push(inst(2, "T-ALLY")); // the sacrifice
        g.players[0].hand = vec!["EX3-072".into()];
        g.players[1].battle.push(inst(10, "T-O6")); // level 6 → only the upgrade reaches it
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the upgrade cost
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&2) {
                        e.answer_choice(Answer::Iids(vec![2])) // sacrifice your ALLY
                    } else {
                        e.answer_choice(Answer::Iids(vec![10])) // delete the level 6 opponent
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "your Digimon was deleted as the cost"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent's level 6 Digimon was deleted"
        );
    }

    // [Security]: play a [Guilmon] from trash for free.
    #[test]
    fn security_plays_guilmon_free() {
        let reg = Registry::new(vec![&CARD, &SRC, &GUILMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-SRC")); // p0 attacker
        g.players[1].security = vec!["EX3-072".into()];
        g.players[1].trash = vec!["T-GUIL".into()];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GUIL")),
            "the [Security] played Guilmon from trash for free"
        );
        assert!(
            !c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-GUIL".to_string()),
            "Guilmon left the trash"
        );
    }
}
