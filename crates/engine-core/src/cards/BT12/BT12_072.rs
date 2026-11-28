//! BT12-072 Chaosdramon (X Antibody)（カオスドラモンX抗体） — Digimon / Black,Red / Lv.6 / DP 13000 / play 13
//! digivolve: Black/Red Lv.5: cost 5; [Special Digivolution Condition] [Digivolve] 2 from
//!   [Machinedramon] or [Chaosdramon]
//! Form: Mega · Attribute: Virus · Traits: [Machine]/[X Antibody]
//! [Effect]
//!   [Start of Your Main Phase] Place 1 Digimon card with the [Cyborg] or [Machine] trait from your
//!     trash as the bottom digivolution card of this Digimon.
//!   [All Turns] This Digimon gains all the effects of [Machinedramon] and [Chaosdramon] in this
//!     Digimon's digivolution cards.
//!   [All Turns][Once Per Turn] When this Digimon would be deleted, trash the top card of your
//!     opponent's security stack.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q1942, Q2212, Q2213, Q2214, §2-3-1-2, §2-3-1-3, §2-3-1-4, §4-4-2, §8-1-2-1, §8-1-2-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_072::PLACE_TRASH_PICK;

/// A [Cyborg]- or [Machine]-trait Digimon card (the OR an AND-only `Filter` can't express).
fn cyborg_or_machine_digimon(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt12_072::TRAIT_EXACT_1.matches(&def)
            || crate::card_query::catalog::bt12_072::TRAIT_EXACT_2.matches(&def))
}

fn start_of_main_place(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // Qualifying trash cards (by index, kept parallel to the candidate-card list for the pick).
    let cand_idx: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(cyborg_or_machine_digimon))
        .map(|(i, _)| i)
        .collect();
    if cand_idx.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cand_idx
        .iter()
        .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
        .collect();
    let Some(&choice) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &PLACE_TRASH_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&trash_index) = cand_idx.get(choice) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Choose,
        player: p,
        host: me,
        indices: vec![trash_index],
        below_top: false, // §4-4-2: the BOTTOM digivolution card
    }]))
}

