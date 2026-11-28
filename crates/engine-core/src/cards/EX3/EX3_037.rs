//! EX3-037 Dracomon（ドラコモン） — Digimon / Green·Blue / Lv.3 / DP 2000 / play cost 3 / Rookie / Data / [Dragon].
//! Digivolve: Green·Blue Lv.2: Cost 1.
//! Effect:
//!   [Special Digivolution Condition] [Digivolve] 0 from [Bebydomon]
//!   [On Play] Reveal the top 4 cards of your deck. Add 1 green or blue card with [Dramon] in its name
//!     and 1 card with [Examon] in its name among them to your hand. Place the rest at the bottom of
//!     your deck in any order.
//! Inherited: [All Turns][Once Per Turn] When one of your Digimon with [Dramon] or [Examon] in its
//!     name becomes suspended, this Digimon gets +1000 DP for the turn.
//! Security: (none)
//! Q&A:
//!   Q3413/Q3414 — the reveal-add adds as many as possible (both groups if present, either alone
//!     otherwise): group A = green/blue card with [Dramon] in its NAME, group B = card with [Examon]
//!     in its NAME.
//!
//! References: §4-24.

use crate::card_query::catalog::ex3_037 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_037::GROUP_GREEN_BLUE_DRAMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_037::GROUP_EXAMON;

use crate::decision::prompt::catalog::ex3_037::REVEAL_PROMPT;

/// Group A: "1 green or blue card with [Dramon] in its name".
fn green_or_blue_dramon(d: &impl CardFacts) -> bool {
    (d.printed_colors().contains(&Color::Green) || d.printed_colors().contains(&Color::Blue))
        && d.matches_name(&query::PRINTED_1)
}

/// Group B: "1 card with [Examon] in its name".
fn examon_name(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_2)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let group_a: Vec<DeckOffset> = revealed_offsets_where(&reveal, green_or_blue_dramon);
            let group_b: Vec<DeckOffset> = revealed_offsets_where(&reveal, examon_name);
            let mut groups: Vec<RevealGroup> = Vec::new();
            if !group_a.is_empty() {
                groups.push(RevealGroup {
                    label: GroupLabel::Text(GROUP_GREEN_BLUE_DRAMON.clone()),
                    eligible: group_a,
                    min: 1,
                    max: 1,
                });
            }
            if !group_b.is_empty() {
                groups.push(RevealGroup {
                    label: GroupLabel::Text(GROUP_EXAMON.clone()),
                    eligible: group_b,
                    min: 1,
                    max: 1,
                });
            }
            let to_hand_offsets = if groups.is_empty() {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// inherited `[All Turns][Once Per Turn]` (`When::WhenSuspended`): when one of the controller's
/// Digimon with [Dramon]/[Examon] in its name becomes suspended, this Digimon gets +1000 DP for the turn.
fn on_ally_dramon_examon_suspended(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.is_digimon
            && (m.facts.matches_name(&query::PRINTED_1) || m.facts.matches_name(&query::PRINTED_2))
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 1000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-037",
    name: "ドラコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed "Green·Blue Lv.2 cost 1" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Bebydomon].
        DigivolveReq {
            name_exact: Some("ベビドモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 4 cards of your deck. Add 1 green or blue card with [Dramon] in its name and 1 card with [Examon] in its name among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の名称に「ドラモン」を含む緑か青のカードと名称に「エグザモン」を含むカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中名稱包含「龍獸」綠色或藍色的卡片和名稱包含「艾克薩獸」的卡片各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张名称中包含“龙兽”的绿色或蓝色卡牌和1张名称中包含“艾可萨兽”的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When one of your Digimon with [Dramon] or [Examon] in its name becomes suspended, this Digimon gets +1000 DP for the turn.",
                "【お互いのターン】［ターンに1回］名称に「ドラモン」か「エグザモン」を含む自分のデジモンがレストしたとき、このターンの間、このデジモンをDP+1000。",
                "【雙方回合】［每回合1次］我方名稱包含「龍獸」或「艾克薩獸」的數碼寶貝休息時，在這個回合，此數碼寶貝的DP值+1000。",
                "【双方的回合】[每回合1次]当我方名称中包含“龙兽”或“艾可萨兽”的数码宝贝转换为休息状态时，本回合中，此数码宝贝的DP+1000。",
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
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_ally_dramon_examon_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green [Dramon]-name card (group A).
    static GDRAMON: CardDef = CardDef {
        number: "T-GD",
        name: "コアドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An [Examon]-name card (group B).
    static EXAMON: CardDef = CardDef {
        number: "T-EX",
        name: "エグザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Dramon]-name ally whose suspension fires the inherited trigger.
    static DRAMON2: CardDef = CardDef {
        number: "T-DR2",
        name: "ウイングドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A carrier top (the buried Dracomon's instance top) — any Digimon works.
    static CARRIER_TOP: CardDef = CardDef {
        number: "T-CTOP",
        name: "グラウンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A [Main] suspender: suspends one of the controller's chosen Digimon.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
                    let t = ctx.pick_digimon(crate::FilterData::your_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The printed Green·Blue digivolve is OR (two single-colour lines) + the [Bebydomon] special line.
    #[test]
    fn digivolve_or_lines_and_bebydomon() {
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.colors.len() <= 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ベビドモン") && r.cost == 0)
        );
    }

    // [On Play]: top 4 = [green-Dramon(top), Examon, fill, fill] → add both.
    #[test]
    fn on_play_adds_both_groups() {
        let reg = Registry::new(vec![&CARD, &GDRAMON, &EXAMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-037".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-EX".into(),
            "T-GD".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GD".to_string()),
            "green [Dramon]-name added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-EX".to_string()),
            "[Examon]-name added"
        );
    }

    // Inherited [All Turns]: a [Dramon]-name ally becomes suspended → the buried Dracomon carrier
    // gets +1000 DP for the turn.
    #[test]
    fn inherited_dp_on_ally_dramon_suspend() {
        let reg = Registry::new(vec![&CARD, &CARRIER_TOP, &DRAMON2, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        // iid 1: the carrier (Dracomon buried under CARRIER_TOP) — its inherited box is live.
        g.players[0].battle.push(inst(1, &["EX3-037", "T-CTOP"]));
        // iid 2: a [Dramon]-name ally to suspend.
        g.players[0].battle.push(inst(2, &["T-DR2"]));
        // iid 3: the suspender.
        g.players[0].battle.push(inst(3, &["T-SUS"]));
        let base = crate::effective_dp(&g, &reg, 1);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // suspend the [Dramon]-name ally
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            base + 1000,
            "the carrier gained +1000 DP off the ally's suspension"
        );
    }
}
