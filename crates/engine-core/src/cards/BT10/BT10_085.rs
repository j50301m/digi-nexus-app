//! BT10-085 Sistermon Ciel（シスタモン シエル） — White Digimon, Lv.4, DP 5000, play cost 4, Champion, Data, [Puppet].
//! Digivolve: (none — white, no printed digivolve line).
//! Effect:
//!   [On Play] If it's your turn, 1 of your Digimon may digivolve into a Digimon card with [Royal
//!     Knight] in its traits in your hand for its digivolution cost.
//!   [Your Turn][Once Per Turn] When one of your Digimon digivolves into a Digimon with [Huckmon] in
//!     its name or [Royal Knight] in its traits, gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §8-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_085::DV_GATE;
use crate::decision::prompt::catalog::bt10_085::DV_SOURCE;
use crate::decision::prompt::catalog::bt10_085::DV_TARGET;

/// "[Royal Knight] in its traits" — the §A7 rule-trait view.
fn royal_knight(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt10_085::TRAIT_EXACT_1.matches(&d)
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "If it's your turn"
    }
    let p = ctx.controller;
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|source| {
            !normal_hand_digivolution_candidates(ctx, source.clone(), Payment::FULL, royal_knight)
                .is_empty()
        })
        .collect();
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DV_GATE, |ctx| {
        let compatible: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                normal_hand_digivolution_candidates(
                    ctx,
                    source.clone(),
                    Payment::FULL,
                    royal_knight,
                )
                .into_iter()
                .map(|(index, _)| index)
                .collect::<Vec<_>>()
                .into_iter()
                .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((hand_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &compatible,
            &DV_TARGET,
            &DV_SOURCE,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: source,
            hand_index,
            payment: Payment::FULL,
            requirements: crate::effect_evolution::catalog::bt10_085::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn digivolve_observer(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Digivolved { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // "one of YOUR Digimon": the digivolving instance is the controller's.
    if crate::find_instance(ctx.game, iid.clone()).is_none_or(|(owner, _)| owner != ctx.controller)
    {
        return Ok(Outcome::Nothing);
    }
    // "into a Digimon with [Huckmon] in its name or [Royal Knight] in its traits" — read the new top.
    if !top_card_def(ctx.game, ctx.registry, iid.clone()).is_some_and(|d| {
        huckmon_or_rk(
            &d,
            &crate::card_query::catalog::bt10_085::NAME_CONTAINS_1,
            &crate::card_query::catalog::bt10_085::TRAIT_EXACT_1,
        )
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-085",
    name: "シスタモン シエル",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[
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
                "[On Play] If it's your turn, 1 of your Digimon may digivolve into a Digimon card with [Royal Knight] in its traits in your hand for its digivolution cost.",
                "【登場時】自分のターンなら、自分のデジモン1体を手札の特徴に「ロイヤルナイツ」を持つデジモンカード1枚に進化コストを支払って進化できる。",
                "【登場時】若是我方回合，我方1隻數碼寶貝可以耗費進化消耗值進化成手牌中1張擁有「皇家騎士」特徵的數碼寶貝卡。",
                "【登场时】若是我方的回合，可以支付费用将我方1只数码宝贝进化成手牌中1张拥有“皇家骑士”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your Digimon digivolves into a Digimon with [Huckmon] in its name or [Royal Knight] in its traits, gain 1 memory.",
                "【自分のターン】[ターンに1回]自分のデジモンが名称に「ハックモン」を含むか特徴に「ロイヤルナイツ」を持つデジモンに進化したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方數碼寶貝進化成名稱包含「哈克獸」或擁有「皇家騎士」特徵的數碼寶貝時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方数码宝贝进化成名称中包含“哈克兽”或拥有“皇家骑士”特征的数码宝贝时，内存值+1。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| digivolve_observer(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RK4: CardDef = CardDef {
        number: "T-RK4",
        name: "ハックモン", // [Huckmon] name AND [Royal Knight] trait — exercises both observer arms
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    #[test]
    fn on_play_digivolves_field_into_hand_rk_and_observer_gains_memory() {
        let reg = Registry::new(vec![&CARD, &SRC3, &RK4]);
        let mut g = game();
        g.players[0].battle.push(on_field(2, "T-SRC3")); // the source to digivolve
        g.players[0].hand = vec!["BT10-085".into(), "T-RK4".into()];
        g.players[0].deck = vec!["T-SRC3".into(); 5]; // §8-1-3 bonus draw + observer
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        // play Sistermon Ciel (idx 0); its [On Play] digivolves the source into the RK card.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-RK4"),
            "source digivolved into the Royal Knight card"
        );
        // play cost of Ciel (4) is paid normally, then the digivolve line cost (2), then the
        // observer's [Your Turn] +1 memory fires. Net memory change is implementation-detailed; assert
        // the observer fired by checking the digivolve happened AND memory moved by the right total.
        // play 4 + digivolve 2 = -6, observer +1 → net -5 from before.
        assert_eq!(
            crate::memory_from(c, 0),
            before - 5,
            "play 4 + digivolve 2, observer gained 1 (net -5)"
        );
    }

    /// A [Royal Knight] whose printed line wants a BLUE Lv.5 — nothing on the boards below meets it.
    static RK_UNMET: CardDef = CardDef {
        number: "T-RKU",
        name: "T-RKU",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    /// The ST7-03 shape: a source whose own box grants a line into [T-RKU] for 2.
    static GRANTER: CardDef = CardDef {
        number: "T-GRANT",
        name: "T-GRANT",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        digivolve_grants: &[DigivolveGrant {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            into_name: "T-RKU",
            into_pred: None,
            cost: 2,
            condition: |_| true,
        }],
        ..CardDef::EMPTY
    };

    // This site queries and executes at `LineScope::StandardActionRoutes`, so a line another
    // card's effect grants is one it may use even though the destination's printed line is unmet.
    // The test records the scope this site was migrated with and endorses NEITHER reading of the
    // open question — whether an effect digivolution may borrow a granted line has no official
    // ruling yet (`docs/rules-questions.md`).
    #[test]
    fn the_standard_routes_reach_a_line_the_source_granted() {
        let reg = Registry::new(vec![&CARD, &GRANTER, &RK_UNMET, &SRC3]);
        let mut g = game();
        g.players[0].battle.push(on_field(2, "T-GRANT"));
        g.players[0].hand = vec!["BT10-085".into(), "T-RKU".into()];
        g.players[0].deck = vec!["T-SRC3".into(); 5];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the intended evolution source");
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-RKU"),
            "the granted line is one of the routes this site queries"
        );
        // play 4 + the granted line's 2, then the [Royal Knight] observer's +1.
        assert_eq!(crate::memory_from(c, 0), before - 5);
    }
}
