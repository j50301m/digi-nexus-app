//! EX7-054 BlackGatomon（ブラックテイルモン） — Purple Digimon, Lv.4, DP 3000, play cost 4, Champion, Virus, [Dark Animal].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   [When Digivolving] [On Deletion] By trashing 1 card in your hand, 1 of your Digimon gains
//!     ＜Blocker＞ and ＜Retaliation＞ until the end of your opponent's turn.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon attack, by deleting 1 of
//!     your other Digimon, end that attack.
//! [Security] (none)
//! Q&A:
//!   Q3861 — the inherited "by deleting 1 of your OTHER Digimon" is a §15-7 cost: no payable delete ⇒
//!           the attack is NOT ended.
//!   Q3862 — "end that attack" transitions to end-of-attack timing (no counter/block).
//!   Q3863 — it ends even an effect-immune attacker's attack.
//!
//! References: §15-7-4, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_054::END_COST_PICK;
use crate::decision::prompt::catalog::ex7_054::END_GATE;
use crate::decision::prompt::catalog::ex7_054::GRANT_GATE;
use crate::decision::prompt::catalog::ex7_054::GRANT_TARGET_PICK;
use crate::decision::prompt::catalog::ex7_054::TRASH_COST_PICK;

/// `[When Digivolving]`/`[On Deletion]`: by trashing 1 hand card, grant 1 of your Digimon ＜Blocker＞
/// + ＜Retaliation＞ until the end of your opponent's turn.
const GRANT_BLOCKER_RETALIATION_STAGES: EffectStage = EffectStage::If {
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
            let dur = until_their_turn_end(ctx);

            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let cands = ctx.all_digimons(Filter::your_digimon());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &GRANT_TARGET_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![target.clone()],
                    keyword: Kw::Blocker,
                    duration: dur.clone(),
                },
                Op::GrantKeyword {
                    targets: vec![target],
                    keyword: Kw::Retaliation,
                    duration: dur,
                },
            ]))
        }),
    }),
};