/// `[All Turns][OPT]` `When::WouldBeDeletedSelf`: trash the top card of the opponent's security
/// stack. Q2212: this does NOT prevent the deletion (the self-delete window never replaces).
fn when_would_be_deleted(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-072",
    name: "カオスドラモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::X_ANTIBODY],
    digivolve: &[
        // Black/Red Lv.5 cost 5 — §8-1-2-1 colour OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "[Digivolve] 2 from [Machinedramon] or [Chaosdramon]" —
        // two name-CONTAINS lines (no colour/level), cost 2 each.
        DigivolveReq {
            name_exact: Some("ムゲンドラモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("カオスドラモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    // G2: "[All Turns] gains all the effects of [Machinedramon] AND [Chaosdramon] in its
    // digivolution cards" — a multi-name absorption (the carrier gains both names' under-card top-boxes).
    effect_acquisitions: &[EffectAcquisition {
        turn: TurnScope::Always,
        subset: EffectSubset::Upper,
        active_at: ActiveAt::Top,
        donors: EffectDonors::Names(AbsorbedNames::Exact(&["ムゲンドラモン", "カオスドラモン"])),
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] Place 1 Digimon card with the [Cyborg] or [Machine] trait from your trash as the bottom digivolution card of this Digimon.",
                "【自分のメインフェイズ開始時】自分のトラッシュから、特徴に「サイボーグ型」か「マシーン型」を持つデジモンカード1枚をこのデジモンの進化元の下に置く。",
                "【我方主要階段開始時】從我方廢卡區中，將1張擁有「生化型」或「機械型」特徴的數碼寶貝卡放置到此數碼寶貝的進化元下面。",
                "【我方的主要阶段开始时】从我方的废弃区中，将1张拥有“改造型”或“机械型”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When this Digimon would be deleted, trash the top card of your opponent's security stack.",
                "【お互いのターン】[ターンに1回]このデジモンが消滅するとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝將消滅時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝将要被消灭时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Acquisition(0)],
            id: "upper-review",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon gains all the effects of [Machinedramon] and [Chaosdramon] in this Digimon's digivolution cards.",
                "【お互いのターン】このデジモンは、このデジモンの進化元にある「ムゲンドラモン」と「カオスドラモン」の効果すべてを得る。",
                "【雙方回合】此數碼寶貝獲得此數碼寶貝的進化元中的「機械邪龍獸」和「混沌龍獸」的全部效果。",
                "【双方的回合】此数码宝贝获得此数码宝贝进化源中的“无限龙兽”和“混沌龙兽”的所有效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main_place(ctx),
            },
        ),
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| when_would_be_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A [Machinedramon]-named under-card whose TOP box is an [On Deletion] that draws 1 (Q2214: the
    // absorbed top box fires for the carrier).
    static MACHINEDRAMON: CardDef = CardDef {
        number: "T-MACH",
        name: "ムゲンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::MACHINE],
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static CYBORG_TRASH: CardDef = CardDef {
        number: "T-CYB",
        name: "Cyborgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static NONMATCH: CardDef = CardDef {
        number: "T-NON",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A tiny activator that deletes iid 1 (stand-in for an opponent's deletion effect).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    #[test]
    fn buried_chaosdramon_stops_granting_triggered_and_persistent_effects() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt11_072::CARD,
            &crate::cards::card_ex1_073::CARD,
            &crate::cards::card_bt5_087::CARD,
            &crate::cards::card_st1_12::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["EX1-073", "BT11-072", "BT12-072"]));
        g.players[0].hand = vec!["BT5-087".into()];
        g.players[0].deck = vec!["ST1-12".into(); 12];
        let mut e = Engine::new(g, &reg);
        assert!(
            crate::state::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::DpReduction))
        );
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].deck.len(),
            8,
            "evolution draw one, Zwart mills three; no gained reveal five"
        );
        assert_eq!(e.committed().players[0].hand.len(), 1);
        assert_eq!(e.committed().players[0].trash.len(), 3);
        assert!(
            !crate::state::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::DpReduction))
        );
    }

    #[test]
    fn digivolve_lines_two_colors_plus_two_names() {
        assert_eq!(CARD.digivolve.len(), 4);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Black]);
        assert_eq!(CARD.digivolve[1].colors, &[Color::Red]);
        // BARE brackets (§2-3-1-2) → `name_exact`, never the §2-3-1-3 contains field.
        assert_eq!(CARD.digivolve[2].name_exact, Some("ムゲンドラモン"));
        assert_eq!(CARD.digivolve[2].name, None);
        assert_eq!(CARD.digivolve[2].cost, 2);
        assert_eq!(CARD.digivolve[3].name_exact, Some("カオスドラモン"));
        assert_eq!(CARD.digivolve[3].name, None);
        assert_eq!(
            CARD.effect_acquisitions[0].donors,
            EffectDonors::Names(AbsorbedNames::Exact(&["ムゲンドラモン", "カオスドラモン"]))
        );
    }

    // The two name reads stay SPLIT: "(X Antibody)" is part of this card's printed name (JA
    // 「カオスドラモンX抗体」 is one unbracketed name and §2-3-1-4 covers `ACE` only), so a bare
    // [Chaosdramon] bracket does NOT see this card while a "w/[Chaosdramon] in its name" read does.
    #[test]
    fn no_x_antibody_name_alias() {
        assert!(
            !crate::test_name_is(&CARD, "カオスドラモン"),
            "no §2-3-1-4 alias: the exact-name read must NOT match"
        );
        assert!(
            crate::test_name_contains(&CARD, "カオスドラモン"),
            "the §2-3-1-3 name-contains read still matches"
        );
        assert!(crate::test_name_is(&CARD, "カオスドラモンX抗体"));
    }

    // [Start of Your Main Phase]: place a [Cyborg]/[Machine] Digimon from trash as a bottom dv-card.
    #[test]
    fn start_of_main_places_cyborg_or_machine_from_trash() {
        let reg = Registry::new(vec![&CARD, &CYBORG_TRASH, &NONMATCH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // advance into p0's Main to fire [Start of Your Main Phase]
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-072"]));
        g.players[0].trash = vec!["T-NON".into(), "T-CYB".into()];
        g.players[0].deck = vec!["T-NON".into(); 3];
        let mut e = Engine::new(g, &reg);
        // Advance Unsuspend → Draw → Breeding → Main; the [Start of Your Main Phase] fires entering Main.
        let mut r = StepResult::Idle;
        let mut guard = 0;
        while e.committed().phase != Phase::Main && guard < 12 {
            guard += 1;
            r = e.act(Action::AdvancePhase);
            let mut g2 = 0;
            while r == StepResult::AwaitDecision && g2 < 20 {
                g2 += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    kind @ (DecisionKind::ChooseGrouped { .. }
                    | DecisionKind::ChooseMaterials { .. }) => {
                        let answer = crate::card_test_choices::first_complete_selection(&kind);
                        e.answer_choice(answer)
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
        }
        let _ = r;
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-CYB"),
            "the [Cyborg] card was placed as the bottom digivolution card"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-CYB".to_string()),
            "it left the trash"
        );
    }

    // G2 absorb: the carrier gains a [Machinedramon] under-card's [On Deletion] top box — when the
    // carrier is deleted, the absorbed [On Deletion] fires for it (draws 1). The [All Turns][OPT]
    // would-be-deleted box also trashes the opp security top. Revert the multi-name absorb migration
    // and the absorbed [On Deletion] is lost → this fails.
    #[test]
    fn absorbs_machinedramon_on_deletion() {
        let reg = Registry::new(vec![&CARD, &MACHINEDRAMON, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 50;
        // Chaosdramon (X) on top of a [Machinedramon] under-card.
        g.players[0].battle.push(inst(1, &["T-MACH", "BT12-072"]));
        g.players[0].battle.push(inst(2, &["T-DEL"])); // the activator that deletes iid 1
        g.players[0].deck = vec!["T-MACH".into(); 3];
        g.players[1].security = vec![SecCard {
            card: "T-MACH".into(),
            faceup: false,
        }];
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier was deleted"
        );
        assert!(
            c.players[0].hand.len() > before_hand,
            "the absorbed [Machinedramon] [On Deletion] fired for the carrier (drew 1)"
        );
        assert!(
            c.players[1].security.is_empty(),
            "Chaosdramon (X)'s would-be-deleted box trashed the opp security top"
        );
    }
    /// The `[Special Digivolution Condition]` bracket is BARE, so it is a §2-3-1-2 EXACT
    /// name (`name_exact`), never the §2-3-1-3 "in its name" contains field. The contains fixture is THIS CARD's own printed name: under the old contains read a second
    /// copy of Chaosdramon (X Antibody) satisfied its own `2 from [Chaosdramon]` line.
    ///
    /// Both fixtures are off-colour and off-level for the printed line, so the special line is the
    /// only one that can accept them — which is what makes the second assertion mean "the name
    /// criterion rejected it" and not "some other line happened not to match".
    #[test]
    fn special_line_reads_an_exact_name_not_a_contains() {
        static EXACT_SRC: CardDef = CardDef {
            number: "T-EX",
            name: "カオスドラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static CONTAINS_SRC: CardDef = CardDef {
            number: "T-CT",
            name: "カオスドラモンX抗体",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EXACT_SRC, &CONTAINS_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-EX"]));
        g.players[0].battle.push(inst(2, &["T-CT"]));
        g.players[0].hand = vec!["BT12-072".into()];
        g.players[0].deck = vec!["T-EX".into(), "T-EX".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "an exact [Chaosdramon] satisfies the bare bracket"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "[Chaosdramon (X Antibody)] only CONTAINS the bracketed name, so no line accepts it"
        );
    }
    #[test]
    fn own_would_effect_can_finish_before_the_acquired_prevention_cost() {
        static LEVEL5: CardDef = CardDef {
            number: "T-L5-67",
            name: "Cyborg",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::CYBORG],
            ..CardDef::EMPTY
        };
        let acquired = &crate::cards::card_ex3_013::CARD;
        let reg = Registry::new(vec![&CARD, acquired, &LEVEL5, &MACHINEDRAMON, &DELETER]);
        for (security, prevent, self_first) in [
            (1, true, true),
            (1, false, true),
            (0, true, true),
            (1, true, false),
        ] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.next_iid = 50;
            g.players[0].battle.push(inst(
                1,
                &[
                    LEVEL5.number,
                    LEVEL5.number,
                    MACHINEDRAMON.number,
                    acquired.number,
                    CARD.number,
                ],
            ));
            g.players[0].battle.push(inst(2, &[DELETER.number]));
            g.players[0].deck = vec![MACHINEDRAMON.number.into(); 3];
            g.players[1].security = vec![MACHINEDRAMON.number.into(); security];
            assert!(
                legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&Action::ActivateMain { iid: 2 })
            );
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::ActivateMain { iid: 2 });
            assert_eq!(result, StepResult::AwaitDecision);
            {
                let DecisionKind::ChooseReaction { options } = &e.decision().unwrap().kind else {
                    panic!(
                        "Q2212: choose the self effect before prevention, got {:?}",
                        e.decision()
                    );
                };
                assert!(
                    options
                        .iter()
                        .any(|o| o.granted && o.inherited_from.as_deref() == Some(acquired.number))
                );
                let choice = options
                    .iter()
                    .position(|option| {
                        option.inherited_from.is_none() == self_first && option.card == CARD.number
                    })
                    .expect("the selected self or acquired prevention effect");
                result = e.answer_choice(Answer::Number(choice as i32));
            }
            assert_eq!(result, StepResult::AwaitDecision);
            assert_eq!(
                e.game().players[1].security.len(),
                if self_first { 0 } else { security }
            );
            assert_eq!(e.game().players[0].battle[0].stack().len(), 5);
            e = Engine::restore(e.snapshot(), &reg);
            if self_first {
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::Optional { .. }
                ));
                if !prevent {
                    result = e.answer_choice(Answer::Bool(false));
                }
            }
            if prevent {
                assert_eq!(result, StepResult::AwaitDecision);
                assert!(matches!(
                    e.decision().unwrap().kind.selection_kind(),
                    DecisionKind::ChooseCards { min: 2, max: 2, .. }
                ));
                let prompt = e.decision().unwrap().clone();
                assert_eq!(
                    e.answer_choice(Answer::Indices(vec![999])),
                    StepResult::AwaitDecision
                );
                assert_eq!(e.decision().unwrap(), &prompt);
                result = e.answer_choice(Answer::Indices(vec![0, 1]));
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(e.committed().players[1].security.len(), 0);
            assert_eq!(e.committed().players[1].trash.len(), security);
            assert_eq!(
                e.committed().players[0].battle.iter().any(|i| i.iid == 1),
                prevent
            );
            assert_eq!(
                e.committed().players[0].hand.len(),
                usize::from(!prevent),
                "OnDeletion only runs after an actual deletion"
            );
            assert_eq!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .filter(|id| *id == LEVEL5.number)
                    .count(),
                2
            );
        }
    }
}
