//! BT5-070 MetalGarurumon（メタルガルルモン） — Black Digimon, Lv.6, DP 11000, play cost 11, Mega, [Cyborg], Virus.
//! Digivolve: Black Lv.5: Cost 3.
//! Effect: ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//!         [When Digivolving] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's Digivolution cards to
//!         activate the effect below.)
//!         ・Delete 1 of your opponent's Digimon with a play cost of 6 or less. If no Digimon was
//!         deleted by this effect, trash the top card of your opponent's security stack.
//! Inherited: (none)
//! Security: (none)
//!
//! - ＜Reboot＞ → `Property::Reboot`.
//! - `[When Digivolving]` ＜Digi-Burst 2＞: `Property::DigiBurst(2)` icon + a `When::WhenDigivolving`
//!   body. ＜Digi-Burst＞ is a MAY-pay activation, so when the carrier has ≥2 digivolution cards the
//!   `run` offers a labeled yes/no to pay the burst; on yes the burst is a §15-7 cost
//!   (`Outcome::paid_sequence`,): `Op::TrashChosenDigivolution { count: Declared::Fixed(2), digiburst: true }` is
//!   step 1 and the benefit runs only if BOTH cards really went (§15-7-3 — a guard or a
//!   Tactimon redirect that leaves it short pays nothing). The benefit, on the post-cost board: a
//!   mandatory delete of 1 opponent Digimon with play cost ≤6 (Q1346 — you MUST target one when it
//!   exists); "if no Digimon was deleted by this effect" is judged by the ACTUAL deletion
//!   (`delete_or_else` reads `applied.deleted(target)`): no ≤6 target (Q1345) OR a chosen target
//!   that survived (Q1347 — the only ≤6 target is delete-immune ⇒ choose it, deletion is
//!   prevented) ⇒ trash the top card of the opponent's security stack.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_070::BURST_GATE;
use crate::decision::prompt::catalog::bt5_070::DELETE_PICK;

