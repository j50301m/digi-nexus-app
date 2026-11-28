//! EX9-047 Eyesmon.
//! digimon; black; play cost 7; level 4; DP 7000.
//! Traits: Dark Dragon.
//! Form: Champion. Attribute: Virus.
//! Digivolve:
//! black Lv.3: Cost 3.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] [Eyesmon: Scatter Mode]: Cost 1
//! ＜Rush＞ ＜Collision＞[On Deletion] You may return 1 Digimon card with [Negamon] in its text from your trash to the hand.
//! [Special Play Condition] Assembly -3: 4 [Eyesmon: Scatter Mode]When this would be played, by placing the specified cards from the trash under it, reduce the play cost.
//! Inherited:
//! [All Turns] This Digimon gets +1000 DP.
//! Security:
//! None.

use crate::card_query::catalog::ex9_047 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_047::RETURN_GATE;
use crate::decision::prompt::catalog::ex9_047::RETURN_PICK;

/// Assembly slot predicate: a card named [Eyesmon: Scatter Mode] (alias-aware, §A7).
fn is_scatter_mode(def: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&def)
}

/// `[On Deletion]`: you may return 1 [Negamon]-text Digimon card from your trash to your hand.
/// "[Negamon] in its text" (Q4802) = the curated `has_negamon_in_text`, which the typed
/// `CardFilter` can't express — so we build the trash-index candidate list inline and present the
/// cards, mapping the picked list position back to its trash index (BT25-076 idiom).
fn on_deletion_return_negamon(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // (trash index, card) of [Negamon]-text Digimon cards in your trash.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::ex9_047::TEXT_NEGAMON.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(trash_idx, _)) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![trash_idx],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-047",
    name: "アイズモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Eyesmon: Scatter Mode]: Cost 1.
        DigivolveReq {
            name_exact: Some("アイズモン：スキャッターモード"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    properties: &[Property::Rush, Property::Collision],
    // [Special Play Condition] Assembly -3: 4 [Eyesmon: Scatter Mode] (§7-3-1 single slot, count 4).
    assembly: Some(AssemblyReq {
        discount: 3,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: is_scatter_mode,
            count: 4,
        }]),
        distinct_names: false,
    }),
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] You may return 1 Digimon card with [Negamon] in its text from your trash to the hand.",
            "【消滅時】自分のトラッシュから、「ネガーモン」の記述があるデジモンカード1枚を手札に戻せる。",
            "【消滅時】從我方廢卡區中，可將1張有記載「負面獸」的數碼寶貝卡放回手牌。",
            "【消灭时】可以从我方的废弃区中，将1张记述有“负面兽”的数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_return_negamon(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The Assembly material — [Eyesmon: Scatter Mode] (Lv.4).
    static SCATTER: CardDef = CardDef {
        number: "EX9-048",
        name: "アイズモン：スキャッターモード",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    // A [Negamon]-text Digimon (uses EX9-054's number so `has_negamon_in_text` matches it).
    static NEGA_TEXT: CardDef = CardDef {
        number: "EX9-054",
        name: "レアレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    // A non-[Negamon]-text Digimon (never a return candidate).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter that removes the carrier at iid 1 (drives [On Deletion]).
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_shape() {
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.dp, 7000);
        assert!(CARD.properties.contains(&Property::Rush));
        assert!(CARD.properties.contains(&Property::Collision));
        assert_eq!(
            CARD.digivolve[1].name_exact,
            Some("アイズモン：スキャッターモード")
        );
        // Assembly: discount 3, ONE slot count 4, name [Eyesmon: Scatter Mode].
        let asm = CARD.assembly.as_ref().expect("assembly");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 3);
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].count, 4);
        assert!((slots[0].is)(LiveCard::loose(&SCATTER)));
        assert!(!(slots[0].is)(LiveCard::loose(&PLAIN)));
    }

    // M1 Assembly: play EX9-047 from hand placing FOUR [Eyesmon: Scatter Mode] from the trash
    // underneath; pay play cost 7 − 3 = 4.
    #[test]
    fn assembly_places_four_scatter_modes_and_discounts() {
        let reg = Registry::new(vec![&CARD, &SCATTER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4; // pay 4 → 0
        g.next_iid = 40;
        g.players[0].hand = vec!["EX9-047".into()];
        g.players[0].trash = vec![
            "EX9-048".into(),
            "EX9-048".into(),
            "EX9-048".into(),
            "EX9-048".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Assembly {
            player: 0,
            hand_idx: 0,
            trash_indices: vec![0, 1, 2, 3],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints.complete_order(&selected, &[]).unwrap(),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let inst0 = c.players[0].battle.first().expect("EX9-047 landed");
        assert_eq!(inst0.stack_top().map(String::as_str), Some("EX9-047"));
        assert_eq!(
            inst0.stack().iter().filter(|s| *s == "EX9-048").count(),
            4,
            "four Scatter Mode materials placed underneath"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "all four materials left the trash"
        );
        assert_eq!(c.memory, 0, "play cost 7 − 3 = 4 paid (4 − 4 = 0)");
    }

    // [On Deletion]: when EX9-047 is deleted, it may return a [Negamon]-text Digimon from the trash;
    // a non-[Negamon] Digimon is NOT a candidate. Revert-proof: only the [Negamon]-text card returns.
    #[test]
    fn on_deletion_returns_negamon_text_digimon() {
        let reg = Registry::new(vec![&CARD, &NEGA_TEXT, &PLAIN, &DEL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-047"]));
        g.players[0].trash = vec!["T-PLAIN".into(), "EX9-054".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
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
            "EX9-047 was deleted"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX9-054"),
            "the [Negamon]-text Digimon was returned to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLAIN"),
            "the non-[Negamon] Digimon stayed in the trash"
        );
    }

    // [On Deletion]: with NO [Negamon]-text Digimon in the trash, the clause is skipped (no return).
    #[test]
    fn on_deletion_skips_without_candidate() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &DEL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-047"]));
        g.players[0].trash = vec!["T-PLAIN".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "EX9-047 was deleted"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLAIN"),
            "no candidate → the non-[Negamon] card stays in the trash"
        );
    }

    // Inherited [All Turns] +1000 DP on the carrier (both turns).
    #[test]
    fn inherited_all_turns_dp_1000() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-047", "T-HOST"]));
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000 + 1000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000 + 1000);
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000 + 1000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000 + 1000);
    }
}
