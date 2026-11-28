//! EX6-048 Witchmon（ウィッチモン） — Digimon / Purple / Lv.4 / DP 4000 / play 5 / Champion / Data / [Wizard].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] By trashing 1 card in your hand, until the end of your opponent's
//!     turn, 1 of their Digimon gains "[End of Attack] Delete this Digimon".
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When an opponent's Digimon attacks, by deleting 1 of your other
//!     Digimon, end the attack.
//! [Security] (none)
//! Q&A: Q3781 — the granted "[End of Attack] Delete this Digimon" persists on the affected Digimon
//!   THROUGH digivolve/de-digivolve until the end of the opponent's turn, so the delete still fires
//!   even after the target changes form. This mandates a GRANTED effect installed with an
//!   until-their-turn-end expiry (NOT a one-shot scheduled delete). Q3782 — the inherited "by deleting
//!   1 of your other Digimon" is a §15-7 cost: if you CAN'T delete one, the attack is NOT ended.
//!   Q3783/Q3785 — "end the attack" transitions straight to end-of-attack timing (no counter/block).
//!   Q3784 — it ends even an effect-immune attacker's attack. Q3786 — `[End of Attack]` effects still
//!   fire when the attack is ended this way (so the GRANTED delete fires if Witchmon ends its own
//!   attack — but here the grant is on the OPPONENT's Digimon).
//!
//! References: §15-7-4, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_048::END_COST_PICK;
use crate::decision::prompt::catalog::ex6_048::END_GATE;
use crate::decision::prompt::catalog::ex6_048::GRANT_GATE;
use crate::decision::prompt::catalog::ex6_048::GRANT_TARGET_PICK;
use crate::decision::prompt::catalog::ex6_048::TRASH_COST_PICK;

