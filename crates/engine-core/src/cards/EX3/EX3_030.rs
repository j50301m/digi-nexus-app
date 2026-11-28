//! EX3-030 Gatomon（テイルモン） — Yellow Digimon, Lv.4, DP 4000, play cost 4, Champion, [Holy Beast], Vaccine.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 yellow card with [Angel], [Cherub],
//!         [Throne], [Authority], [Seraph], or [Virtue] in one of its traits and 1 card with
//!         [Four Great Dragons] in its traits among them to your hand. Place the rest at the bottom
//!         of your deck in any order.
//! Inherited: [Your Turn][Once Per Turn] When you play a Digimon with [Four Great Dragons] in its
//!         traits, 1 of those Digimon gains ＜Rush＞ for the turn.
//! Security: (none)
//! Q&A:
//!   Q3406/Q3407 — the [On Play] reveal-add adds as many as possible (both groups if present, either
//!     alone otherwise) — same two-group model as EX3-028 (Q3403/Q3404).

use crate::card_query::catalog::ex3_030 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex3_030::RUSH_PICK;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_030::GROUP_YELLOW_ANGEL;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_030::GROUP_FOUR_GREAT_DRAGONS;

use crate::decision::prompt::catalog::ex3_030::REVEAL_PROMPT;

/// Group A: 「特徴に「天使型」を含む黄のカード」 — the 天使型 fragment covers 大天使型, 智天使型 …
fn yellow_angel_family(d: &impl CardTraits) -> bool {
    d.printed_colors().contains(&Color::Yellow) && d.matches_trait(&query::TRAIT_CONTAINS_ANGEL)
}

fn four_great_dragons(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex3_030::PRINTED_1.matches(&d)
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
            let group_a: Vec<DeckOffset> = revealed_offsets_where(&reveal, yellow_angel_family);
            let group_b: Vec<DeckOffset> = revealed_offsets_where(&reveal, four_great_dragons);
            let mut groups: Vec<RevealGroup> = Vec::new();
            if !group_a.is_empty() {
                groups.push(RevealGroup {
                    label: GroupLabel::Text(GROUP_YELLOW_ANGEL.clone()),
                    eligible: group_a,
                    min: 1,
                    max: 1,
                });
            }
            if !group_b.is_empty() {
                groups.push(RevealGroup {
                    label: GroupLabel::Text(GROUP_FOUR_GREAT_DRAGONS.clone()),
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

/// inherited `[Your Turn][Once Per Turn]` (`When::WhenPlayed` board observer): when the controller
/// plays a Digimon with [Four Great Dragons] in its traits, that Digimon gains ＜Rush＞ for the turn.
fn on_fgd_played_grant_rush_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // [Your Turn] + "when YOU play".
        if ctx.game.turn() != ctx.controller || player != ctx.controller {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| four_great_dragons(&d)) {
            return false;
        }
        true
    })
}

fn on_fgd_played_grant_rush(ctx: &Ctx) -> RunResult {
    let subjects = ctx
        .event
        .digimon_plays()
        .filter(|play| {
            play.player == ctx.controller
                && play
                    .facts
                    .as_ref()
                    .is_some_and(|facts| facts.matches_trait(&query::PRINTED_1))
        })
        .map(|play| play.iid.clone())
        .collect();
    let Some(iid) = pick_one_surviving_member(ctx, subjects, &RUSH_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![iid],
        keyword: Kw::Rush,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-030",
    name: "テイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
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
                "[On Play] Reveal the top 4 cards of your deck. Add 1 yellow card with [Angel], [Cherub], [Throne], [Authority], [Seraph], or [Virtue] in one of its traits and 1 card with [Four Great Dragons] in its traits among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「天使型」を含む黄のカードと特徴に「四大竜」を持つカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中含有「天使型」特徵黃色的卡片和擁有「四大龍」特徵的卡片各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张特征中包含“天使型”的黄色卡牌和1张拥有“四大龙”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play a Digimon with [Four Great Dragons] in its traits, 1 of those Digimon gains ＜Rush＞ for the turn. (This Digimon may attack the turn it was played.)",
                "【自分のターン】［ターンに1回］特徴に「四大竜」を持つ自分のデジモンが登場したとき、このターンの間、そのデジモン1体は≪速攻≫（このデジモンは登場したターンでもアタックできる）を得る。",
                "【我方回合】［每回合1次］我方擁有「四大龍」特徵的數碼寶貝登場時，在這個回合，該數碼寶貝獲得《速攻》（此數碼寶貝在登場回合即可攻擊）。",
                "【我方的回合】[每回合1次]当我方拥有“四大龙”特征的数码宝贝登场时，本回合中，其中1只数码宝贝获得《速攻》（此数码宝贝在登场的回合中也能进行攻击）效果。",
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
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_fgd_played_grant_rush_trigger)),
                run: |ctx| on_fgd_played_grant_rush(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL: CardDef = CardDef {
        number: "T-ANGEL",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static FGD: CardDef = CardDef {
        number: "T-FGD",
        name: "ゴッドドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        traits: &[
            crate::TypeTrait::HOLY_DRAGON,
            crate::TypeTrait::FOUR_GREAT_DRAGONS,
        ],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: both groups present → add both.
    #[test]
    fn on_play_adds_both_groups() {
        let reg = Registry::new(vec![&CARD, &ANGEL, &FGD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FILL"]));
        g.players[0].hand = vec!["EX3-030".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FGD".into(),
            "T-ANGEL".into(),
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
                .any(|card| card.number() == &"T-ANGEL".to_string())
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FGD".to_string())
        );
    }

    // Inherited [Your Turn]: with Gatomon BURIED (its inherited box live), playing a [Four Great
    // Dragons] Digimon grants THAT Digimon ＜Rush＞ for the turn.
    #[test]
    fn inherited_grants_rush_to_played_fgd() {
        let reg = Registry::new(vec![&CARD, &FGD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        // Gatomon buried under a filler top → its [Your Turn] inherited observer is live.
        g.players[0].battle.push(inst(1, &["EX3-030", "T-FILL"]));
        g.players[0].hand = vec!["T-FGD".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-FGD"))
            .expect("FGD played");
        assert!(
            crate::has_keyword(c, &reg, played.iid, Property::Rush),
            "the played [Four Great Dragons] Digimon gained ＜Rush＞"
        );
    }
}
