//! BT23-088 K — Tamer / Purple / play cost 3 / [CS].
//! [Effect]
//!   [Start of Your Main Phase] By trashing 1 card with the [Undead], [Dark Animal] or [CS] trait
//!     from your hand, gain 1 memory.
//!   [End of Your Turn] By deleting this Tamer, 1 of your Digimon may digivolve into a level 5 or
//!     lower Digimon card with the [Undead] or [Dark Animal] trait in the trash without paying the
//!     cost.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_088::DELETE_GATE;
use crate::decision::prompt::catalog::bt23_088::INTO_PICK;
use crate::decision::prompt::catalog::bt23_088::SOURCE_PICK;
use crate::decision::prompt::catalog::bt23_088::TRASH_GATE;
use crate::decision::prompt::catalog::bt23_088::TRASH_PICK;

/// "1 card with the [Undead], [Dark Animal] or [CS] trait" — the hand-trash cost.
fn cost_trait(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt23_088::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt23_088::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt23_088::TRAIT_EXACT_3.matches(&d)
}

/// "a level 5 or lower Digimon card with the [Undead] or [Dark Animal] trait" — the digivolve
/// target in trash (NO [CS] here, unlike the hand-trash cost).
fn undead_dark_lv5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && (crate::card_query::catalog::bt23_088::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt23_088::TRAIT_EXACT_2.matches(&d))
}

/// `[Start of Your Main Phase]`: by trashing 1 [Undead]/[Dark Animal]/[CS] hand card, gain 1 memory.
const START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| cost_trait(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: p,
            delta: 1,
        }]))
    }),
});

/// The trash slots `source` could digivolve into (§8-1-1: the free digivolve never waives the
/// digivolution requirements).
fn trash_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt23_088::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| undead_dark_lv5(d),
    )
}

/// `(trash index, card)` for each Lv.5-or-lower [Undead]/[Dark Animal] Digimon card in the trash
/// some field source could digivolve into.
fn trash_targets(ctx: &Ctx) -> Vec<(usize, CardId)> {
    let mut slots: Vec<usize> = Vec::new();
    for s in ctx.all_digimons(Filter::your_digimon()) {
        for i in trash_slots(ctx, s) {
            if !slots.contains(&i) {
                slots.push(i);
            }
        }
    }
    slots.sort_unstable();
    let trash = ctx.game.trash(ctx.controller);
    slots
        .into_iter()
        .filter_map(|i| trash.get(i).map(|c| (i, c.clone())))
        .collect()
}

