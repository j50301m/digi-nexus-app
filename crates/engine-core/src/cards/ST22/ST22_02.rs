//! ST22-02 Renamon（レナモン） — Yellow Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Beastkin], Data,
//! rarity SR.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [When Moving] [On Play] By trashing 1 card in your hand, you may return 1 Option
//!         card with the [Onmyōjutsu] or [Plug-In] trait from your trash to the hand.
//! Inherited: ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top
//!            security card, it isn't deleted.)
//! Security: (none)
//! JA effect: 【移動時】【登場時】自分の手札1枚を破棄することで、自分のトラッシュから、特徴に
//!            「陰陽術」/「プラグイン」を持つオプションカード1枚を手札に戻せる。
//!
//! Q&A references: Q3663.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_02::RECALL_GATE;
use crate::decision::prompt::catalog::st22_02::RETURN_PICK;
use crate::decision::prompt::catalog::st22_02::TRASH_PICK;

fn onmyojutsu_or_plug_in_option(d: LiveCard<'_>) -> bool {
    d.is_option_card()
        && onmyojutsu_or_plug_in(
            &d,
            &crate::card_query::catalog::st22_02::TRAIT_EXACT_1,
            &crate::card_query::catalog::st22_02::TRAIT_EXACT_2,
        )
}

// [When Moving] [On Play] By trashing 1 hand card, you may return 1 [Onmyōjutsu]/[Plug-In]
// Option from your trash to the hand.
const TRASH_THEN_RECALL_OPTION_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }

        if false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RECALL_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // Q1567: the cost is executed first, so the return reads the trash it produced.
            let matching = recall_candidates(ctx, p);
            let options: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
            let chosen = ctx.pick_from_cards_prompt(options, 0, 1, &RETURN_PICK)?;
            let indices: Vec<usize> = chosen
                .iter()
                .filter_map(|&j| matching.get(j).map(|(i, _)| *i))
                .collect();
            if indices.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices,
            }]))
        }),
    }),
};

/// The [Onmyōjutsu]/[Plug-In] Option cards in `p`'s trash, with their trash indices.
fn recall_candidates(ctx: &Ctx, p: Pid) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(onmyojutsu_or_plug_in_option)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

