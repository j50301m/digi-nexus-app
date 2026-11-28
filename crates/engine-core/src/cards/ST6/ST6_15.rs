//! ST6-15 Death Claw（デスクロウ） — Purple Option, play cost 1.
//! Effect: [Main] You may delete 1 of your Digimon to delete 1 of your opponent's level 4 or
//!   lower Digimon.
//! Inherited: (none)
//! Security: [Security] Delete 1 of your opponent's level 4 or lower Digimon.
//!
//! `[Main]`: an optional §15-7 "by deleting 1 of your Digimon, delete 1 opponent Lv.4-or-lower
//! Digimon" — pick the sacrifice (optional), then the target. §15-7-5: an opponent with nothing in
//! range does not stop the offer. `[Security]` is the bare delete
//! (no self-cost). Level filter = `Filter::max_level(4)`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st6_15::DELETE_PICK;
use crate::decision::prompt::catalog::st6_15::SACRIFICE_GATE;
use crate::decision::prompt::catalog::st6_15::SACRIFICE_PICK;

pub static CARD: CardDef = CardDef {
    number: "ST6-15",
    name: "デスクロウ",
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
                "[Main] You may delete 1 of your Digimon to delete 1 of your opponent's level 4 or lower Digimon.",
                "【メイン】自分のデジモン1体を消滅させることで、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【主要】消滅我方1隻數碼寶貝，並消滅對方1隻Lv.4以下的數碼寶貝。",
                "【主要】可消灭我方的1只数码宝贝，并消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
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
                "[Security] Delete 1 of your opponent's level 4 or lower Digimon.",
                "【セキュリティ】Lv.4以下の相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻Lv.4以下的數碼寶貝。",
                "【安防】消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::By(CostClause {
                clause: CostClauseId::By(0),
                offer: CostOffer::Optional(&SACRIFICE_GATE),
                payment: CostPlan::One(CostPart::DeleteField {
                    may_decline: false,
                    candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
                    read: None,
                    prompt: &SACRIFICE_PICK,
                }),
                benefit: &EffectStage::Process(|ctx, _| {
                    Ok(Outcome::Sequence(
                        ctx.pick_digimon_prompt(
                            Filter::opponent_digimon().max_level(4),
                            false,
                            &DELETE_PICK,
                        )?
                        .into_iter()
                        .map(|iid| Op::Delete { iid })
                        .collect(),
                    ))
                }),
            }),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let opp = ctx.pick_digimon_prompt(
                        Filter::opponent_digimon().max_level(4),
                        false,
                        &DELETE_PICK,
                    )?;
                    Ok(Outcome::Sequence(
                        opp.into_iter().map(|iid| Op::Delete { iid }).collect(),
                    ))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // A purple ＜Evade＞ Digimon: its owner may suspend it instead of being deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the sacrifice evades ⇒ the "by deleting 1 of your Digimon" cost was not
    // executed ⇒ the opponent's ≤Lv.4 Digimon is NOT deleted.
    #[test]
    fn an_evaded_sacrifice_withholds_the_opponent_deletion() {
        let reg = Registry::new(vec![&CARD, &EVADER, &LV4, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST6-15".into()];
        g.players[0].battle.push(on_field(1, "T-EVA"));
        g.players[1].battle.push(on_field(10, "T-LV4"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // the gate
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        ); // the sacrifice
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // ＜Evade＞ ⇒ done
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "§15-7-2: the cost was not executed ⇒ the opponent's Lv.4 survives"
        );
    }

    #[test]
    fn main_sacrifices_one_to_delete_an_opponent_lv4_or_lower() {
        let reg = Registry::new(vec![&CARD, &LV4, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST6-15".into()];
        g.players[0].battle.push(on_field(1, "T-LV4")); // p0 purple field card (color req) + sacrifice
        g.players[1].battle.push(on_field(10, "T-LV4")); // deletable (Lv4)
        g.players[1].battle.push(on_field(11, "T-LV5")); // NOT deletable (Lv5)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // "you may" gate: confirm intent.

        // sacrifice iid 1 (sole your-Digimon offered); then pick the opponent target — forced
        // to iid 10 (only ≤ Lv4 opponent).
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // sacrificed
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // Lv4 deleted
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11)); // Lv5 survives
    }

    #[test]
    fn main_may_decline() {
        let reg = Registry::new(vec![&CARD, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST6-15".into()];
        g.players[0].battle.push(on_field(1, "T-LV4"));
        g.players[1].battle.push(on_field(10, "T-LV4"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the cost
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1)); // kept
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10)); // opponent untouched
    }

    #[test]
    fn security_deletes_an_opponent_lv4_or_lower() {
        let reg = Registry::new(vec![&CARD, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-LV4")); // p0 attacker (Lv4)
        g.players[1].security = vec!["ST6-15".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // p0's sole ≤Lv4 Digimon (iid 1) is the forced delete target for the [Security] body.
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(e.committed().players[0].battle.len(), 0); // attacker deleted by [Security]
    }

    // §15-7-5 (ruling 99): with a Digimon to sacrifice the gate is offered even when every opponent
    // Digimon is out of the ≤4 scope. Opting in really deletes the sacrifice, the delete half finds
    // nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_sacrifice_gate_is_offered_with_only_out_of_range_targets() {
        let reg = Registry::new(vec![&CARD, &LV4, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST6-15".into()];
        g.players[0].battle.push(on_field(1, "T-LV4")); // colour source + the sacrifice
        g.players[1].battle.push(on_field(11, "T-LV5")); // only a Lv.5 — never a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::AwaitDecision, "the gate is still offered");
        let d = e.decision().expect("decision").clone();
        assert!(
            matches!(d.kind, DecisionKind::YesNo | DecisionKind::Optional { .. })
                && d.prompt.intent == PickIntent::MayActivate,
            "it is the activation gate"
        );
        r = e.answer_choice(Answer::Iids(vec![1]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost really was paid — the sacrifice left the field"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 opponent is untouched"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
