//! ST23-12 Chiropmon（キロプモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie,
//! [Mammal / Glowing Dawn / BEATBREAK], Virus.
//! Digivolve: Purple Lv.2: Cost 0 / [Special Digivolution Condition] [Digivolve] Lv.2
//!   w/[Glowing Dawn] trait: Cost 0 (both lines listed; the trait line is colour-free).
//! Effect: [On Play] By trashing the bottom face-down card from under any of your Tamers, you
//!           may return 1 Digimon card with the [Glowing Dawn] trait from your trash to the
//!           hand.
//! Inherited: ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon
//!           it battled.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st23_12::RECALL_GATE;
use crate::decision::prompt::catalog::st23_12::RECALL_PICK;

// [On Play]: pay the §15-7 stored-card trash, then return 1 [Glowing Dawn] Digimon card from
// the trash (as it stands after the cost) to the hand.
static ON_PLAY_RECALL_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RECALL_GATE),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Process(|ctx, _| recall_glowing_dawn(ctx)),
});

/// Step 2 of `on_play_recall`: return 1 [Glowing Dawn] DIGIMON card from the current trash to
/// the hand (a mandatory pick; nothing when the trash holds none).
fn recall_glowing_dawn(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let matching: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && glowing_dawn(&d, &crate::card_query::catalog::st23_12::TRAIT_EXACT_1)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if matching.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let options: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
    let chosen = ctx.pick_from_cards_prompt(options, 0, 1, &RECALL_PICK)?;
    let Some(idx) = chosen
        .first()
        .and_then(|&j| matching.get(j))
        .map(|(i, _)| *i)
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST23-12",
    name: "キロプモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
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
        },
        // [Special Digivolution Condition]: Lv.2 w/[Glowing Dawn] trait, any colour.
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["グローイングドーン"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::MAMMAL,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] By trashing the bottom face-down card from under any of your Tamers, you may return 1 Digimon card with the [Glowing Dawn] trait from your trash to the hand.",
            "【登場時】自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、自分のトラッシュから、特徴「グローイングドーン」を持つデジモンカード1枚を手札に戻せる。",
            "【登場時】從最下面廢除1張我方馴獸師下面背面朝上的卡片，從我方廢卡區中，可將1張擁有「灼熱黎明」特徵的數碼寶貝卡放回手牌。",
            "【登场时】可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并可以从我方的废弃区中，将1张拥有“光辉黎明”特征的数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_RECALL_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Glowing Dawn] Digimon card — the only legal recall target.
    static T_GDD: CardDef = CardDef {
        number: "T-GDD",
        name: "Dawnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A Digimon WITHOUT the trait — filtered out.
    static T_NGD: CardDef = CardDef {
        number: "T-NGD",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Glowing Dawn] OPTION — the trait alone doesn't qualify ("Digimon card").
    static T_GDO: CardDef = CardDef {
        number: "T-GDO",
        name: "Dawn Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    static T_TAM: CardDef = CardDef {
        number: "T-TAM",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static T_STORE: CardDef = CardDef {
        number: "T-STORE",
        name: "Storedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain Lv.4 top to carry the inherited ＜Retaliation＞.
    static T_TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn stocked_tamer(iid: crate::Iid, stored: &[&str]) -> Instance {
        let mut i = inst(iid, &["T-TAM"]);
        i.set_stored_facedown(stored.iter().map(|c| c.to_string()).collect());
        i
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &T_GDD, &T_NGD, &T_GDO, &T_TAM, &T_STORE, &T_TOP,
        ])
    }

    // Happy path: pay the stored-card trash → ONLY the [Glowing Dawn] DIGIMON card is offered
    // (the trait-less Digimon and the GD Option are not), and it returns to the hand.
    #[test]
    fn on_play_recalls_only_gd_digimon_cards() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST23-12".into()];
        g.players[0].trash = vec!["T-GDD".into(), "T-NGD".into(), "T-GDO".into()];
        g.players[0].battle.push(stocked_tamer(5, &["T-STORE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("gate").prompt.processing_label.as_ref(),
            Some(RECALL_GATE.text())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-GDD".to_string()],
                    "non-GD Digimon and GD Option are not candidates"
                );
            }
            other => panic!("unexpected decision {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 7, "play cost 3 paid (10 → 7)");
        assert_eq!(
            c.players[0].hand,
            vec!["T-GDD".to_string()],
            "recalled to hand"
        );
        assert_eq!(
            c.players[0].trash,
            vec![
                "T-NGD".to_string(),
                "T-GDO".to_string(),
                "T-STORE".to_string()
            ],
            "the cost card appended; the recalled card left"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert!(
            tamer.stored_facedown().is_empty(),
            "the stored card paid the cost"
        );
    }

    // §15-7-2 fail-closed: no stocked Tamer → the cost is unpayable, nothing is asked.
    #[test]
    fn skips_without_a_stocked_tamer() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST23-12".into()];
        g.players[0].trash = vec!["T-GDD".into()];
        g.players[0].battle.push(inst(5, &["T-TAM"])); // a Tamer with NOTHING stored
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no questions"
        );
        let c = e.committed();
        assert_eq!(c.players[0].trash, vec!["T-GDD".to_string()], "untouched");
        assert!(c.players[0].hand.is_empty());
    }

    // E-3 / §15-7-5: a stocked Tamer but no eligible trash card — the gate IS asked
    // (the cost card is face-down and could be the [Glowing Dawn] Digimon). Paying it when the
    // stored card is NOT one: the cost stands, nothing is returned.
    #[test]
    fn gate_is_asked_when_payable_even_without_a_gd_digimon_in_trash() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST23-12".into()];
        g.players[0].trash = vec!["T-NGD".into(), "T-GDO".into()];
        g.players[0].battle.push(stocked_tamer(5, &["T-STORE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the gate is asked whenever the cost is payable (E-3)"
        );
        assert_eq!(
            e.decision().expect("gate").prompt.processing_label.as_ref(),
            Some(RECALL_GATE.text())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::Idle,
            "paid; the trashed card is not a [Glowing Dawn] Digimon ⇒ nothing to return"
        );
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert!(tamer.stored_facedown().is_empty(), "the cost was paid");
        assert_eq!(
            c.players[0].trash,
            vec![
                "T-NGD".to_string(),
                "T-GDO".to_string(),
                "T-STORE".to_string()
            ],
            "the cost card joined the trash; nothing was recalled"
        );
        assert!(c.players[0].hand.is_empty());
    }

    // §B-3a (spec E-3 board): the trash has NO [Glowing Dawn] Digimon, but the Tamer's
    // bottom face-down card IS one. The gate is asked; paying it puts that card in the trash,
    // and the continuation — reading the post-cost trash — offers and returns it to the hand.
    #[test]
    fn the_cost_card_itself_can_be_recalled() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["ST23-12".into()];
        g.players[0].trash = vec!["T-NGD".into()];
        g.players[0].battle.push(stocked_tamer(5, &["T-GDD"])); // the stored card is a GD Digimon
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("gate").prompt.processing_label.as_ref(),
            Some(RECALL_GATE.text())
        );
        // Paying the cost trashes the [Glowing Dawn] Digimon — now the sole candidate, offered
        // as a forced single-option pick (shows a forced target).
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-GDD".to_string()],
                    "the just-trashed cost card is the candidate"
                );
            }
            other => panic!("unexpected decision {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-GDD".to_string()],
            "the cost card came back to the hand"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-NGD".to_string()],
            "…and left the trash again"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert!(
            tamer.stored_facedown().is_empty(),
            "the stored card paid the cost"
        );
    }

    // Inherited ＜Retaliation＞ applies while Chiropmon is a digivolution card under a top.
    #[test]
    fn grants_inherited_retaliation_to_the_carrier() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["ST23-12", "T-TOP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    // As the active TOP card the printed box has no ＜Retaliation＞ — inherited only.
    #[test]
    fn no_retaliation_when_top_of_stack() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["ST23-12"]));
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = registry();
            let mut g = crate::cards::common::choice_obligation_game(10, 50);
            g.players[0].hand = vec!["ST23-12".into()];
            g.players[0].battle.push(stocked_tamer(5, &["T-GDD"]));
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                },
            );
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, RECALL_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert_eq!(c.players[seat].trash, vec!["T-GDD".to_string()]);
            assert!(c.players[seat].hand.iter().all(|v| v != "T-GDD"));
        }
    }
}