pub static CARD: CardDef = CardDef {
    number: "ST22-02",
    name: "レナモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Moving] [On Play]",
            "【移動時】【登場時】",
            "【移動時】【登場時】",
            "【移动时】【登场时】",
        )),
        text: PromptText::new(
            "[When Moving] [On Play] By trashing 1 card in your hand, you may return 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your trash to the hand.",
            "【移動時】【登場時】自分の手札1枚を破棄することで、自分のトラッシュから、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚を手札に戻せる。",
            "【移動時】【登場時】廢除我方手牌1張，從我方廢卡區中，可將1張擁有「陰陽術」/「外掛程式」特徵的行動卡放回手牌。",
            "【移动时】【登场时】可丢弃我方的1张手牌，并可以从我方的废弃区中，将1张拥有“阴阳术”/“插件”特征的选项卡牌放回到手牌中。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::WhenMoving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_THEN_RECALL_OPTION_STAGES,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_THEN_RECALL_OPTION_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Plug-In] Option — the recall candidate.
    static PLUG_OPT: CardDef = CardDef {
        number: "T-POPT",
        name: "Plug Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        traits: &[crate::TypeTrait::PLUG_IN],
        ..CardDef::EMPTY
    };
    // An Option WITHOUT the traits — never a candidate.
    static PLAIN_OPT: CardDef = CardDef {
        number: "T-VOPT",
        name: "Plain Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // An [Onmyōjutsu] DIGIMON — right trait, wrong card type ("Option card").
    static ONMYO_D: CardDef = CardDef {
        number: "T-ONMD",
        name: "Onmyomon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ONMY_JUTSU],
        ..CardDef::EMPTY
    };
    static UP4: CardDef = CardDef {
        number: "T-UP4",
        name: "Up4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &PLUG_OPT, &PLAIN_OPT, &ONMYO_D, &UP4, &FILLER])
    }

    // §4-17-1 / Appendix A: the breeding→battle MOVE fires `[When Moving]` — cost paid
    // (hand card trashed), then the trash Option recalled.
    #[test]
    fn fires_on_breeding_move() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Draw;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[0].trash = vec!["T-POPT".into()];
        g.players[0].breeding.push(inst(7, &["ST22-02"]));
        let mut e = Engine::new(g, &reg);
        // Draw → Breeding (draws 1 → the hand card the cost will trash).
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        // Breeding → Main: the §6-4 mode choice pauses; answer "move" (index 1).
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert_eq!(
            e.answer_choice(Answer::Number(1)),
            StepResult::AwaitDecision
        );
        // The [When Moving] gate → trash pick → recall pick.
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(RECALL_GATE.text().clone())
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(TRASH_PICK.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(RETURN_PICK.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 7),
            "the breeding Digimon moved to battle"
        );
        assert_eq!(c.players[0].hand, vec!["T-POPT".to_string()], "recalled");
        assert_eq!(c.players[0].trash, vec!["T-FILL".to_string()], "cost paid");
    }

    // [On Play] fires the same body; only the trait-matching OPTION is offered (the no-trait
    // Option and the [Onmyōjutsu] Digimon are not candidates).
    #[test]
    fn on_play_pays_cost_then_recalls_matching_option_only() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST22-02".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-VOPT".into(), "T-POPT".into(), "T-ONMD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(RECALL_GATE.text().clone())
        );
        match e.decision().expect("trash pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(options, &vec!["T-FILL".to_string()]);
            }
            other => panic!("unexpected {other:?}"),
        }
        r = e.answer_choice(Answer::Indices(vec![0]));
        assert_eq!(r, StepResult::AwaitDecision);
        match e.decision().expect("recall pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-POPT".to_string()],
                    "only the [Plug-In] OPTION qualifies"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 2, "play cost 3 paid");
        assert_eq!(c.players[0].hand, vec!["T-POPT".to_string()]);
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "cost paid"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-VOPT".to_string())
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-ONMD".to_string())
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-POPT".to_string())
        );
    }

    // Declining the gate pays nothing and recalls nothing.
    #[test]
    fn decline_is_a_noop() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST22-02".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-POPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string()],
            "no cost paid"
        );
        assert_eq!(c.players[0].trash, vec!["T-POPT".to_string()], "no recall");
    }

    // ＜Barrier＞ is INHERITED-only: granted to the host while ST22-02 is a digivolution
    // card; ST22-02 as the battle-area TOP has no Barrier (the printed side has no icon).
    #[test]
    fn barrier_is_inherited_only() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["ST22-02", "T-UP4"]));
        g.players[0].battle.push(inst(2, &["ST22-02"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "the host gains the inherited ＜Barrier＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Barrier),
            "no Barrier as the top card"
        );
    }

    // §15-7-5 (ruling 99): with a hand card to trash the gate is offered even when nothing matching
    // can be returned. Opting in really trashes the hand card, the return half finds nothing, and no
    // §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_trash_gate_is_offered_with_nothing_to_return() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST22-02".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-VOPT".into()]; // an Option WITHOUT the traits
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision, "the gate is still offered");
        let d = e.decision().expect("decision").clone();
        assert!(
            matches!(d.kind, DecisionKind::YesNo | DecisionKind::Optional { .. })
                && d.prompt.intent == PickIntent::MayActivate,
            "it is the activation gate"
        );
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the cost really was paid — the hand card is in the trash"
        );
        assert!(c.players[0].hand.is_empty(), "nothing came back to hand");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = registry();
            let mut g = crate::cards::common::choice_obligation_game(5, 10);
            g.players[0].hand = vec!["ST22-02".into(), "T-FILL".into()];
            g.players[0].trash = vec!["T-POPT".into()];
            g.players[0].deck = vec!["T-FILL".into(); 3];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                },
            );
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, RETURN_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(c.players[seat].trash.iter().any(|v| v == "T-FILL"));
            assert!(c.players[seat].trash.iter().any(|v| v == "T-POPT"));
            assert!(c.players[seat].hand.iter().all(|v| v != "T-POPT"));
        }
    }
}
