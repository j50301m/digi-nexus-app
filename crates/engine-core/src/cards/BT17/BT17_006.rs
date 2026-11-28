//! BT17-006 Bowmon（バウモン） — Digimon (Digi-Egg) / Purple / Lv.2 / In-Training / [Lesser]/[X
//! Antibody]/[SoC].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When an effect places a Tamer card in this Digimon's
//!            digivolution cards, this Digimon may digivolve into a Digimon card with the [SoC] trait
//!            in your trash.
//! Security: (none)
//! Q&A:
//!   Q2704: counts even when the placing effect was activated ON a digivolution card of the Digimon
//!          that has Bowmon in its digivolution cards (self-stack case).
//!   Q2705: this digivolution does NOT ignore digivolution requirements — you may only digivolve
//!          into a trash [SoC] card whose printed line accepts the carrier, paying its line cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_006::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt17_006::DIGIVOLVE_PICK;

/// The trash slots `host` may digivolve into — the engine's own enumeration, restricted to what
/// this card prints: "a Digimon card with the [SoC] trait" (Q2705: requirements are not ignored).
fn soc_trash_candidates(ctx: &Ctx, host: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &host,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt17_006::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card() && crate::card_query::catalog::bt17_006::TRAIT_EXACT_1.matches(&d),
    )
}

