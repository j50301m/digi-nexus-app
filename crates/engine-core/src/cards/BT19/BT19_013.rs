//! BT19-013 Shoutmon X5（シャウトモンX5） — Digimon / Red,Black / Lv.5 / DP 10000 / play cost 10 / Ultimate / Data /
//!   [Composite] [Xros Heart].
//! Digivolve: (none — a DigiXros card; no printed digivolve lines).
//! Effect: [All Turns] When this Digimon would leave the battle area, you may place up to 3 Digimon
//!           cards with the [Xros Heart] trait from this Digimon's digivolution cards under 1 of your
//!           Tamers.
//!         [On Deletion] You may play 1 play cost 4 or lower Digimon card with the [Xros Heart] trait
//!           from under your Tamers without paying the cost.
//!         [Special Play Condition] DigiXros -2: [Shoutmon] × [Ballistamon] × [Dorulumon] ×
//!           [Starmons] × [Sparrowmon]
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q3069 — a [Xros Heart] card placed under a Tamer by the [All Turns] save during THIS deletion
//!        can then be played by the [On Deletion] effect (the save resolves before [On Deletion]).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_013::PLAY_GATE;
use crate::decision::prompt::catalog::bt19_013::PLAY_PICK;
use crate::decision::prompt::catalog::bt19_013::SAVE_PICK;
use crate::decision::prompt::catalog::bt19_013::SAVE_TAMER;

/// The controller's battle-area Tamers.
fn controller_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect()
}

/// [All Turns] WouldLeave: place up to 3 [Xros Heart] digivolution cards under 1 of your Tamers.
fn xros_heart_save(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&self_iid) else {
        return Ok(Outcome::Nothing);
    };
    // [Xros Heart] under-cards (strictly below the active top), each with its stack index.
    let mut matching: Vec<(usize, CardId)> = Vec::new();
    for (i, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
        if crate::card_query::catalog::bt19_013::TRAIT_EXACT_1.matches(&d) {
            matching.push((i, source_id.to_string()));
        }
    }
    let tamers = controller_tamers(ctx);
    if matching.is_empty() || tamers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "up to 3" mass pick — label only, no yes/no gate (0 = decline the optional save).
    let cap = 3usize.min(matching.len()) as u8;
    let locations = matching
        .iter()
        .map(|&(position, _)| (self_iid.clone(), position))
        .collect::<Vec<_>>();
    let Some((selected, tamer)) = ctx.for_ordered_placement(
        ctx.choose_under_transfer_prompt(
            &locations,
            (1, cap),
            true,
            &tamers,
            &SAVE_PICK,
            &SAVE_TAMER,
        ),
        &[CardZone::Battle],
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::SaveDigivolutionCardsUnderTamer {
            order: PlacementOrder::Selected,
            from: self_iid,
            tamer,
            cards: UnderCardSet::Chosen(selected),
        },
    ]))
}

/// [On Deletion]: you may play 1 ≤cost-4 [Xros Heart] Digimon from under your Tamers for free.
fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Candidates: ≤cost-4 [Xros Heart] Digimon stored under a battle-area Tamer (below its top).
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for inst in ctx.game.battle(p) {
        let is_tamer =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        if !is_tamer {
            continue;
        }
        for (stack_idx, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let card = &source_id.to_string();
            let ok = ctx.registry.get(card).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.is_play_cost_at_most(4)
                    && crate::card_query::catalog::bt19_013::TRAIT_EXACT_1.matches(&d)
            });
            if ok {
                cands.push((inst.iid(), stack_idx, card.clone()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::UnderTamer,
                ctx.choose_under_locations_prompt(
                    &cands
                        .iter()
                        .map(|&(ref host, position, _)| (host.clone(), position))
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &PLAY_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderTamerCardAsDigimon {
            card,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-013",
    name: "シャウトモンX5",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    traits: &[crate::TypeTrait::COMPOSITE, crate::TypeTrait::XROS_HEART],
    // DigiXros -2: [Shoutmon] × [Ballistamon] × [Dorulumon] × [Starmons] × [Sparrowmon].
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["シャウトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["バリスタモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ドルルモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スターモンズ"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スパロウモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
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
                "[On Deletion] You may play 1 play cost 4 or lower Digimon card with the [Xros Heart] trait from under your Tamers without paying the cost.",
                "【消滅時】自分のテイマーの下から、特徴に「クロスハート」を持つ登場コスト4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方馴獸師下面，1張擁有「Xros Heart」特徵登場消耗值4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方驯兽师的下方，不支付费用登场1张拥有“Xros Heart”特征且登场费用不高于4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, you may place up to 3 Digimon cards with the [Xros Heart] trait from this Digimon's digivolution cards under 1 of your Tamers.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、特徴に「クロスハート」を持つデジモンカード3枚までを自分のテイマー1体の下に置ける。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，可將至多3張擁有「Xros Heart」特徵的數碼寶貝卡放置在我方1隻馴獸師下面。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，将最多3张拥有“Xros Heart”特征的数码宝贝卡牌置于我方1张驯兽师的下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| xros_heart_save(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHOUT: CardDef = CardDef {
        number: "T-SH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "工藤タイキ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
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
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digixros_cost_reduction_and_slots() {
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
        assert_eq!(CARD.digixros[0].materials.len(), 5);
        assert!(matches!(
            CARD.digixros[0].materials[0].name,
            NameRequirement::Exact(["シャウトモン"])
        ));
    }

    // [All Turns] WouldLeave (via deletion): save a [Xros Heart] under-card under a Tamer; X5 still
    // leaves. The [On Deletion] then offers to play the just-saved cost-4 [Xros Heart] (Q3069) —
    // declined here to isolate the save.
    #[test]
    fn would_leave_saves_xros_heart_under_tamer() {
        let reg = Registry::new(vec![&CARD, &SHOUT, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 deletes p0's X5
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SH", "BT19-013"])); // X5 over a [Xros Heart] under-card
        g.players[0].battle.push(inst(2, &["T-TM"])); // a Tamer
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // deleter targets X5
                }
                DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                } // save offset 0
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the [On Deletion] play
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "X5 left the field"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-SH"),
            "[Xros Heart] saved under the Tamer"
        );
    }

    // [On Deletion]: play a ≤cost-4 [Xros Heart] Digimon stored under a Tamer for free. X5 here has no
    // under-cards (the save is a no-op), so only the [On Deletion] play runs.
    #[test]
    fn on_deletion_plays_xros_heart_from_under_tamer() {
        let reg = Registry::new(vec![&CARD, &SHOUT, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-013"])); // X5 with no under-cards
        g.players[0].battle.push(inst(2, &["T-SH", "T-TM"])); // a Shoutmon stored under a Tamer
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt in to the [On Deletion] play
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].battle.iter().all(|i| i.iid != 1), "X5 deleted");
        // the stored Shoutmon left the Tamer and entered the battle area on its own.
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-TM".to_string()],
            "Shoutmon removed from under the Tamer"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-SH".to_string()]),
            "Shoutmon played to the field for free"
        );
    }
}
