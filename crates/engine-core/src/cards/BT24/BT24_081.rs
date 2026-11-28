//! BT24-081 Titamon + SkullBaluchimon.
//! digimon; purple, green; play cost 14; level 7; DP 14000.
//! Traits: Shaman, Titan, TS.
//! Form: Mega. Attribute: Virus.
//! Digivolve:
//! purple/green Lv.6: Cost 4.
//! Effect:
//! ＜Rush＞ ＜Piercing＞ ＜Execute＞[On Play] [When Digivolving] [When Attacking] By trashing 1 card in your hand, delete all of your opponent's Digimon with the lowest level.[On Deletion] You may play 1 [Titamon] or 1 level 5 or lower Digimon card with the [Titan] trait from your trash without paying the cost.(Rule) Trait: Has [Demon] Type.
//! [Special Play Condition] Assembly -6: [Titamon]×[SkullBaluchimon]
//! Inherited:
//! None.
//! Security:
//! None.

use crate::card_query::catalog::bt24_081 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_081::COST_GATE;
use crate::decision::prompt::catalog::bt24_081::COST_PICK;
use crate::decision::prompt::catalog::bt24_081::ON_DELETION_GATE;

/// The Assembly slot predicates: exact-name (alias-aware) matches for the two "×" materials.
fn is_titamon(def: LiveCard<'_>) -> bool {
    query::NAME_EXACT_TITAMON.matches(&def)
}
fn is_skullbaluchimon(def: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&def)
}

/// The `[On Deletion]` `accept`: a [Titamon] (any level) OR a Lv≤5 [Titan]-trait Digimon card.
fn is_titamon_or_lv5_titan(d: LiveCard<'_>) -> bool {
    if d.printed_card_type() != CardType::Digimon {
        return false;
    }
    query::NAME_EXACT_TITAMON.matches(&d)
        || (d.printed_level().matches(|l| l <= 5)
            && crate::card_query::catalog::bt24_081::TRAIT_EXACT_1.matches(&d))
}

/// "all of your opponent's lowest level Digimon" — every opponent Digimon at the minimum level.
fn lowest_level_opponents(ctx: &Ctx) -> Vec<Iid> {
    let with_levels: Vec<(Iid, CardNumber<u8>)> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .map(|iid| {
            (
                iid.clone(),
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level()),
            )
        })
        .collect();
    let min = CardNumber::lowest(with_levels.iter().map(|(_, l)| *l));
    if !min.exists() {
        return Vec::new();
    };
    with_levels
        .into_iter()
        .filter(|(_, l)| *l == min)
        .map(|(iid, _)| iid)
        .collect()
}