fn inherited_tamer_under_placed(ctx: &ActivationCtx) -> RunResult {
    let Event::UnderPlaced { host, tamer, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller || ctx.self_iid.clone() != Some(host.clone()) || !tamer {
        return Ok(Outcome::Nothing);
    }
    let cands = soc_trash_candidates(ctx, host.clone());
    // "may digivolve" — nothing to digivolve into means nothing to ask about.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|i| ctx.game.trash(ctx.controller).get(*i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&trash_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: host,
            trash_index,
            payment: Payment::FULL,
            requirements: crate::effect_evolution::catalog::bt17_006::RESPECT.mode(), // Q2705
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-006",
    name: "バウモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When an effect places a Tamer card in this Digimon's digivolution cards, this Digimon may digivolve into a Digimon card with the [SoC] trait in your trash.",
            "【自分のターン】[ターンに1回]効果でこのデジモンの進化元にテイマーカードが置かれたとき、このデジモンを自分のトラッシュの特徴に「SoC」を持つデジモンカードに進化できる。",
            "【我方回合】［每回合1次］馴獸師卡因效果放置在此數碼寶貝的進化元時，此數碼寶貝可以進化成我方廢卡區中擁有「SoC」特徵的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当此数码宝贝的进化源中因效果被放置驯兽师卡牌时，可以将此数码宝贝进化成我方废弃区中拥有“SoC”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1, // [Once Per Turn]
            condition: None,
            run: |ctx| inherited_tamer_under_placed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier top (a Lv.3) Bowmon sits under — the digivolve SOURCE.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A trash [SoC] Lv.4 whose printed Purple Lv.3 line (cost 2) accepts the carrier → eligible.
    static SOC4: CardDef = CardDef {
        number: "T-SOC4",
        name: "Socmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::SOC],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A trash [SoC] Lv.4 whose printed line requires a GREEN Lv.3 (does NOT accept a purple source)
    // → Q2705 excludes it (reqs not ignored).
    static SOC_GREEN: CardDef = CardDef {
        number: "T-SOCG",
        name: "Socgreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::SOC],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The Mind-Link driver (Tamer iid 2 → carrier iid 1).
    static TAMER_DRIVER: CardDef = CardDef {
        number: "T-TDRV",
        name: "Tamerdrivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MindLink {
                            tamer: ctx.game.test_reference(2),
                            host: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // Tamer placed under the Bowmon carrier → the carrier may digivolve into the trash [SoC] (whose
    // line accepts it), paying its printed line cost (2).
    #[test]
    fn tamer_placed_lets_carrier_digivolve_into_soc_trash() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER, &SOC4, &SOC_GREEN, &TAMER_DRIVER]);
        let mut g = base();
        g.players[0]
            .battle
            .push(on_field(1, &["BT17-006", "T-HOST"])); // carrier (source = Hostmon Lv.3)
        g.players[0].battle.push(on_field(2, &["T-TMR"])); // the Tamer to place under
        g.players[0].battle.push(on_field(3, &["T-TDRV"])); // the driver
        g.players[0].trash = vec!["T-SOCG".into(), "T-SOC4".into()]; // only SOC4's line accepts purple
        g.players[0].deck = vec!["T-HOST".into(); 3]; // §8-1-3 draw
        let before_mem = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    // Only SOC4 (purple-line) is offered, NOT SOC_GREEN (Q2705 reqs not ignored).
                    assert_eq!(
                        options.len(),
                        1,
                        "only the line-accepting [SoC] card is a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier on field");
        assert_eq!(
            carrier.stack_top().map(String::as_str),
            Some("T-SOC4"),
            "digivolved into the [SoC] trash card"
        );
        assert_eq!(c.memory, before_mem - 2, "paid the printed line cost (2)");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SOCG"),
            "the non-accepting [SoC] card stays in trash"
        );
    }

    // No line-accepting [SoC] in the trash → the digivolve gate is never offered.
    #[test]
    fn no_accepting_soc_no_gate() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER, &SOC_GREEN, &TAMER_DRIVER]);
        let mut g = base();
        g.players[0]
            .battle
            .push(on_field(1, &["BT17-006", "T-HOST"]));
        g.players[0].battle.push(on_field(2, &["T-TMR"]));
        g.players[0].battle.push(on_field(3, &["T-TDRV"]));
        g.players[0].trash = vec!["T-SOCG".into()]; // only the green-line [SoC] (doesn't accept purple)
        let g_probe = g.clone();
        let mut e = Engine::new(g, &reg);
        // The handler itself: with nothing to digivolve into it finishes without pausing, so the
        // gate is never reached. An engine-level "count the YesNo windows" check cannot see this —
        // the §15-4-3 pending-effect picker pre-answers an activation gate, so the window a player
        // would face never becomes a `Decision`.
        {
            let answers: [Answer; 0] = [];
            let ctx = (Ctx::test_new(
                &g_probe,
                &reg,
                Some(1),
                Some("BT17-006".into()),
                0,
                crate::LiveEvent::UnderPlaced {
                    origin: crate::UnderPlacementOriginData::default(),
                    host: 1,
                    by: 0,
                    tamer: true,
                    placed: Vec::new(),
                    face_down: 0,
                    self_cycle: false,
                },
                When::WhenUnderPlaced,
                None,
                None,
                None,
                &answers,
                0,
            ))
            .test_activation();
            assert!(
                matches!(
                    inherited_tamer_under_placed(&ctx),
                    Ok(crate::OutcomeData::Nothing)
                ),
                "no line-accepting [SoC] → the effect asks nothing"
            );
        }
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert_eq!(
            carrier.stack_top().map(String::as_str),
            Some("T-HOST"),
            "carrier unchanged"
        );
    }

    // Q2705 on a board that HAS a usable target: the green-line [SoC] is refused a slot in the pick
    // list, so the carrier can only reach the purple-line one, and the rejected card stays in trash.
    #[test]
    fn a_source_the_printed_line_rejects_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER, &SOC4, &SOC_GREEN, &TAMER_DRIVER]);
        let mut g = base();
        g.players[0]
            .battle
            .push(on_field(1, &["BT17-006", "T-HOST"]));
        g.players[0].battle.push(on_field(2, &["T-TMR"]));
        g.players[0].battle.push(on_field(3, &["T-TDRV"]));
        g.players[0].trash = vec!["T-SOCG".into(), "T-SOC4".into()];
        g.players[0].deck = vec!["T-HOST".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options.iter().map(String::as_str).collect::<Vec<_>>(),
                        ["T-SOC4"],
                        "the green-line [SoC] is not a candidate for a purple source"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].trash, ["T-SOCG"], "the rejected card stays");
    }
}