/// `[On Play]`/`[When Digivolving]`: by trashing 1 hand card, grant 1 opponent Digimon the
/// `[End of Attack] Delete this` body until the opponent's turn ends (Q3781).
const ON_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&GRANT_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2: the recipient is chosen only once the hand card was really trashed (the
            // cost's own pick — which card pays — stays ahead of the payment).
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_TARGET_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantEffect {
                targets: vec![target],
                source: "EX6-048".to_string(),
                effect_idx: 2, // the granted [End of Attack] Delete-this body below
                expires: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

/// GRANTED body (`ActiveAt::Granted`, `When::EndOfAttack`): the host Digimon (that just attacked)
/// deletes itself.
fn granted_delete_self(ctx: &Ctx) -> RunResult {
    match ctx.self_iid.clone() {
        Some(host) => Ok(Outcome::Sequence(vec![Op::Delete { iid: host }])),
        None => Ok(Outcome::Nothing),
    }
}

/// Inherited `[Opponent's Turn][Once Per Turn]`: when an opponent's Digimon attacks, by deleting 1 of
/// your OTHER Digimon, end the attack (Q3782 — no payable cost ⇒ the attack is not ended).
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
    number: "EX6-048",
    name: "ウィッチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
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
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing 1 card in your hand, until the end of your opponent's turn, 1 of their Digimon gains \"[End of Attack] Delete this Digimon\".",
                "【登場時】【進化時】自分の手札を1枚破棄することで、相手のターン終了まで、相手のデジモン1体に「【アタック終了時】このデジモンを消滅させる。」の効果を与える。",
                "【登場時】【進化時】廢除我方手牌1張，在對方回合結束前，造成對方1隻數碼寶貝「【攻擊結束時】消滅此數碼寶貝。」的效果。",
                "【登场时】【进化时】可丢弃我方的1张手牌，直到对方的回合结束为止，给与对方的1只数码宝贝“【攻击结束时】消灭此数码宝贝。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] Delete this Digimon",
                "【アタック終了時】このデジモンを消滅させる。",
                "【攻擊結束時】消滅此數碼寶貝。",
                "【攻击结束时】消灭此数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        // effect_idx 2 = the GRANTED [End of Attack] Delete-this body (ActiveAt::Granted keeps it out
        // of the printed sweeps; it fires only once installed onto an opponent Digimon).
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_delete_self(ctx),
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

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // An opponent Digimon that can attack a player.
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.3 Digimon Witchmon can digivolve OVER, so its [When Digivolving] fires.
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 top so Witchmon's INHERITED [Opponent's Turn] is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash 1 hand card → 1 opponent Digimon gains the granted [End of Attack] Delete body;
    // when it attacks, at end of attack it deletes itself (Q3781).
    // An inert security Option: the check trashes it with no battle, keeping the game
    // undecided (§1-2 would otherwise end it before the granted [End of Attack] resolves).
    static SEC_INERT_048: CardDef = CardDef {
        number: "T-SEC048",
        name: "T-SEC048",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    #[test]
    fn on_play_grants_end_of_attack_delete_and_it_fires() {
        let reg = Registry::new(vec![&CARD, &FILL, &OPP, &SEC_INERT_048]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX6-048".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-FILL".into()];
        g.players[0].security = vec!["T-SEC048".into()]; // keep the game undecided
        // The turn draw needs a card: an empty deck is a §1-2-3-2 loss at the draw phase.
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        // Play Witchmon; trash the fodder; grant to the opponent Digimon (iid 10).
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        {
            let c = e.committed();
            let opp = c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("opp");
            assert!(
                opp.installed().iter().any(|ins| ins.source == "EX6-048"),
                "the [End of Attack] Delete body was granted"
            );
        }
        // Pass to the opponent's turn, then the opponent Digimon attacks the player.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the granted [End of Attack] deleted the attacker at end of attack"
        );
    }

    // §15-7-4 / §15-7-5: the hand-trash pay is the player's choice, and an empty opponent board does
    // not hide the offer — the gate is asked, and accepting it really trashes the hand card.
    #[test]
    fn the_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FILL, &SEC_INERT_048]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX6-048".into(), "T-FILL".into()];
        // The opponent controls nothing — there is no Digimon to receive the grant.
        g.players[0].security = vec!["T-SEC048".into()];
        g.players[1].security = vec!["T-FILL".into()];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&GRANT_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&GRANT_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate is offered with no grant target");
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid in full — only the grant had no recipient"
        );
    }

    // effect[1] `[When Digivolving]`: the same trash-1-then-grant body off the DIGIVOLVE entry — the
    // test above enters through the `[On Play]` box (effect[0]).
    #[test]
    fn when_digivolving_grants_end_of_attack_delete() {
        let reg = Registry::new(vec![&CARD, &FILL, &OPP, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LV3"])); // the Purple Lv.3 digivolve source
        g.players[0].hand = vec!["EX6-048".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // for the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the §15-7 hand-trash cost
                Answer::Iids(vec![10]), // the opponent Digimon receiving the granted body
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-LV3".to_string(), "EX6-048".to_string()]),
            "Witchmon digivolved onto the Purple Lv.3"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert!(
            opp.installed().iter().any(|ins| ins.source == "EX6-048"),
            "the [End of Attack] Delete body was granted"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "1 hand card was trashed as the cost (2 held after the digivolve draw)"
        );
        assert_eq!(c.memory, 3, "the Purple Lv.3 digivolve line cost 2");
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
        let reg = Registry::new(vec![&CARD, &TOP, &EVADER, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-048", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-048", "T-TOP"])); // Witchmon buried under a Lv.4 top
        g.players[0].battle.push(inst(2, &["T-OTH"])); // the OTHER Digimon to delete (cost)
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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

    // Q3782: no OTHER friendly Digimon → the cost is unpayable → no gate, the attack proceeds.
    #[test]
    fn no_other_digimon_cannot_end_attack() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX6-048", "T-TOP"])); // only Witchmon's stack, no other
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
