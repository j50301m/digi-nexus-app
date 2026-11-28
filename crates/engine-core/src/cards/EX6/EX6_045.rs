//! EX6-045 Tsukaimon（ツカイモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Mammal].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   [On Deletion] Delete 1 of your opponent's level 3 Digimon.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When an opponent's Digimon attacks, by deleting 1 of your
//!     other Digimon, end the attack.
//! [Security] (none)
//! Q&A: Q3772 — if you CAN'T delete 1 of your other Digimon (e.g. prevented, or none exist), the "by"
//!   condition fails, so the rest isn't processed and you can't end the attack. Q3773/Q3775 — "end
//!   the attack" transitions straight to the end-of-attack timing (no counter/block/battle/security).
//!   Q3774 — it ends even an effect-immune attacker's attack (a timing change, not targeting). Q3776 —
//!   `[End of Attack]` effects still fire when the attack is ended this way.
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_045::END_COST_PICK;
use crate::decision::prompt::catalog::ex6_045::END_GATE;
use crate::decision::prompt::catalog::ex6_045::ON_DELETION_PICK;

/// `[On Deletion]`: delete 1 opponent Lv.3 Digimon.
fn on_deletion_delete(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().min_level(3).max_level(3),
            false,
            &ON_DELETION_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// Inherited `[Opponent's Turn][Once Per Turn]`: when an opponent's Digimon attacks, by deleting 1
/// of your OTHER Digimon, end the attack.
const INHERITED_END_ATTACK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&END_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // §15-7 cost candidates: your OTHER Digimon. No payable cost → the "by" fails (Q3772).
            let cost_cands = ctx.all_digimons(Filter::your_digimon().exclude(Some(me)));
            if cost_cands.is_empty() {
                return Vec::new();
            }
            cost_cands
        },
        prompt: &END_COST_PICK,
    }),
    benefit: &EffectStage::Process(|_ctx, _| Ok(Outcome::Sequence(vec![Op::EndTheAttack]))),
});

pub static CARD: CardDef = CardDef {
    number: "EX6-045",
    name: "ツカイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Delete 1 of your opponent's level 3 Digimon.",
                "【消滅時】Lv.3の相手のデジモン1体を消滅させる。",
                "【消滅時】消滅對方1隻Lv.3的數碼寶貝。",
                "【消灭时】消灭对方1只Lv.3的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When an opponent's Digimon attacks, by deleting 1 of your other Digimon, end the attack.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、他の自分のデジモン1体を消滅させることで、そのアタックを終了する。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，消滅我方1隻其他的數碼寶貝，使該攻擊結束。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可消灭我方的另1只数码宝贝，并结束该次攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_delete(ctx),
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_END_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Oppthree",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p0 [Main] Digimon that deletes iid 1 (a Cause::Effect deletion → fires Tsukaimon [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A Lv.3 top so Tsukaimon's INHERITED [Opponent's Turn] is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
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
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Securitymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: when Tsukaimon is deleted by an effect, delete 1 opponent Lv.3 Digimon.
    #[test]
    fn on_deletion_deletes_opponent_lv3() {
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP4, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-045"])); // p0's Tsukaimon
        g.players[0].battle.push(inst(2, &["T-DEL"])); // p0 deletes its OWN Tsukaimon via [Main]
        g.players[1].battle.push(inst(10, &["T-O3"])); // opponent Lv.3 (target)
        g.players[1].battle.push(inst(11, &["T-O4"])); // opponent Lv.4 (not a target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only opp Lv.3"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Tsukaimon was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Lv.3 deleted on deletion"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp Lv.4 untouched"
        );
    }

    // Inherited [Opponent's Turn]: by deleting 1 of your OTHER Digimon, end the opponent's attack.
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

    // §15-7-2 (Q4775): the sacrifice evades ⇒ the "by deleting 1 of your other Digimon"
    // cost was not executed ⇒ the attack is NOT ended and the security check happens as usual.
    #[test]
    fn an_evaded_sacrifice_does_not_end_the_attack() {
        let reg = Registry::new(vec![&CARD, &TOP, &EVADER, &OPP4, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-045", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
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
        assert_eq!(
            c.players[0].security.len(),
            1,
            "§15-7-2: the cost was not executed ⇒ the attack was NOT ended (one security checked)"
        );
    }

    #[test]
    fn inherited_ends_attack_by_deleting_other() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER, &OPP4, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        // p0's Tsukaimon under a Lv.3 top → inherited [Opponent's Turn] live.
        g.players[0].battle.push(inst(1, &["EX6-045", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-OTH"])); // the OTHER Digimon to delete (cost)
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![2],
                        "only the OTHER friendly Digimon is a cost target"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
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
            "the other Digimon deleted (cost)"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the attack was ended before the security check"
        );
    }

    // No OTHER friendly Digimon → the cost is unpayable → no gate, the attack proceeds (Q3772).
    #[test]
    fn no_other_digimon_cannot_end_attack() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP4, &SEC]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-045", "T-TOP"])); // only Tsukaimon's stack, no other
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut saw_gate = false;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !saw_gate,
            "no other Digimon → the by-deleting gate is never offered"
        );
        assert_eq!(
            e.committed().players[0].security.len(),
            0,
            "the attack checked security"
        );
    }
}
