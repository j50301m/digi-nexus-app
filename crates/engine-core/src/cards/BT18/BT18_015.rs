//! BT18-015 Kimeramon（キメラモン） — Digimon / Red·Purple / Lv.5 / DP 8000 / play cost 8 / Ultimate / Data /
//!   [Composite].
//! Digivolve: Red·Purple Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Composite] trait: Cost 3
//!         [When Digivolving] [When Attacking] By deleting 1 of your Digimon, delete 1 of your
//!           opponent's Digimon with the lowest DP.
//!         [On Deletion] 1 of your [Machinedramon] and 1 [Kimeramon] in the trash may DNA digivolve
//!           into [Millenniummon] in the hand.
//! Inherited: ＜Security A. +1＞ (This Digimon checks 1 additional security card.)
//! Security: (none)
//!
//! Q&A references: Q2922.

use crate::card_query::catalog::bt18_015 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_015::GROUP_TRASH_KIMERAMON;
/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt18_015::GROUP_YOUR_MACHINEDRAMON;

use crate::decision::prompt::catalog::bt18_015::DELETE_LOWEST_PICK;
use crate::decision::prompt::catalog::bt18_015::DNA_GATE;
use crate::decision::prompt::catalog::bt18_015::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::bt18_015::SAC_GATE;
use crate::decision::prompt::catalog::bt18_015::SAC_PICK;

/// `[When Digivolving]`/`[When Attacking]`: §15-7 "by deleting 1 of your Digimon" → delete 1 opponent
/// Digimon with the lowest DP.
const DELETE_LOWEST_BY_SELF_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SAC_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            // "by deleting 1 of YOUR Digimon" — any of your Digimon (the card text "1 of your Digimon" CAN be
            // this Digimon, but the cost is normally another Digimon; allow all your Digimon).
            let sac_cands = ctx.all_digimons(Filter::your_digimon());
            // §15-7-4: only the COST's candidates gate the offer. §15-7-5: an opponent with no Digimon is
            // the benefit being empty, which does not withhold the cost — the player may still pay.
            if sac_cands.is_empty() {
                return Vec::new();
            }
            sac_cands
        },
        prompt: &SAC_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // "delete 1 of your opponent's Digimon with the LOWEST DP" (the player picks among the
        // tied min) — the extreme is re-read on the post-cost board.
        let opps = ctx.all_digimons(Filter::opponent_digimon());
        let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
        if !min_dp.exists() {
            return Ok(Outcome::Nothing);
        }
        let lowest: Vec<Iid> = opps
            .into_iter()
            .filter(|iid| ctx.dp(iid) == min_dp)
            .collect();
        Ok(
            match ctx
                .pick_from_iids_prompt(lowest, 1, 1, &DELETE_LOWEST_PICK)?
                .first()
            {
                // sac is friendly, target is an opponent — disjoint by construction.
                Some(target) => Outcome::Sequence(vec![Op::Delete {
                    iid: target.clone(),
                }]),
                None => Outcome::Nothing,
            },
        )
    }),
});