/// `[On Play]`/`[When Digivolving]`/`[When Attacking]`: by trashing 1 hand card → delete all of the
/// opponent's lowest-level Digimon. The `[When Attacking]` entry is gated to the self-trigger.
const BY_TRASH_DELETE_LOWEST_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if let Event::Attacking { iid, .. } = ctx.event.clone()
            && Some(&iid) != ctx.self_iid.as_ref()
        {
            return false;
        }

        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the targets are read on the post-cost board.
            let ops = Simultaneous::Delete {
                targets: lowest_level_opponents(ctx).into_iter().collect(),
            }
            .into_ops();
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// `[On Deletion]`: you may play 1 [Titamon] or a Lv≤5 [Titan] Digimon from the trash for free.
fn on_deletion_play_from_trash(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        is_titamon_or_lv5_titan,
        &ON_DELETION_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT24-081",
    name: "タイタモン+スカルバルキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        // §4-24 dual colour = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["鬼人型"],
    properties: &[Property::Rush, Property::Piercing, Property::Execute],
    // [Special Play Condition] Assembly -6: [Titamon]×[SkullBaluchimon] (§7-3-1, two name slots count 1).
    assembly: Some(AssemblyReq {
        discount: 6,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: None,
                is: is_titamon,
                count: 1,
            },
            AssemblySlot {
                level: None,
                is: is_skullbaluchimon,
                count: 1,
            },
        ]),
        distinct_names: false,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking]",
                "【登場時】【進化時】【アタック時】",
                "【登場時】【進化時】【攻擊時】",
                "【登场时】【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] By trashing 1 card in your hand, delete all of your opponent's Digimon with the lowest level.",
                "【登場時】【進化時】【アタック時】自分の手札1枚を破棄することで、最もLv.の低い相手のデジモン全てを消滅させる。",
                "【登場時】【進化時】【攻擊時】廢除我方手牌1張，並消滅對方全數Lv.最低的數碼寶貝。",
                "【登场时】【进化时】【攻击时】可丢弃我方的1张手牌，并消灭对方所有Lv.数值最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Titamon] or 1 level 5 or lower Digimon card with the [Titan] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、「タイタモン」か特徴に「タイタン族」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張「泰坦獸」或擁有「泰坦族」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张“泰坦兽”或拥有“泰坦族”特征且等级不高于Lv.5的数码宝贝卡牌。",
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
                stages: &BY_TRASH_DELETE_LOWEST_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &BY_TRASH_DELETE_LOWEST_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &BY_TRASH_DELETE_LOWEST_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_from_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The two Assembly materials.
    static TITAMON: CardDef = CardDef {
        number: "T-TITA",
        name: "タイタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::TITAN],
        ..CardDef::EMPTY
    };
    static SKULLB: CardDef = CardDef {
        number: "T-SKB",
        name: "スカルバルキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::TITAN],
        ..CardDef::EMPTY
    };
    // Opponent Digimon of two levels (the mass-delete targets).
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Foddermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.6 Purple source for the digivolve line (accepts the printed purple Lv.6 line).
    static SRC6: CardDef = CardDef {
        number: "T-SRC6",
        name: "Sourcesixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn static_shape() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual colour = OR lines"
        );
        assert!(CARD.properties.contains(&Property::Rush));
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(CARD.properties.contains(&Property::Execute));
        // (Rule) Has [Demon] → in effective traits.
        assert!(test_base_traits(&CARD).any(|t| t == "鬼人型"));
        // Assembly: discount 6, TWO name slots each count 1.
        let asm = CARD.assembly.as_ref().expect("assembly");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 6);
        assert_eq!(slots.len(), 2);
        assert!(slots.iter().all(|s| s.count == 1));
        assert!(
            (slots[0].is)(LiveCard::loose(&TITAMON)) && (slots[1].is)(LiveCard::loose(&SKULLB))
        );
        // On-Deletion accept: Titamon (Lv.6) qualifies by name; a Lv.5 [Titan] qualifies by trait.
        assert!(
            is_titamon_or_lv5_titan(LiveCard::loose(&TITAMON)),
            "Titamon any level (name)"
        );
        assert!(
            is_titamon_or_lv5_titan(LiveCard::loose(&SKULLB)),
            "Lv.5 [Titan] qualifies"
        );
        assert!(
            !is_titamon_or_lv5_titan(LiveCard::loose(&OPP5)),
            "a non-Titan Lv.5 does not"
        );
    }

    // M1 Assembly: play BT24-081 from hand placing a [Titamon] AND a [SkullBaluchimon] from the trash
    // underneath; pay play cost 14 − 6 = 8.
    #[test]
    fn assembly_places_both_named_materials_and_flat_discounts() {
        let reg = Registry::new(vec![&CARD, &TITAMON, &SKULLB]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3; // pay 8 → −5
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-081".into()];
        g.players[0].trash = vec!["T-TITA".into(), "T-SKB".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Assembly {
            player: 0,
            hand_idx: 0,
            trash_indices: vec![0, 1],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            // The test verifies the Assembly landing, not the payoff — decline the [On Play] "by
            // trashing 1 card" gate and the end-of-turn ＜Execute＞ attack mode-pick (Number 0).
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let inst0 = c.players[0].battle.first().expect("BT24-081 landed");
        assert_eq!(
            inst0.stack(),
            vec!["T-SKB".to_string(), "T-TITA".into(), "BT24-081".into()],
            "both materials underneath, the Assembly card on top"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "both materials left the trash"
        );
        assert_eq!(c.memory, -5, "play cost 14 − 6 = 8 paid (3 − 8 = −5)");
    }

    // [On Play] via a hard play: by trashing 1 hand card, all lowest-level opponent Digimon (the two
    // Lv.3s) are deleted; the Lv.5 survives.
    #[test]
    fn on_play_by_trash_deletes_all_lowest_level() {
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP5, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 14;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-081".into(), "T-FOD".into()]; // T-FOD is the trash fodder
        g.players[1].battle.push(inst(10, &["T-O3"], false));
        g.players[1].battle.push(inst(11, &["T-O3"], false));
        g.players[1].battle.push(inst(12, &["T-O5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 #1 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.3 #2 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Lv.5 survived"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FOD".to_string()),
            "the cost card was trashed"
        );
    }

    // Declining the cost gate → nothing is trashed and nothing deleted.
    #[test]
    fn declining_the_cost_gate_deletes_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP3, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 14;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-081".into(), "T-FOD".into()];
        g.players[1].battle.push(inst(10, &["T-O3"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the "by" cost
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "declined → the Lv.3 survives"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FOD".to_string()),
            "no hand card trashed"
        );
    }

    // §15-7-4/-5: the opponent fields nothing → the gate is still offered; answering yes really
    // trashes the hand card and the mass delete is simply skipped.
    #[test]
    fn the_cost_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 14;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-081".into(), "T-FOD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&COST_GATE)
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
                        == Some(&COST_GATE)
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
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to delete");
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FOD".to_string()),
            "the cost was really paid — the hand card was trashed"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [On Deletion]: when BT24-081 is deleted, it may play a [Titamon] from the trash for free.
    #[test]
    fn on_deletion_plays_titamon_from_trash() {
        // A p1 [Main] deleter that removes the carrier at iid 1.
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
        let reg = Registry::new(vec![&CARD, &TITAMON, &DEL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-081"], false));
        g.players[0].trash = vec!["T-TITA".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "BT24-081 was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TITA")),
            "a [Titamon] was played from the trash for free"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-TITA".to_string()),
            "the trash Titamon was consumed"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into the fusion by trashing 1 hand card deletes all opponent lowest-level Digimon.
    #[test]
    fn when_digivolving_by_trash_deletes_all_lowest_level() {
        let reg = Registry::new(vec![&CARD, &SRC6, &OPP3, &OPP5, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 14;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC6"], false));
        g.players[0].hand = vec!["BT24-081".into(), "T-FOD".into()];
        g.players[1].battle.push(inst(10, &["T-O3"], false));
        g.players[1].battle.push(inst(11, &["T-O3"], false));
        g.players[1].battle.push(inst(12, &["T-O5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 #1 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.3 #2 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Lv.5 survived"
        );
    }

    // Box coverage: [When Attacking] (effect[2], same body, self-gated) — attacking with
    // the fusion by trashing 1 hand card deletes all opponent lowest-level Digimon.
    #[test]
    fn when_attacking_by_trash_deletes_all_lowest_level() {
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP5, &FODDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT24-081"], false));
        g.players[0].hand = vec!["T-FOD".into()];
        g.players[1].battle.push(inst(10, &["T-O3"], false));
        g.players[1].battle.push(inst(12, &["T-O5"], true)); // suspended → a legal attack target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(12),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-level (Lv.3) opponent Digimon was deleted by the attack-declaration box"
        );
    }
}
