//! EX6-014 Huankunmon（ファンクンモン） — Digimon / Blue / Lv.5 / DP 7000 / play cost 8 / Ultimate / Vaccine /
//!   [Aquatic].
//! Digivolve: Blue Lv.4: Cost 3.
//! [Effect] [On Play] [When Digivolving] You may play 1 level 3 blue Digimon card from one of your
//!   blue Digimon's digivolution cards without paying the cost.
//! [Inherited] [When Attacking] [Once Per Turn] By placing 1 of your other blue Digimon as this
//!   Digimon's bottom digivolution card, unsuspend this Digimon.
//! [Security] (none)
//!
//! References: §15-7, §15-7-2, §8-1-2-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_014::PLACE_GATE;
use crate::decision::prompt::catalog::ex6_014::PLACE_PICK;
use crate::decision::prompt::catalog::ex6_014::PLAY_GATE;
use crate::decision::prompt::catalog::ex6_014::UNDER_PICK;

fn play_lv3_blue_from_under(ctx: &ActivationCtx) -> RunResult {
    let cands: Vec<_> = digimon_instances(ctx, Filter::your_digimon().color(Color::Blue))
        .flat_map(|inst| {
            inst.under_cards_with_ids(ctx.registry)
                .filter(|(_, _source_id, d)| {
                    d.printed_card_type() == CardType::Digimon
                        && d.printed_level().equal_to(3)
                        && d.printed_colors().contains(&Color::Blue)
                })
                .map(move |(slot, source_id, _d)| (inst.iid(), slot, source_id.to_string()))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let picked = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_locations_prompt(
                &cands
                    .iter()
                    .map(|&(ref host, position, _)| (host.clone(), position))
                    .collect::<Vec<_>>(),
                (1, 1),
                &UNDER_PICK,
            ),
        )?;
        let Some(selected) = picked.first().cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[When Attacking][OPT]`: by placing 1 of your OTHER blue Digimon as this Digimon's
/// bottom digivolution card, unsuspend this Digimon.
static INHERITED_PLACE_THEN_UNSUSPEND_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceFieldUnderSelf {
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon().color(Color::Blue)),
        prompt: &PLACE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX6-014",
    name: "ファンクンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUATIC],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 level 3 blue Digimon card from one of your blue Digimon's digivolution cards without paying the cost.",
                "【登場時】【進化時】青の自分のデジモンの進化元から、青のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】從我方藍色數碼寶貝的進化元中，1張藍色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】可以从我方蓝色数码宝贝的进化源中，不支付费用登场1张Lv.3的蓝色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By placing 1 of your other blue Digimon as this Digimon's bottom digivolution card, unsuspend this Digimon.",
                "【アタック時】[ターンに1回]青の他の自分のデジモン1体をこのデジモンの進化元の下に置くことで、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］將我方1隻其他藍色的數碼寶貝放置在此數碼寶貝的進化元下面，並將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]可将我方的另1只蓝色数码宝贝置于此数码宝贝的进化源最下方，并将此数码宝贝转换为活跃状态。",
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
                run: |ctx| play_lv3_blue_from_under(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_lv3_blue_from_under(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_PLACE_THEN_UNSUSPEND_STAGES,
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

    // A blue Lv.3 Digimon (the eligible under-card).
    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A blue Lv.4 base under Huankunmon's own stack.
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    // [On Play]: hard play from hand. A separate blue Digimon holds a Lv.3-blue under-card → gate yes,
    // pick that host, pick the Lv.3-blue under-card, play it free as a new Digimon.
    #[test]
    fn on_play_plays_a_lv3_blue_under_card_for_free() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &BLUE4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX6-014".into()];
        // A host (iid 5) with a Lv.3-blue digivolution card under it.
        g.players[0].battle.push(inst(5, &["T-B3", "T-B4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-B4"],
            "the Lv.3-blue under-card left the host"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-B3".to_string()]),
            "the Lv.3-blue card was played as a new Digimon"
        );
    }

    // effect[1] `[When Digivolving]`: the same body off the DIGIVOLVE entry — Huankunmon digivolves
    // onto the blue Lv.4 that is already carrying a Lv.3-blue digivolution card, then plays that
    // under-card out for free. Only the `[On Play]` entry (effect[0]) is driven above.
    #[test]
    fn when_digivolving_plays_a_lv3_blue_under_card_for_free() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &BLUE4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX6-014".into()];
        // The digivolve target: a blue Lv.4 top over a Lv.3-blue digivolution card.
        g.players[0].battle.push(inst(5, &["T-B3", "T-B4"]));
        g.players[0].deck = vec!["T-FILL".into()]; // for the §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 5,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // that under-card
            ],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-B4".to_string(), "EX6-014".to_string()],
            "the Lv.3-blue digivolution card left the host, Huankunmon is its top"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-B3".to_string()]),
            "the Lv.3-blue card was played as a new Digimon"
        );
        assert_eq!(c.memory, 10 - 3, "only the printed digivolve cost was paid");
    }

    // No eligible Lv.3-blue under-card anywhere ⇒ no gate (whole effect skipped).
    #[test]
    fn no_eligible_under_card_skips_the_gate() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX6-014".into()];
        g.players[0].battle.push(inst(5, &["T-B4"])); // no under-cards
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no eligible Lv.3-blue under-card ⇒ no decision"
        );
    }

    // Inherited [When Attacking][OPT]: pay by placing another blue Digimon under → unsuspends.
    // EX6-014 must be BURIED (an under-card) for its inherited box to be live: stack it under a
    // blue top card that does the attacking (the whole stack is the blue field Digimon = "this
    // Digimon"). BT24-074 idiom.
    #[test]
    fn inherited_place_other_blue_under_and_unsuspend() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX6-014", "T-B4"])); // EX6-014 buried → inherited live
        g.players[0].battle.push(inst(2, &["T-B4"])); // another blue Digimon (the placed source)
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(!host.suspended, "unsuspended by the paid cost");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-B4"),
            "the other blue Digimon became the BOTTOM digivolution card"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the placed source left the field"
        );
    }

    // Inherited cost candidates are BLUE only: a non-blue other Digimon is not a legal source, so
    // with no OTHER blue Digimon the [When Attacking] box offers nothing.
    #[test]
    fn inherited_requires_another_blue_digimon() {
        static RED4: CardDef = CardDef {
            number: "T-R4",
            name: "Red4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        // EX6-014 buried so its inherited box is live; the top card is the attacker.
        g.players[0].battle.push(inst(1, &["EX6-014", "T-R4"]));
        g.players[0].battle.push(inst(2, &["T-R4"])); // a RED other Digimon — not a legal source
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // No blue source ⇒ the inherited box never asks; the attack resolves without a place-under.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 2),
            "the red other Digimon was never placed (blue-only cost)"
        );
    }
}
