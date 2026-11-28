//! BT17-058 GroundLocomon（グランドロコモン） — Digimon / Black / Lv.6 / DP 12000 / play 12 / Mega / Data / [Machine].
//! Digivolve: Black Lv.5: Cost 4.
//! [Effect] ＜Piercing＞
//!   [On Play] [When Digivolving] Reveal the top 3 cards of your deck. Place 1 level 5 or lower black
//!     Digimon card among them as this Digimon's bottom digivolution card. Trash the rest.
//!   [End of Attack] [Once Per Turn] You may play 1 level 5 or lower Digimon card with the [Machine]
//!     trait from this Digimon's digivolution cards without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (same body): reveal the top 3, MANDATORILY place 1
//!   Lv≤5 BLACK Digimon directly from the owned public batch as the BOTTOM digivolution card,
//!   then trash the rest. No candidate → trash all revealed cards.
//!
//! References: §16-7.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt17_058::GROUP_BLACK_LE5;

use crate::decision::prompt::catalog::bt17_058::PLACE_PICK;
use crate::decision::prompt::catalog::bt17_058::PLAY_GATE;
use crate::decision::prompt::catalog::bt17_058::PLAY_PICK;

/// A Lv≤5 black Digimon card (the reveal-place predicate).
fn black_le5_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.printed_colors().contains(&Color::Black) && d.is_level_at_most(5)
}
/// A Lv≤5 [Machine]-trait Digimon card (the EoA free-play predicate).
fn machine_le5_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && d.is_level_at_most(5)
        && crate::card_query::catalog::bt17_058::TRAIT_EXACT_1.matches(&d)
}

fn reveal_place_bottom(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible = revealed_offsets_where(&reveal, black_le5_digimon);
            let chosen = if eligible.is_empty() {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_BLACK_LE5.clone()),
                        eligible,
                        min: 1,
                        max: 1,
                    }],
                    &PLACE_PICK,
                )?
            };
            let mut ops = Vec::new();
            if !chosen.is_empty() {
                ops.push(Op::PlaceRevealedUnder {
                    batch: batch.clone(),
                    offsets: chosen,
                    host: me,
                    below_top: false,
                });
            }
            ops.push(Op::TrashRevealed { batch });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

fn end_of_attack_play(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // Lv≤5 [Machine] Digimon among THIS Digimon's OWN digivolution cards (below the top).
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| machine_le5_digimon(d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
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
    number: "BT17-058",
    name: "グランドロコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    properties: &[Property::Piercing],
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
                "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. Place 1 level 5 or lower black Digimon card among them as this Digimon's bottom digivolution card. Trash the rest.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の黒のLv.5以下のデジモンカード1枚をこのデジモンの進化元の下に置く。残りは破棄する。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中1張黑色Lv.5以下的數碼寶貝卡放置在此數碼寶貝的進化元下面。廢除其餘卡片。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张等级不高于Lv.5的黑色数码宝贝卡牌置于此数码宝贝进化源最下方。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] You may play 1 level 5 or lower Digimon card with the [Machine] trait from this Digimon's digivolution cards without paying the cost.",
                "【アタック終了時】[ターンに1回]このデジモンの進化元から、特徴に「マシーン型」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊結束時】［每回合1次］從此數碼寶貝的進化元中，1張擁有「機械型」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击结束时】[每回合1次]可以从此数码宝贝的进化源中，不支付费用登场1张拥有“机械型”特征且等级不高于Lv.5的数码宝贝卡牌。",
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
                run: |ctx| reveal_place_bottom(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_place_bottom(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_attack_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK5: CardDef = CardDef {
        number: "T-B5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: reveal 3 → place the black Lv5 under (bottom), trash the rest.
    #[test]
    fn when_digivolving_places_black_le5() {
        let reg = Registry::new(vec![&CARD, &BLACK5, &SRC5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"])); // Lv5 source
        g.players[1].deck = vec!["T-FILL".into(); 3];
        g.players[0].hand = vec!["BT17-058".into()];
        // §8-1-3 digivolve draw takes the top first; lay a FILL on top, then B5 within the next 3.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-B5".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::ChooseGrouped { groups, .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "the public cards are held before choosing"
                    );
                    assert!(e.game().players[0].trash.is_empty());
                    let off = groups
                        .first()
                        .and_then(|gr| gr.eligible.first().copied())
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![off]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseMode { .. } => {
                    assert_eq!(e.decision().unwrap().prompt.intent, PickIntent::Breeding);
                    e.answer_choice(Answer::Number(0))
                }
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.events().iter().any(|event| matches!(event,
                ClientEvent::Moved { to: Zone::Trash | Zone::Hand, cards, .. }
                    if cards.iter().flatten().any(|card| card == "T-B5")
            )),
            "the selected revealed card moves directly under the host"
        );
        let c = e.committed();
        assert_eq!(c.players[0].trash, vec!["T-FILL", "T-FILL"]);
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-B5"),
            "the black Lv5 Digimon was placed at the bottom"
        );
    }

    // box0 [On Play] (same body as box1 [When Digivolving], but via a normal hand play): reveal 3 →
    // place the black Lv5 under (bottom), trash the rest.
    #[test]
    fn on_play_places_black_le5() {
        let reg = Registry::new(vec![&CARD, &BLACK5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[1].deck = vec!["T-FILL".into(); 3];
        g.players[0].hand = vec!["BT17-058".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-B5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::ChooseGrouped { groups, .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "the public cards are held before choosing"
                    );
                    assert!(e.game().players[0].trash.is_empty());
                    let off = groups
                        .first()
                        .and_then(|gr| gr.eligible.first().copied())
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![off]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseMode { .. } => {
                    assert_eq!(e.decision().unwrap().prompt.intent, PickIntent::Breeding);
                    e.answer_choice(Answer::Number(0))
                }
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.events().iter().any(|event| matches!(event,
                ClientEvent::Moved { to: Zone::Trash | Zone::Hand, cards, .. }
                    if cards.iter().flatten().any(|card| card == "T-B5")
            )),
            "the selected revealed card moves directly under the host"
        );
        let c = e.committed();
        assert_eq!(c.players[0].trash, vec!["T-FILL", "T-FILL"]);
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT17-058"))
            .expect("GroundLocomon on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-B5"),
            "the black Lv5 Digimon was placed at the bottom"
        );
    }

    // [End of Attack][OPT]: play a Lv≤5 [Machine] Digimon from this Digimon's digivolution cards free.
    #[test]
    fn end_of_attack_plays_machine_from_under() {
        let reg = Registry::new(vec![&CARD, &BLACK5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        // GroundLocomon with a [Machine] Lv5 as a digivolution card; an opponent to attack.
        g.players[0].battle.push(inst(1, &["T-B5", "BT17-058"]));
        let mut opp = inst(10, &["T-FILL"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B5")),
            "the [Machine] Lv5 was played from the digivolution cards as a new Digimon"
        );
    }
}