/// Inherited `[Opponent's Turn][Once Per Turn]`: when an opponent's Digimon attacks, by deleting 1 of
/// your OTHER Digimon, end the attack (Q3861 — no payable cost ⇒ the attack is not ended).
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
    number: "EX7-054",
    name: "ブラックテイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon attack, by deleting 1 of your other Digimon, end that attack.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、他の自分のデジモン1体を消滅させることで、そのアタックを終了する。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，消滅我方1隻其他的數碼寶貝，使該攻擊結束。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可消灭我方另1只数码宝贝，并结束该次攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [On Deletion]",
                "【進化時】【消滅時】",
                "【進化時】【消滅時】",
                "【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [On Deletion] By trashing 1 card in your hand, 1 of your Digimon gains ＜Blocker＞ and ＜Retaliation＞ until the end of your opponent's turn.",
                "【進化時】【消滅時】自分の手札1枚を破棄することで、相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫と≪道連れ≫を得る。",
                "【進化時】【消滅時】廢除我方手牌1張，在對方回合結束前，我方1隻數碼寶貝獲得《格擋》和《同行》。",
                "【进化时】【消灭时】可丢弃我方的1张手牌，直到对方的回合结束为止，我方的1只数码宝贝获得《阻挡者》和《同归于尽》效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &GRANT_BLOCKER_RETALIATION_STAGES,
            },
        ),
        Effect::staged(
            When::OnDeletion,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &GRANT_BLOCKER_RETALIATION_STAGES,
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
    // A Lv.3 BlackGatomon digivolves over (fires [When Digivolving]).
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

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // REVERT-PROOF: trash 1 hand card → grant a Digimon ＜Blocker＞ + ＜Retaliation＞. Both grant ops
    // (keyed to Blocker AND Retaliation) appear.
    #[test]
    fn grants_blocker_and_retaliation() {
        let reg = Registry::new(vec![&CARD, &FILL, &LV3]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-054"]));
        g.players[0].hand = vec!["T-FILL".into()];
        // gate yes, trash hand idx 0, grant target iid 1.
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![1]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-054".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let ops = common::flatten_paid(&ctx, CARD.effects[0].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::GrantKeyword {
                    keyword: Kw::Blocker,
                    ..
                }
            )),
            "grants ＜Blocker＞, got {ops:?}"
        );
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::GrantKeyword {
                    keyword: Kw::Retaliation,
                    ..
                }
            )),
            "grants ＜Retaliation＞, got {ops:?}"
        );
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::TrashFromHand { .. })),
            "pays the trash cost"
        );
    }

    // Box coverage: effect[0] `[When Digivolving]` driven through `Engine` — the sibling
    // above builds a `Ctx` by hand, so the box never executed inside a run.
    #[test]
    fn when_digivolving_grants_through_engine() {
        let reg = Registry::new(vec![&CARD, &FILL, &LV3]);
        let mut g = base_game();
        g.memory = 6; // digivolve cost 2 → 4 left
        g.players[0].battle.push(inst(1, &["T-LV3"]));
        g.players[0].hand = vec!["EX7-054".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 digivolve draw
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
                Answer::Iids(vec![1]), // the grant target (BlackGatomon itself)
            ],
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "＜Blocker＞ granted"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Retaliation),
            "＜Retaliation＞ granted"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the hand-trash cost was paid"
        );
    }

    // Box coverage: effect[1] `[On Deletion]` — BlackGatomon (3000) loses the battle it
    // declared, and its deletion grants the SURVIVING friendly Digimon the two keywords.
    #[test]
    fn on_deletion_grants_to_remaining_digimon() {
        let reg = Registry::new(vec![&CARD, &FILL, &OTHER, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-054"])); // 3000 DP — loses to the 5000 defender
        g.players[0].battle.push(inst(2, &["T-OTH"])); // the surviving grant target
        g.players[0].hand = vec!["T-FILL".into()];
        let mut foe = inst(10, &["T-OPP"]);
        foe.suspended = true; // §11-2-6
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0]),
                Answer::Iids(vec![2]),
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "BlackGatomon was deleted in battle"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker)
                && crate::has_keyword(c, &reg, 2, Property::Retaliation),
            "[On Deletion] granted both keywords to the remaining Digimon"
        );
        assert!(c.players[0].hand.is_empty(), "the hand-trash cost was paid");
    }

    // §15-7-4: trashing a hand card is the player's choice — declining the labeled gate keeps the
    // card and grants nothing.
    #[test]
    fn declining_the_grant_gate_keeps_the_hand_card() {
        let reg = Registry::new(vec![&CARD, &FILL, &LV3]);
        let mut g = base_game();
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-LV3"]));
        g.players[0].hand = vec!["EX7-054".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&GRANT_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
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
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(saw_gate, "the hand-trash cost was offered as a gate");
        let c = e.committed();
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Blocker),
            "declined → no ＜Blocker＞"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "declined → the hand card stays"
        );
    }

    // §15-7-5: with BlackGatomon gone and no other friendly Digimon, the `[On Deletion]` grant has no
    // recipient — the gate is still offered and the hand-trash cost is really paid.
    #[test]
    fn the_gate_is_offered_with_no_grant_recipient() {
        let reg = Registry::new(vec![&CARD, &FILL, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-054"])); // 3000 DP — loses to the 5000 defender
        g.players[0].hand = vec!["T-FILL".into()];
        let mut foe = inst(10, &["T-OPP"]);
        foe.suspended = true; // §11-2-6
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate is offered with no grant recipient");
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

    // Empty hand → the §15-7 cost can't be paid → no grant.
    #[test]
    fn empty_hand_no_grant() {
        let reg = Registry::new(vec![&CARD, &LV3]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-054"]));
        g.players[0].hand = vec![];
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-054".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(matches!(
            CARD.effects[0].test_run(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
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
        g.turn = 1; // opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX7-054", "T-TOP"]));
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
        g.players[0].battle.push(inst(1, &["EX7-054", "T-TOP"])); // BlackGatomon buried under a Lv.4 top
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
}
