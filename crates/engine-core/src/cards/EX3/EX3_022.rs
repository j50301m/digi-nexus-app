//! EX3-022 MegaSeadramon（メガシードラモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Aquatic], Data, rarity U.
//! Digivolve: Blue Lv.4, cost 3.
//! Effect: [When Attacking] You may play 1 blue level 3 Digimon card from 1 of your blue Digimon's
//!         digivolution cards without paying the cost.
//! Inherited: [When Attacking][Once Per Turn] You may play a blue level 3 Digimon card from 1 of your
//!            blue Digimon's digivolution cards without paying the cost.
//! Security: (none)
//!
//! References: §4-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_022::PLAY_GATE;
use crate::decision::prompt::catalog::ex3_022::PLAY_PICK;

/// `(host, stack_index, card)` for every blue-Lv.3 Digimon sitting UNDER the top of one of the
/// controller's BLUE battle-area Digimon (§4-3-2 digivolution card).
fn under_candidates(ctx: &Ctx) -> Vec<(Iid, usize, CardId)> {
    let mut out = Vec::new();
    for inst in digimon_instances(ctx, Filter::your_digimon()) {
        // Host must be a BLUE Digimon (effective colours).
        if !ctx
            .game
            .effective_colors(ctx.registry, &inst.iid())
            .contains(&Color::Blue)
        {
            continue;
        }
        for (i, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if d.printed_card_type() == CardType::Digimon
                && d.printed_level().equal_to(3)
                && d.printed_colors().contains(&Color::Blue)
            {
                out.push((inst.iid(), i, source_id.to_string()));
            }
        }
    }
    out
}

fn play_blue_l3_from_under(ctx: &ActivationCtx) -> RunResult {
    let cands = under_candidates(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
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
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-022",
    name: "メガシードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may play 1 blue level 3 Digimon card from 1 of your blue Digimon's digivolution cards without paying the cost.",
                "【アタック時】青の自分のデジモン1体の進化元から、青のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】從我方1隻藍色數碼寶貝的進化元中，1張藍色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】可以从我方1只蓝色数码宝贝的进化源中，不支付费用登场1张Lv.3的蓝色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] You may play a blue level 3 Digimon card from 1 of your blue Digimon's digivolution cards without paying the cost.",
                "【アタック時】［ターンに1回］青の自分のデジモン1体の進化元から、青のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】［每回合1次］從我方1隻藍色數碼寶貝的進化元中，1張藍色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】[每回合1次]可以从我方1只蓝色数码宝贝的进化源中，不支付费用登场1张Lv.3的蓝色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_blue_l3_from_under(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| play_blue_l3_from_under(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A blue Lv.3 sitting as an under-card (the playable target).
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
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Box coverage: the INHERITED [When Attacking][Once Per Turn] (effect[1]) — the same
    // body, live when MegaSeadramon is BURIED under another blue Digimon (the sibling test above
    // only ever exercises the printed box at effect[0], MegaSeadramon as the active top).
    #[test]
    fn inherited_when_attacking_plays_blue_l3_from_under() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &BLUE4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        // iid 1: a blue Lv.4 top, over buried EX3-022, over a blue Lv.3 (T-B3) under-card.
        g.players[0].battle = vec![inst(1, &["T-B3", "EX3-022", "T-B4"])];
        g.players[0].deck = vec!["T-B4".into()];
        let mut foe = inst(9, &["T-FOE"]);
        foe.suspended = true;
        g.players[1].battle = vec![foe];
        let before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
            c.players[0].battle.len() > before,
            "the blue Lv.3 was played out of the digivolution cards"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B3")),
            "the played Lv.3 is now its own battle instance"
        );
    }

    // [When Attacking]: MegaSeadramon (on a blue host with a blue Lv.3 under-card) plays that Lv.3
    // out of the digivolution cards for free when it attacks.
    #[test]
    fn when_attacking_plays_blue_l3_from_under() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &BLUE4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        // iid 1: MegaSeadramon over a blue Lv.3 (T-B3) → the under-card play candidate.
        g.players[0].battle = vec![inst(1, &["T-B3", "EX3-022"])];
        g.players[0].deck = vec!["T-B4".into()];
        // §11-2-7-1: a Digimon attack target must be a SUSPENDED opponent Digimon.
        let mut foe = inst(9, &["T-FOE"]);
        foe.suspended = true;
        g.players[1].battle = vec![foe];
        let before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
            c.players[0].battle.len() > before,
            "the blue Lv.3 was played out of the digivolution cards"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B3")),
            "the played Lv.3 is now its own battle instance"
        );
    }
}