const WHEN_DIGIVOLVING_BURST: CostClause = CostClause {
    clause: CostClauseId::DigiBurst,
    offer: CostOffer::Optional(&BURST_GATE),
    payment: CostPlan::One(CostPart::DigiBurst {
        count: 2,
        may_decline: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let opp = 1 - ctx.controller;

        // "Delete 1 opponent Digimon w/ play cost ≤6" — mandatory when a target exists (Q1346),
        // picked on the post-cost board. "If no Digimon was deleted by this effect" (Q1345 no
        // target / Q1347 the chosen target survived) — read from the applied report.
        let target = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_play_cost(6),
            false,
            &DELETE_PICK,
        )?;
        delete_or_else(ctx, target, move |_ctx| {
            Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                player: opp,
                n: 1,
            }]))
        })
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT5-070",
    name: "メタルガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Reboot, Property::DigiBurst(2)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's Digivolution cards to activate the effect below.)・Delete 1 of your opponent's Digimon with a play cost of 6 or less. If no Digimon was deleted by this effect, trash the top card of your opponent's security stack.",
            "【進化時】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・登場コスト6以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、相手のセキュリティを上から1枚破棄する。",
            "【進化時】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・消滅對方1隻登場消耗值6以下的數碼寶貝。以此效果沒有消滅對方的數碼寶貝時，從對方的安全區最上面廢除1張卡片。",
            "【进化时】≪数码爆裂2≫（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n・消灭对方1只登场费用不高于6的数码宝贝。当此效果未能消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::By(WHEN_DIGIVOLVING_BURST),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Black Lv.5 source (the digivolve source — sits under MetalGarurumon as a digivolution card
    // together with the egg/Lv3 so ＜Digi-Burst 2＞ is payable after digivolving).
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A ≤6-cost opponent Digimon (a valid delete target).
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A >6-cost opponent Digimon (NOT a valid target).
    static BIGCOST: CardDef = CardDef {
        number: "T-BC",
        name: "Bigcostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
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

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ≤6 target exists ⇒ ＜Digi-Burst 2＞ deletes it (and does NOT trash security).
    #[test]
    fn burst_deletes_a_le6_target() {
        let reg = Registry::new(vec![&CARD, &SRC, &UNDER, &SMALL, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        // Stack: [Under, Source] under MetalGarurumon's hand card → after digivolve, 2 under-cards.
        g.players[0].battle.push(stack_of(1, &["T-UND", "T-SRC"]));
        g.players[0].hand = vec!["BT5-070".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(stack_of(10, &["T-SM"])); // ≤6-cost target
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min)).collect()))
                }
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                } // pay the burst
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // delete the ≤6 target
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // the ≤6 target was deleted
        assert_eq!(
            c.players[1].security.len(),
            2,
            "security untouched (a target existed)"
        );
        // The 2 digivolution cards were trashed (only MetalGarurumon's top remains).
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1)
        );
    }

    // No ≤6 target ⇒ ＜Digi-Burst 2＞ trashes the opponent's top security card instead.
    #[test]
    fn burst_trashes_security_when_no_le6_target() {
        let reg = Registry::new(vec![&CARD, &SRC, &UNDER, &BIGCOST, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-UND", "T-SRC"]));
        g.players[0].hand = vec!["BT5-070".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(stack_of(10, &["T-BC"])); // >6-cost ⇒ NOT a valid target
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min)).collect()))
                }
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                } // pay the burst
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10)); // the >6 Digimon survives
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the top security card was trashed"
        );
    }

    // Declining ＜Digi-Burst＞ does nothing (no trash, no delete, no security loss).
    #[test]
    fn declining_burst_does_nothing() {
        let reg = Registry::new(vec![&CARD, &SRC, &UNDER, &SMALL, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-UND", "T-SRC"]));
        g.players[0].hand = vec!["BT5-070".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(stack_of(10, &["T-SM"]));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the burst
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10)); // target untouched
        assert_eq!(c.players[1].security.len(), 2); // security untouched
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(3),
            "no digivolution cards trashed (top + 2 under)"
        );
    }

    // Q1347: the only ≤6-cost target can't be deleted by effects — the pick is still
    // mandatory (Q1346), the deletion is prevented, and "no Digimon was deleted by this effect" is
    // read from the applied report ⇒ the opponent's top security card is trashed.
    #[test]
    fn burst_trashes_security_when_the_only_le6_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(6),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC, &UNDER, &IMMUNE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-UND", "T-SRC"]));
        g.players[0].hand = vec!["BT5-070".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(stack_of(10, &["T-IMM"])); // ≤6-cost ⇒ forced target, immune
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut picked = false;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min)).collect()))
                }
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                } // pay the burst
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the immune target is still offered");
                    picked = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            picked,
            "Q1346: the delete pick is mandatory even for an immune target"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "Q1347: chosen but not deleted ⇒ the top security card is trashed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "the burst cost was paid (2 digivolution cards trashed)"
        );
    }

    // §15-7-2 / §15-7-3 (`Outcome::paid_sequence`): the burst is a "by trashing 2" cost that CAN come up
    // short — a per-under-card guard (the BT9-109 [X Antibody] shape; Q1920: a ＜Digi-Burst＞ trash
    // IS an effect trash, own costs barred too) leaves the guarded card in the pick (Q1923) and
    // then keeps it, so only 1 of the 2 declared cards really goes. The cost was not executed in
    // full ⇒ NO benefit: the ≤6-cost target is neither picked nor deleted and security is
    // untouched.
    #[test]
    fn short_burst_pays_nothing() {
        static GUARDED: CardDef = CardDef {
            number: "T-GRD",
            name: "Guardmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            persistent: &[Persistent {
                active_at: ActiveAt::Inherited,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                        &const { crate::NameRef::test_exact("Guardmon") },
                    ))]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC, &GUARDED, &SMALL, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        // Bottom = the guarded card: declarable but untrashable, so 1 card really pays a count-2
        // cost (both are picked, the pick being forced at 2 candidates for 2).
        g.players[0].battle.push(stack_of(1, &["T-GRD", "T-SRC"]));
        g.players[0].hand = vec!["BT5-070".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(stack_of(10, &["T-SM"])); // a ≤6-cost target that WOULD be picked
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min)).collect()))
                } // try to pay the burst
                DecisionKind::ChooseDigimon { .. } => {
                    panic!("the benefit must not run when the burst came up short")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec![
                "T-GRD".to_string(),
                "T-SRC".to_string(),
                "BT5-070".to_string()
            ]),
            "an unpayable cost leaves every source in place"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6-cost target was not deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "no security trashed either — an unpaid cost yields no benefit"
        );
    }
}