/// `[End of Your Turn]`: by deleting this Tamer, 1 of your Digimon digivolves into a Lv.5-or-lower
/// [Undead]/[Dark Animal] Digimon card in the trash for free (requirements enforced).
static END_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DELETE_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: the trash slots and the sources are read, and chosen, on the board the
            // delete left (this Tamer is now in the trash, and is not a candidate for itself).
            let cands = trash_targets(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((trash_index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &INTO_PICK)?
                .first()
                .and_then(|&pos| cands.get(pos).cloned())
            else {
                return Ok(Outcome::Nothing);
            };
            let valid_sources: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|s| trash_slots(ctx, s.clone()).contains(&trash_index))
                .collect();
            let Some(target) = ctx
                .pick_from_iids_prompt(valid_sources, 1, 1, &SOURCE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            // 「コストを支払わずに」: the payment is waived, the printed line still binds
            // (§2-3-5-2, Q4452, Q1740) and no parked reduction is consumed.
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
                controller: ctx.controller,
                target,
                trash_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt23_088::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-088",
    name: "K",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 card with the [Undead], [Dark Animal] or [CS] trait from your hand, gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴に「アンデッド型」/「魔獣型」/「CS」を持つカード1枚を破棄することで、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張擁有「不死型」/「魔獸型」/「CS」特徵的卡片，記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“不死型”/“魔兽型”/“CS”特征的卡牌，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By deleting this Tamer, 1 of your Digimon may digivolve into a level 5 or lower Digimon card with the [Undead] or [Dark Animal] trait in the trash without paying the cost.",
                "【自分のターン終了時】このテイマーを消滅させることで、自分のデジモン1体をトラッシュの特徴に「アンデッド型」/「魔獣型」を持つLv.5以下のデジモンカードにコストを支払わずに進化できる。",
                "【我方回合結束時】消滅此馴獸師，我方1隻數碼寶貝不需耗費消耗值即可進化成廢卡區中擁有「不死型」/「魔獸型」特徵Lv.5以下的數碼寶貝卡。",
                "【我方的回合结束时】可消灭此驯兽师，并可以不支付费用将我方1只数码宝贝进化成废弃区中拥有“不死型”/“魔兽型”且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_STAGES,
            },
        ),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDEAD_HAND: CardDef = CardDef {
        number: "T-UH",
        name: "UndeadHandmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    // A Lv.3 purple base (the digivolve source of UNDEAD5).
    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Dark Animal] trash target whose line accepts a purple Lv.3 for 3.
    static UNDEAD5: CardDef = CardDef {
        number: "T-U5",
        name: "DarkAnimal4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        ..CardDef::EMPTY
    };
    // A Lv.6 [Undead] — excluded from the digivolve pool ("level 5 or lower").
    static UNDEAD6: CardDef = CardDef {
        number: "T-U6",
        name: "Undead6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: trash the [Undead] hand card → +1 memory.
    #[test]
    fn start_of_main_trashes_for_memory() {
        let reg = Registry::new(vec![&CARD, &UNDEAD_HAND, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-088"]));
        g.players[0].hand = vec!["T-FILL".into(), "T-UH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 4, "gained 1 memory");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-UH"),
            "the [Undead] hand card was trashed"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the non-matching card stayed in hand"
        );
    }

    // [End of Your Turn]: delete K → the Lv.3 Digimon digivolves into the trash [Dark Animal] Lv.4
    // for free (memory untouched; the Lv.6 [Undead] is never offered).
    // §15-7-2: K can't be deleted by effects ⇒ the "by deleting this Digimon" cost was
    // not executed ⇒ NO free digivolve from the trash.
    #[test]
    fn an_undeletable_self_withholds_the_free_digivolve() {
        let reg = Registry::new(vec![&CARD, &BASE3, &UNDEAD5, &UNDEAD6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 40;
        let mut me = inst(1, &["BT23-088"]);
        me.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(me);
        g.players[0].battle.push(inst(2, &["T-B3"]));
        g.players[0].trash = vec!["T-U6".into(), "T-U5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the self-delete cost was blocked"
        );
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the Digimon survives");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-B3"),
            "§15-7-2: the cost was not executed ⇒ no digivolve from the trash"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-U5"),
            "the [Dark Animal] stays in the trash"
        );
    }

    #[test]
    fn end_of_turn_deletes_self_and_digivolves_from_trash() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &BASE3, &UNDEAD5, &UNDEAD6, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 2;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["BT23-088"]));
            g.players[0].battle.push(inst(2, &["T-B3"]));
            g.players[0].trash = vec!["T-U6".into(), "T-U5".into()]; // only T-U5 (Lv.4) is eligible
            g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
            g.players[1].deck = vec!["T-FILL".into(); 3]; // the next turn's draw
            let mut e = Engine::new(g, &reg);
            let mut saw_benefit = false;
            let mut r = e.act(Action::AdvancePhase); // Main → end of turn fires [End of Your Turn]
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { min, max, .. } => {
                        assert_eq!(
                            e.decision().unwrap().prompt.label.as_ref(),
                            Some(INTO_PICK.text())
                        );
                        assert_eq!((min, max), (0, 1));
                        saw_benefit = true;
                        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                        assert!(e.game().players[0].trash.iter().any(|x| x == "BT23-088"));
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(
                saw_benefit,
                "the optional benefit was offered after payment"
            );
            let c = e.committed();
            assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
            assert!(c.players[0].trash.iter().any(|x| x == "BT23-088"));
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. }))
            );
            if accept {
                assert!(
                    !c.players[0].battle.iter().any(|i| i.iid == 1),
                    "K deleted itself (the cost)"
                );
                assert!(
                    c.players[0].trash.iter().any(|x| x == "BT23-088"),
                    "K in the trash"
                );
                let src = c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("the Digimon survives");
                assert_eq!(
                    src.stack_top().map(String::as_str),
                    Some("T-U5"),
                    "digivolved into the Lv.4 [Dark Animal] from the trash (the sole eligible pick)"
                );
                assert!(
                    c.players[0].trash.iter().any(|x| x == "T-U6"),
                    "the Lv.6 [Undead] stayed in the trash"
                );
            } else {
                assert_eq!(
                    c.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .unwrap()
                        .stack(),
                    vec!["T-B3".to_string()]
                );
                assert!(c.players[0].trash.iter().any(|x| x == "T-U5"));
                assert_eq!(c.players[0].deck.len(), 3);
            }
        }
    }

    // §15-7-4/-5 "level 5 or lower": only a Lv.6 [Undead] in the trash → no legal pair, yet the
    // gate is still offered; answering yes deletes K and the digivolve is simply skipped.
    #[test]
    fn the_delete_gate_is_offered_with_only_a_lv6_target() {
        let reg = Registry::new(vec![&CARD, &BASE3, &UNDEAD6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-088"]));
        g.players[0].battle.push(inst(2, &["T-B3"]));
        g.players[0].trash = vec!["T-U6".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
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
                    == Some(&DELETE_GATE)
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
                        == Some(&DELETE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with no eligible target");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid — K deleted itself"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-B3"),
            "no digivolve happened"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BASE3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-B3"]));
        g.players[0].security = vec!["BT23-088".into()];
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
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-088")),
            "K played from security for free"
        );
    }
}
