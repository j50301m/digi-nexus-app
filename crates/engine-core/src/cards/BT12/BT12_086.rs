//! BT12-086 Clockmon（クロックモン） — Digimon / White / Lv.4 / DP 4000 / play 4
//! Form: Champion · Attribute: Data · Traits: [Machine]
//! [Effect] ＜Blocker＞
//!          [On Play] Reveal the top 3 cards of your deck. Add up to 2 Digimon cards with different
//!          colors and ＜Save＞ in their texts among them to your hand. Place the rest at the bottom of
//!          your deck in any order.
//!          [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! [Inherited] [Your Turn] While this Digimon has ＜Save＞ in its text, it gains ＜Jamming＞.
//! [Security] (none)
//!
//! Q&A references: Q6099.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt12_086::GROUP_SAVE_DIGIMON;

use crate::decision::prompt::catalog::bt12_086::PICK;

/// A revealed ＜Save＞-text Digimon card (the §4-23 reference + card-type gate).
fn save_text_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && crate::card_query::catalog::bt12_086::SAVE_TEXT.matches(&d)
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Display order: offset 0 = the very top (last Vec element).
            let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, save_text_digimon);
            let to_hand_offsets = if eligible.is_empty() {
                Vec::new()
            } else {
                // "up to 2 … with different colors" — one min-0/max-2 pick, colour-disjointness
                // engine-validated (a same-colour answer is dropped and the window re-asked).
                ctx.pick_grouped_from_revealed_distinct_colors_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_SAVE_DIGIMON.clone()),
                        eligible,
                        min: 0,
                        max: 2,
                    }],
                    &PICK,
                )?
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn inherited_jamming_while_save_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|card| crate::card_query::catalog::bt12_086::SAVE_TEXT.matches(&card))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-086",
    prints_save: true,
    name: "クロックモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::MACHINE],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add up to 2 Digimon cards with different colors and ＜Save＞ in their texts among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の≪セーブ≫の記述があり、色の異なるデジモンカード2枚までを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中至多2張有記載《儲存》且不同顏色的數碼寶貝加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中最多2张记述有《保存》且颜色不同的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_reveal(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_jamming_while_save_condition,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A top whose OWN 【消滅時】≪セーブ≫ is printed in its main box. §4-23-3: it has ＜Save＞ in
    /// its text even while nothing can make that box act.
    static SAVE_TOP: CardDef = CardDef {
        number: "T-SAVETOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top whose ＜Save＞ is printed only in its OWN inherited box — the case §4-23-3 names.
    /// The engine keeps ONE `prints_save` flag per card, so at this level it is the same fact as
    /// [`SAVE_TOP`]; both are here because the rule lists them separately.
    static SAVE_TOP_INHERITED: CardDef = CardDef {
        number: "T-SAVEINH",
        name: "Saveinhmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top that prints no ＜Save＞ anywhere.
    static NO_SAVE_TOP: CardDef = CardDef {
        number: "T-NOSAVE",
        name: "Nosavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    use super::*;

    static SAVE_RED: CardDef = CardDef {
        number: "T-SR",
        name: "SaveRedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static SAVE_BLUE: CardDef = CardDef {
        number: "T-SB",
        name: "SaveBluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static SAVE_RED2: CardDef = CardDef {
        number: "T-SR2",
        name: "SaveRed2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static SAVE_RED_BLUE: CardDef = CardDef {
        number: "T-SRB",
        name: "SaveRedBluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tammon",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_blocker_and_prints_save() {
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    // [On Play]: reveal a RED-Save and a BLUE-Save → add both (different colours).
    #[test]
    fn on_play_adds_two_different_color_save() {
        let reg = Registry::new(vec![&CARD, &SAVE_RED, &SAVE_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-086".into()];
        // Deck top→down: SAVE_RED, SAVE_BLUE, (filler). offset 0 = top = last element.
        g.players[0].deck = vec!["T-SR".into(), "T-SB".into(), "T-SR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // ONE "up to 2, different colors" window: take the red top (option 0)
                // and the blue second (option 1) — colour-disjoint, so the pair is legal.
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SB"),
            "added the blue ＜Save＞ Digimon"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SR"),
            "added a red ＜Save＞ Digimon (different colour)"
        );
    }

    // §4-25 / Q6099 (the AD1-020 ruling, same JA idiom): a mono-RED card and a RED/BLUE dual DO
    // have "different colors" — the dual's colours may be referenced as differing combinations.
    // Change the validator back to colour-set DISJOINTNESS (which rejects the shared red) and
    // this test goes red: the legal pair would be refused and the window re-asked forever.
    #[test]
    fn on_play_mono_plus_dual_sharing_a_color_are_different_colors() {
        let reg = Registry::new(vec![&CARD, &SAVE_RED, &SAVE_RED_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-086".into()];
        // Deck top→down: mono-red, red/blue dual, filler (offset 0 = top = last element).
        g.players[0].deck = vec!["T-SR".into(), "T-SRB".into(), "T-SR".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Options 0 (T-SR, red) + 1 (T-SRB, red/blue): legal — resolves in one answer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle,
            "mono red + red/blue dual is a LEGAL 'different colors' pair"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SR"),
            "the mono-red card was added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SRB"),
            "the red/blue dual was added"
        );
    }

    // Engine-side validation through the public resume path: a same-colour PAIR is an
    // invalid answer — dropped and the same window re-asked (never a panic, never a partial
    // application); a single card then resolves. Remove `valid_grouped`'s pairwise colour-disjoint
    // check and this test goes red (the same-colour pair resolves and adds BOTH cards).
    #[test]
    fn on_play_same_color_pair_rejected_and_window_reasked() {
        let reg = Registry::new(vec![&CARD, &SAVE_RED, &SAVE_RED2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-086".into()];
        g.players[0].deck = vec!["T-SR".into(), "T-SR2".into(), "T-SR".into()]; // all red
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // The single window ships the per-option printed colour sets, parallel to the options.
        match e.decision().map(|d| &d.kind) {
            Some(DecisionKind::ChooseGrouped {
                options,
                color_sets,
                ..
            }) => {
                assert_eq!(options.len(), 3);
                assert_eq!(color_sets.len(), options.len(), "parallel to options");
                assert!(
                    color_sets.iter().all(|s| s == &vec![Color::Red]),
                    "every revealed card is printed red"
                );
            }
            other => panic!("expected ChooseGrouped, got {other:?}"),
        }
        // Two red cards — "different colors" is violated, the answer must not resolve.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision,
            "a same-colour pair must be rejected"
        );
        assert!(
            matches!(
                e.decision().map(|d| &d.kind),
                Some(DecisionKind::ChooseGrouped { .. })
            ),
            "the same window is re-asked"
        );
        // One card is fine; the rejected answer left no trace.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        let added = c.players[0]
            .hand
            .iter()
            .filter(|x| *x == "T-SR" || *x == "T-SR2")
            .count();
        assert_eq!(added, 1, "only the single red card was added");
    }

    // [On Play]: two RED-Save cards → only ONE can be added (the second pick requires a DIFFERENT colour).
    #[test]
    fn on_play_same_color_adds_only_one() {
        let reg = Registry::new(vec![&CARD, &SAVE_RED, &SAVE_RED2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-086".into()];
        g.players[0].deck = vec!["T-SR".into(), "T-SR2".into(), "T-SR".into()]; // all red
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { options, .. } => {
                    let i = options
                        .iter()
                        .position(|c| c == "T-SR" || c == "T-SR2")
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let added = c.players[0]
            .hand
            .iter()
            .filter(|x| *x == "T-SR" || *x == "T-SR2")
            .count();
        assert_eq!(
            added, 1,
            "only 1 added — the second pick needs a DIFFERENT colour"
        );
    }

    // inherited [Your Turn]: a ＜Save＞-text carrier gains ＜Jamming＞ on your turn (off on opp turn).
    #[test]
    fn inherited_jamming_while_save() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-086", "BT12-086"])); // Save top over a buried Clockmon
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Jamming,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "＜Jamming＞ on your turn (Save carrier)"
        );
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "off on the opponent's turn"
        );
    }

    // [On Deletion]: ＜Save＞ Clockmon under a Tamer.
    #[test]
    fn on_deletion_saves_under_tamer() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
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
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-086"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            ));
        }
        let c = e.committed();
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert!(
            tamer.stack().iter().any(|x| x == "BT12-086"),
            "Clockmon Saved under the Tamer"
        );
    }
    /// §4-23-2: "this Digimon has ＜Save＞ in its text" is its TOP card's own print. The ＜Save＞
    /// on a buried digivolution card is that card's; the top's own — whether printed in its main
    /// box or in its own inherited box (§4-23-3) — is the Digimon's.
    #[test]
    fn the_carriers_top_decides_whether_it_has_save_in_its_text() {
        let granted = |top: &str| {
            let reg = Registry::new(vec![&CARD, &SAVE_TOP, &SAVE_TOP_INHERITED, &NO_SAVE_TOP]);
            let mut g = Game::new();
            g.turn = 0;
            g.next_iid = 30;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "T-SAVETOP".to_string(),
                    "BT12-086".to_string(),
                    top.to_string(),
                ],
            ));
            crate::has_keyword(&g, &reg, 1, Property::Jamming)
        };
        assert!(
            !granted("T-NOSAVE"),
            "a ＜Save＞ printer is buried under it, and that is the buried card's text"
        );
        assert!(
            granted("T-SAVETOP"),
            "the top prints ＜Save＞ in its own box"
        );
        assert!(
            granted("T-SAVEINH"),
            "and in its own inherited box (§4-23-3) counts too"
        );
    }
}
