//! BT21-001 Gigimon（ギギモン） — Digi-Egg / Red / Lv.2 / In-Training / [Lesser]/[LIBERATOR].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When your opponent's security stack is removed from, 1 of
//!            your Digimon may digivolve into a Digimon card with the [Reptile] or [Dragonkin] trait
//!            in the hand with the digivolution cost reduced by 1.
//! Security: (none)
//! Q&A: Q4517/Q4518 — using this inherited effect to digivolve a Digimon that just performed a
//!      security check digivolves it; the new Digimon's own check/[When Digivolving] then resolves.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_001::JUMP_GATE;
use crate::decision::prompt::catalog::bt21_001::JUMP_SOURCE_PICK;
use crate::decision::prompt::catalog::bt21_001::JUMP_TARGET_PICK;

/// "a Digimon card with the [Reptile] or [Dragonkin] trait".
fn reptile_or_dragonkin(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_001::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_001::TRAIT_EXACT_2.matches(&d))
}

/// The hand slots `source` may digivolve into — the engine's own enumeration, restricted to what
/// this card prints ("a Digimon card with the [Reptile] or [Dragonkin] trait").
fn eligible_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt21_001::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &reptile_or_dragonkin,
    )
}

fn on_opp_security_removed(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|src| !eligible_slots(ctx, src.clone()).is_empty())
        .collect();
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&JUMP_GATE, |ctx| {
        let pairs: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                eligible_slots(ctx, source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((hand_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &JUMP_TARGET_PICK,
            &JUMP_SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: source,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::bt21_001::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-001",
    name: "ギギモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIBERATOR],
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
            "[Your Turn] [Once Per Turn] When your opponent's security stack is removed from, 1 of your Digimon may digivolve into a Digimon card with the [Reptile] or [Dragonkin] trait in the hand with the digivolution cost reduced by 1.",
            "【自分のターン】[ターンに1回]相手のセキュリティが減ったとき、自分のデジモン1体を手札の特徴に「爬虫類型」/「竜人型」を持つデジモンカードに支払う進化コスト-1で進化できる。",
            "【我方回合】［每回合1次］對方安全區卡片減少時，我方1隻數碼寶貝可以耗費進化消耗值-1進化成手牌中擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当对方的安防卡牌减少时，可以将我方1只数码宝贝以需支付的进化费用-1进化成手牌中拥有“爬虫类型”/“龙人型”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSecurityRemoved,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_opp_security_removed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 red Reptile source on the field (carries Gigimon as a digivolution card → inherited live).
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    // A Lv.4 [Dragonkin] hand target, digivolves from a Lv.3 red for cost 3 (→ −1 = 2).
    static DRAGON4: CardDef = CardDef {
        number: "T-DR4",
        name: "Dragon4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DRAGONKIN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The same shape in BLUE — [T-DR4]'s only printed line wants a RED Lv.3.
    static SRC_BLUE3: CardDef = CardDef {
        number: "T-SRCB3",
        name: "SrcBlue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    // A helper Digimon whose [Main] trashes the opponent's top security card (drives the trigger).
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashermon",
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
                run: |c| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: 1 - c.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The opponent's security is removed on your turn → 1 of your Digimon (the Reptile source carrying
    // Gigimon) digivolves into a [Dragonkin] hand card for cost 3 − 1 = 2.
    #[test]
    fn jump_digivolve_on_opponent_security_removed() {
        let reg = Registry::new(vec![&CARD, &SRC3, &DRAGON4, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-001", "T-SRC3"])); // source carrying Gigimon
        g.players[0].battle.push(inst(2, &["T-TRSH"])); // the security-trashing helper
        g.players[0].hand = vec!["T-DR4".into()];
        g.players[0].deck = vec!["T-SRC3".into(); 3]; // §8-1-3 draw
        g.players[1].security = vec!["T-SRC3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-DR4"),
            "the source digivolved into the [Dragonkin] hand card"
        );
        // memory: 8 − 2 (the discounted digivolve cost) + 1 (§8-1-3 bonus draw does not move memory)
        assert_eq!(c.memory, 6, "cost 3 − 1 = 2 paid");
    }

    // Q1740: the −1 is a price, not a waiver. A BLUE Lv.3 source meets no printed line of the
    // [Dragonkin] hand card, so nothing digivolves and nothing is paid.
    #[test]
    fn a_source_the_printed_line_rejects_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &SRC_BLUE3, &DRAGON4, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-001", "T-SRCB3"]));
        g.players[0].battle.push(inst(2, &["T-TRSH"]));
        g.players[0].hand = vec!["T-DR4".into()];
        g.players[0].deck = vec!["T-SRCB3".into(); 3];
        g.players[1].security = vec!["T-SRCB3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let wanted: Vec<crate::Iid> = {
                        let options: Vec<crate::Iid> = locations
                            .iter()
                            .filter_map(|location| location.as_ref().map(|location| location.iid))
                            .collect();
                        {
                            assert!(
                                !options.contains(&1),
                                "the blue Lv.3 the printed line rejects is not offered as a source"
                            );
                            let first = options.first().copied().expect("a source");
                            vec![first]
                        }
                    };
                    let host = locations
                        .iter()
                        .position(|location| {
                            location
                                .as_ref()
                                .is_some_and(|location| Some(&location.iid) == wanted.first())
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&1),
                        "the blue Lv.3 the printed line rejects is not offered as a source"
                    );
                    let first = options.first().copied().expect("a source");
                    e.answer_choice(Answer::Iids(vec![first]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let refused = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source");
        assert_eq!(
            refused.stack(),
            ["BT21-001", "T-SRCB3"],
            "the rejected source never moved"
        );
        // The red Lv.3 helper IS accepted by [T-DR4]'s red Lv.3 line, so the effect had somewhere
        // to go and the gate was really asked.
        let usable = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the red Lv.3");
        assert_eq!(usable.stack(), ["T-TRSH", "T-DR4"]);
    }
}
