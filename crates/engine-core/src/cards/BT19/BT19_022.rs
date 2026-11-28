//! BT19-022 MailBirdramon（メイルバードラモン） — Digimon / Blue·Black / Lv.4 / DP 5000 / play cost 5 / Champion / Data /
//!   [Machine]/[Blue Flare].
//! Digivolve: Blue·Black Lv.3: Cost 3.
//! [Effect]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//!   [On Deletion] You may place 1 Digimon card with the [Blue Flare] trait from your trash under any
//!     of your Tamers. Then, ＜Save＞.
//! [Inherited]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_022::PLACE_CARD_PICK;
use crate::decision::prompt::catalog::bt19_022::PLACE_TAMER_PICK;

/// "Digimon card with the [Blue Flare] trait" (rule-trait aware).
fn is_blue_flare_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt19_022::TRAIT_EXACT_1.matches(&d)
}

/// effect[0]: optional place 1 [Blue Flare] Digimon from trash under any of your Tamers.
fn on_deletion_place_blue_flare(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // (trash_index, card) candidates.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_blue_flare_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // "under any of your Tamers" — battle-area Tamers.
    let tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if cands.is_empty() || tamers.is_empty() {
        return save_step(ctx);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((trash_index, _)) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &PLACE_CARD_PICK)?
        .first()
        .and_then(|&j| cands.get(j).cloned())
    else {
        return save_step(ctx);
    };
    let tamer = match tamers.as_slice() {
        [only] => only.clone(),
        _ => match ctx
            .pick_from_iids_prompt(tamers, 1, 1, &PLACE_TAMER_PICK)?
            .into_iter()
            .next()
        {
            Some(t) => t,
            None => return save_step(ctx),
        },
    };
    Ok(Outcome::then_sequence(
        vec![Op::PlaceTrashCardUnderTamer {
            player: p,
            trash_index,
            tamer,
        }],
        |ctx, _| save_step(ctx),
    ))
}
fn save_step(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        save_on_deletion_step(ctx)?.into_iter().collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-022",
    name: "メイルバードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::BLUE_FLARE],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] You may place 1 Digimon card with the [Blue Flare] trait from your trash under any of your Tamers. Then, ＜Save＞.",
            "【消滅時】自分のトラッシュから、特徴に「ブルーフレア」を持つデジモンカード1枚を自分のテイマーの下に置ける。その後、≪セーブ≫。",
            "【消滅時】從我方廢卡區中，可將1張擁有「Blue Flare」特徵的數碼寶貝卡放置在我方馴獸師下面。之後，《儲存》。",
            "【消灭时】可以从我方的废弃区中，将1张拥有“蓝色闪耀”特征的数码宝贝卡牌置于我方驯兽师的下方。此后，《保存》。",
        ),
    }],
    effects: &[
        // effect[0]: the optional place.
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_place_blue_flare(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Blue Flare] Digimon in the trash (the place candidate).
    static BLUE_FLARE: CardDef = CardDef {
        number: "T-BF",
        name: "Blueフレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A p0 [Main] effect that deletes iid 1 (drives the [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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
    fn dual_colour_or_lines_and_blocker() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    // [On Deletion]: place the [Blue Flare] under the Tamer, THEN ＜Save＞ MailBirdramon under it too.
    #[test]
    fn on_deletion_places_blue_flare_then_saves() {
        let reg = Registry::new(vec![&CARD, &BLUE_FLARE, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-022"])); // MailBirdramon
        g.players[0].battle.push(inst(2, &["T-TM"])); // a Tamer
        g.players[0].battle.push(inst(3, &["T-DEL"])); // the deleter
        g.players[0].trash = vec!["T-BF".into()]; // a [Blue Flare] Digimon in trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Preserve the default order of unrelated pending effects.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon {
                    options, min: 0, ..
                } => e.answer_choice(Answer::Iids(vec![options[0]])),
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "MailBirdramon left the field"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-BF"),
            "[Blue Flare] placed under the Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "BT19-022"),
            "MailBirdramon ＜Save＞d under the Tamer too"
        );
    }

    #[test]
    fn save_retains_the_original_copy_across_place_and_restore() {
        for selected in [Some(0), Some(1), None] {
            let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            g.next_iid = 50;
            g.players[0].battle = vec![
                inst(1, &[CARD.number]),
                inst(2, &[TAMER.number]),
                inst(3, &[DELETER.number]),
            ];
            g.players[0].trash = vec![CARD.number.into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 3 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(PLACE_CARD_PICK.text())
            );
            let result = match selected {
                Some(index) => {
                    assert_eq!(
                        e.decision().unwrap().prompt.label.as_ref(),
                        Some(PLACE_CARD_PICK.text())
                    );
                    e.answer_choice(Answer::Indices(vec![index]))
                }
                None => e.answer_choice(Answer::Indices(vec![])),
            };
            if selected == Some(1) {
                assert_eq!(
                    result,
                    StepResult::Idle,
                    "the source was already placed; do not Save the old copy"
                );
            } else {
                assert_eq!(result, StepResult::AwaitDecision);
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::ChooseDigimon { min: 0, .. }
                ));
                let before = serde_json::to_value(e.game()).unwrap();
                let question = e.decision().unwrap().clone();
                let encoded = serde_json::to_string(&e.snapshot()).unwrap();
                e = Engine::restore(serde_json::from_str(&encoded).unwrap(), &reg);
                assert_eq!(e.decision(), Some(&question));
                assert_eq!(serde_json::to_value(e.game()).unwrap(), before);
                assert_eq!(
                    e.answer_choice(Answer::Iids(vec![999])),
                    StepResult::AwaitDecision
                );
                assert_eq!(e.decision(), Some(&question));
                assert_eq!(serde_json::to_value(e.game()).unwrap(), before);
                assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
            }
            let tamer = e.game().players[0]
                .battle
                .iter()
                .find(|inst| inst.iid == 2)
                .unwrap();
            let expected = if selected == Some(0) { 2 } else { 1 };
            assert_eq!(
                tamer
                    .stack()
                    .iter()
                    .filter(|card| card.as_str() == CARD.number)
                    .count(),
                expected
            );
            assert_eq!(e.game().players[0].trash.len(), 2 - expected);
        }
    }

    #[test]
    fn printed_and_inherited_blocker() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT19-022"])); // top → printed ＜Blocker＞
        g.players[0].battle.push(inst(2, &["BT19-022", "T-TOP"])); // buried → inherited ＜Blocker＞
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "inherited ＜Blocker＞ on carrier"
        );
    }
}