/// `[On Deletion]` (N4 consumer): "1 of your [Machinedramon] and 1 [Kimeramon] in the trash MAY DNA
/// digivolve into [Millenniummon] in the hand." Q2924: the [Machinedramon] source is in the BATTLE
/// area, the [Kimeramon] source in the TRASH (Q2923: this card itself, just deleted, qualifies).
/// `Op::DnaDigivolveMixedZone` re-validates [Millenniummon]'s `DnaReq` against the pair (Q2922).
fn on_deletion_dna(ctx: &ActivationCtx) -> RunResult {
    let me = ctx.controller;
    // [Machinedramon] in the BATTLE area (Q2924).
    let mach_iids: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::NAME_EXACT_MACHINEDRAMON))
        .collect();
    // [Kimeramon] in the trash + [Millenniummon] in the hand must both exist.
    let has_kime = ctx.game.trash(me).iter().any(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| query::NAME_EXACT_KIMERAMON.matches(&d))
    });
    let has_into = ctx.game.own_hand().iter().any(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| query::NAME_EXACT_MILLENNIUMMON.matches(&d))
    });
    if mach_iids.is_empty() || !has_kime || !has_into {
        return Ok(Outcome::Nothing);
    }
    // "may" → labeled yes/no gate first.
    ctx.activate_selection(&DNA_GATE, |ctx| {
        // ONE window: the hand [Millenniummon] target + the battle [Machinedramon] (left slot)
        // + the trash [Kimeramon] (right slot, a zone material).
        let into_cands: Vec<(usize, CardId)> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| query::NAME_EXACT_MILLENNIUMMON.matches(&d))
            })
            .map(|(i, c)| (i, c.clone()))
            .collect();
        let kime_cands: Vec<DnaSourceCand> = ctx
            .game
            .trash(me)
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| query::NAME_EXACT_KIMERAMON.matches(&d))
            })
            .map(|(i, c)| DnaSourceCand::Zone {
                zone: CardZone::Trash,
                index: i,
                card: c.clone(),
            })
            .collect();
        let Some(choice) = ctx.pick_dna_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: into_cands.clone(),
            },
            DnaSourceSlots::Slots {
                slots: [
                    mach_iids.into_iter().map(DnaSourceCand::Field).collect(),
                    kime_cands,
                ],
                headings: [
                    GROUP_YOUR_MACHINEDRAMON.clone(),
                    GROUP_TRASH_KIMERAMON.clone(),
                ],
            },
            None,
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let [
            DnaPickedSource::Field(mach),
            DnaPickedSource::Zone {
                zone: CardZone::Trash,
                index: kime_idx,
            },
        ] = choice.sources
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(_) = into_cands.iter().find(|(i, _)| *i == choice.target_idx) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DnaDigivolveMixedZone {
            hand_index: choice.target_idx,
            sources: [DnaSource::Field(mach), DnaSource::Trash(kime_idx)],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-015",
    name: "キメラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // Printed Red·Purple Lv.4 cost-4 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition]: Lv.4 w/[Composite] trait: Cost 3 (colourless).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["合成型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COMPOSITE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] By deleting 1 of your Digimon, delete 1 of your opponent's Digimon with the lowest DP.",
                "【進化時】【アタック時】自分のデジモン1体を消滅させることで、最もDPの低い相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊時】消滅我方1隻數碼寶貝，並消滅對方1隻DP值最低的數碼寶貝。",
                "【进化时】【攻击时】可消灭我方的1只数码宝贝，并消灭对方1只DP最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] 1 of your [Machinedramon] and 1 [Kimeramon] in the trash may DNA digivolve into [Millenniummon] in the hand.",
                "【消滅時】自分の「ムゲンドラモン」1体とトラッシュの「キメラモン」1枚で手札の「ミレニアモン」にジョグレス進化できる。",
                "【消滅時】可將我方1隻「機械邪龍獸」和1張廢卡區中的「基米拉獸」合體進化成手牌中的「千年獸」。",
                "【消灭时】可以将我方1只“无限龙兽”和废弃区中1张“奇美拉兽”合步进化成手牌中的“千年兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELETE_LOWEST_BY_SELF_DELETE_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_dna(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::COMPOSITE],
        ..CardDef::EMPTY
    };
    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Foddermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: pay (delete a friendly Digimon) → delete the lowest-DP opp Digimon.
    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[],
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the fodder evades ⇒ the "by deleting 1 of your Digimon" cost was not
    // executed ⇒ the lowest-DP opponent is NOT deleted (its pick is never asked).
    #[test]
    fn an_evaded_cost_withholds_the_lowest_dp_deletion() {
        let reg = Registry::new(vec![&CARD, &SRC4, &EVADER, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[0].hand = vec!["BT18-015".into()];
        g.players[0].deck = vec!["T-S4".into()];
        g.players[1].battle.push(inst(20, &["T-LOW"]));
        g.players[1].battle.push(inst(21, &["T-HIGH"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    panic!("no target may be asked when the cost went unpaid")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 25, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the fodder evaded (suspended, still on the field)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "§15-7-2: the cost was not executed ⇒ the lowest-DP opponent survives"
        );
    }

    // §15-7-5: an empty opponent board is the benefit being empty — the cost's gate is still
    // offered, the sacrifice really happens, and no "processing condition unmet" is reported.
    #[test]
    fn the_sacrifice_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &SRC4, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].battle.push(inst(2, &["T-FOD"]));
        g.players[0].hand = vec!["BT18-015".into()];
        g.players[0].deck = vec!["T-S4".into()];
        // p1 has no Digimon at all.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SAC_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SAC_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // the fodder, not Kimeramon itself
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the sacrifice gate was still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    #[test]
    fn digivolving_self_delete_deletes_lowest_dp_opp() {
        let reg = Registry::new(vec![&CARD, &SRC4, &FODDER, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        // The Lv.4 [Composite] source → digivolves into Kimeramon (trait line cost 3).
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].battle.push(inst(2, &["T-FOD"])); // the fodder to delete as the cost
        g.players[0].hand = vec!["BT18-015".into()];
        g.players[0].deck = vec!["T-S4".into()];
        g.players[1].battle.push(inst(20, &["T-LOW"])); // 2000 (lowest)
        g.players[1].battle.push(inst(21, &["T-HIGH"])); // 9000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // the fodder cost
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20])) // the lowest-DP opp (only one offered)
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
            "the friendly fodder was deleted (cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the lowest-DP opp (2000) was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the higher-DP opp survived"
        );
    }

    // [On Deletion] (N4): a deleted Kimeramon + a battle [Machinedramon] DNA-digivolve into a HAND
    // [Millenniummon] via the mixed-zone op. Reverting the wiring (back to a no-op) makes this fail.
    #[test]
    fn on_deletion_mixed_zone_dna_into_millenniummon() {
        static MACHINE: CardDef = CardDef {
            number: "T-MACH",
            name: "ムゲンドラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        static MILLENNI: CardDef = CardDef {
            number: "T-MIL",
            name: "ミレニアモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red, Color::Purple],
            level: CardNumber::new(7),
            dp: CardNumber::new(14000),
            play_cost: CardNumber::new(14),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: None,
                    level: Some(5),
                },
                right: DnaSourceSpec {
                    color: None,
                    level: Some(6),
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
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
        let reg = Registry::new(vec![&CARD, &MACHINE, &MILLENNI, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) turn — p1's DELETER deletes p0's Kimeramon (iid 1)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // on p1's side (turn=1) so the turn does not auto-end
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT18-015"])); // the Kimeramon to be deleted
        g.players[0].battle.push(inst(2, &["T-MACH"])); // the battle [Machinedramon] source
        g.players[0].hand = vec!["T-MIL".into()]; // [Millenniummon] in hand
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The one DNA window: the hand Millenniummon + the battle Machinedramon + the
                // trash Kimeramon (this card, just deleted).
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-MIL",
                    &["T-MACH", "BT18-015"],
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MIL")),
            "Millenniummon was DNA-digivolved into from the mixed-zone (battle + trash) sources"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the battle Machinedramon became a DNA source"
        );
        assert!(
            !c.players[0].trash.iter().any(|cc| cc == "BT18-015"),
            "the trash Kimeramon became a DNA source"
        );
    }

    // Inherited ＜Security A. +1＞: while Kimeramon is a digivolution card under a carrier.
    #[test]
    fn inherited_grants_security_attack() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-015", "T-CAR"]));
        let e = Engine::new(g, &reg);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::SecurityAttack(1)),
            "inherited ＜Security Attack +1＞"
        );
    }
}
