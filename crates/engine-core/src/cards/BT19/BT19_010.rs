//! BT19-010 Shoutmon X4（シャウトモンX4） — Red/Yellow Digimon / Lv.4 / DP 8000 / play 8 / Champion / Data /
//!   [Composite]/[Xros Heart].
//! Digivolve: (none — DigiXros only)
//! Effect: [All Turns] When this Digimon would leave the battle area, you may place up to 3 Digimon
//!           cards with the [Xros Heart] trait from this Digimon's digivolution cards under 1 of your
//!           Tamers.
//! [Special Play Condition] DigiXros -2: [Shoutmon]×[Ballistamon]×[Dorulumon]×[Starmons]
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q3067.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_010::SAVE_PICK;

/// "Digimon cards with the [Xros Heart] trait" (a digivolution-card printed def).
fn xros_heart_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt19_010::TRAIT_EXACT_1.matches(&d)
}

/// `[All Turns]` (`When::WouldLeaveSelf`): place up to 3 [Xros Heart] Digimon digivolution cards
/// under 1 of your Tamers.
fn would_leave_save(ctx: &Ctx) -> RunResult {
    let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // The [Xros Heart] Digimon digivolution cards (strictly below the active top), kept with stack index.
    let mut matching: Vec<(usize, CardId)> = Vec::new();
    for (i, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
        if xros_heart_digimon(d) {
            matching.push((i, source_id.to_string()));
        }
    }
    // The controller's battle-area Tamers (the destination).
    let tamers: Vec<Iid> = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if matching.is_empty() || tamers.is_empty() {
        return Ok(Outcome::Nothing); // nothing to save / nowhere to save
    }
    // "up to 3" — label-only mass pick (min 0; declining = 0 picked).
    let cap = 3usize.min(matching.len()) as u8;
    let locations = matching
        .iter()
        .map(|&(position, _)| (me.clone(), position))
        .collect::<Vec<_>>();
    let Some((selected, tamer)) = ctx.for_ordered_placement(
        ctx.choose_under_transfer_prompt(
            &locations,
            (1, cap),
            true,
            &tamers,
            &SAVE_PICK,
            &MATERIAL_SAVE_TAMER_PROMPT,
        ),
        &[CardZone::Battle],
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::SaveDigivolutionCardsUnderTamer {
            order: PlacementOrder::Selected,
            from: me,
            tamer,
            cards: UnderCardSet::Chosen(selected),
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-010",
    name: "シャウトモンX4",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    traits: &[crate::TypeTrait::COMPOSITE, crate::TypeTrait::XROS_HEART],
    // DigiXros -2: [Shoutmon] × [Ballistamon] × [Dorulumon] × [Starmons] — four named max-1 slots.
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
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[EffectText {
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
    }],
    effects: &[Effect::new(
        When::WouldLeaveSelf,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_leave_save(ctx),
        },
    )],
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
    static BALLISTA: CardDef = CardDef {
        number: "T-BA",
        name: "バリスタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [All Turns] WouldLeaveSelf: when Shoutmon X4 is deleted, save its [Xros Heart] under-cards under
    // a Tamer; the leave still happens (non-preventing).
    #[test]
    fn would_leave_saves_xros_heart_under_cards() {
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
                        let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                        Ok(match t {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SHOUT, &BALLISTA, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 acts
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        // Shoutmon X4 over [Shoutmon] + [Ballistamon] (both [Xros Heart]) + a Tamer in play.
        g.players[0]
            .battle
            .push(inst(1, &["T-SH", "T-BA", "BT19-010"], false));
        g.players[0].battle.push(inst(2, &["T-TM"], false));
        g.players[1].battle.push(inst(3, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 3 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap();
        assert!(matches!(
            decision.kind.selection_kind(),
            DecisionKind::ChooseMaterials { optional: true, .. }
        ));
        assert_eq!(decision.prompt.selection_order, vec![0, 1]);
        // A source without a destination cannot execute a partial transfer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.game().players[0].battle[0].stack(),
            &["T-SH", "T-BA", "BT19-010"]
        );
        let mut restored = Engine::restore(e.snapshot(), &reg);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 2, 0])),
            StepResult::Idle
        );
        assert_eq!(
            restored.answer_choice(Answer::Indices(vec![1, 2, 0])),
            StepResult::Idle
        );
        assert_eq!(
            serde_json::to_value(e.committed()).unwrap(),
            serde_json::to_value(restored.committed()).unwrap()
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "Shoutmon X4 left (deleted)"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert_eq!(tamer.stack(), &["T-SH", "T-BA", "T-TM"]);
        assert!(
            tamer.stack().iter().any(|x| x == "T-SH"),
            "[Shoutmon] saved under the Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "T-BA"),
            "[Ballistamon] saved under the Tamer"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|x| x == "T-SH" || x == "T-BA"),
            "saved cards not in trash"
        );
    }

    // DigiXros -2 with all four materials → play cost 8 − 4×2 = 0.
    #[test]
    fn digixros_full_reduces_cost_to_zero() {
        static DORULU: CardDef = CardDef {
            number: "T-DO",
            name: "ドルルモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        static STAR: CardDef = CardDef {
            number: "T-ST",
            name: "スターモンズ",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SHOUT, &BALLISTA, &DORULU, &STAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-010".into()];
        g.players[0].battle.push(inst(1, &["T-SH"], false));
        g.players[0].battle.push(inst(2, &["T-BA"], false));
        g.players[0].battle.push(inst(3, &["T-DO"], false));
        g.players[0].battle.push(inst(4, &["T-ST"], false));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
                crate::XrosMaterialData::Battle(3),
                crate::XrosMaterialData::Battle(4),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            before - e.committed().memory,
            0,
            "DigiXros -2 ×4: 8 − 8 = 0 paid"
        );
    }
}
