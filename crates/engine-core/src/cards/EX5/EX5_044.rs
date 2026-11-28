//! EX5-044 Elecmon（エレキモン） — Digimon / Black·Green / Lv.3 / DP 1000 / play 3 / Rookie / Data / [Mammal].
//! Digivolve: Black·Green Lv.2: Cost 1 (§4-24 dump row `["black","green"]` = TWO single-colour OR
//!   lines). [Special Digivolution Condition] [Digivolve] [Frimon]: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 5 cards of your deck. Add 1 card with [Leomon] in its name among them
//!     to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Security] (none)
//!
//! - the printed "Black·Green Lv.2 cost 1" = §4-24 OR → two single-colour lines.
//!
//! References: §16-12, §2-3-1-2.

use crate::card_query::catalog::ex5_044 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_044::ADD_LEOMON;
use crate::decision::prompt::catalog::ex5_044::DEDIGIVOLVE_PICK;

/// "a card with [Leomon] in its name" — a name-substring match (alias-aware, so a "(Rule) Name: also
/// treated as [Leomon]" card like EX5-030 Liamon qualifies).
fn leomon_named(r: &RevealedCard) -> bool {
    r.matches_name(&query::NAME_CONTAINS_LEOMON)
}

/// `[On Play]`: reveal top 5, add 1 [Leomon]-name card, rest to the deck bottom.
fn on_play_reveal_five(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // "Add 1 card …" — a forced single pick among the eligible (skipped when none is revealed).
            let to_hand_offsets: Vec<DeckOffset> =
                pick_one_revealed_where(ctx, &revealed, leomon_named, &ADD_LEOMON)?
                    .into_iter()
                    .collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Inherited `[On Deletion]`: ＜De-Digivolve 1＞ 1 chosen opponent Digimon.
fn inherited_on_deletion_dedigivolve(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-044",
    name: "エレキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed "Black·Green Lv.2 cost 1" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Frimon]: Cost 0 (bare-bracket name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("フリモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【消滅時】相手のデジモン1体を≪退化1≫。",
                "【消滅時】將對方1隻數碼寶貝《退化1》。",
                "【消灭时】将对方的1只数码宝贝《退化1》。",
            ),
        },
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
                "[On Play] Reveal the top 5 cards of your deck. Add 1 card with [Leomon] in its name among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から5枚オープンする。その中の名称に「レオモン」を含むカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開5張卡片。將其中1張名稱包含「獅子獸」的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的5张卡牌。将其中1张名称中包含“狮子兽”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| on_play_reveal_five(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion_dedigivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LEOMON: CardDef = CardDef {
        number: "T-LEO",
        name: "レオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Main-phase helper that deletes iid 1 to drive the buried Elecmon's inherited box.
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "Opptopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "Oppundermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("フリモン") && r.cost == 0)
        );
    }

    // [On Play]: reveal 5, add the [Leomon] card, return the other 4 to the deck bottom.
    #[test]
    fn on_play_adds_leomon_and_returns_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &LEOMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-044".into()];
        // tail = top: revealed top 5 = LEOMON(o0) then 4 fillers.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-LEO".into(),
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LEO"),
            "the [Leomon] card was added to hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "no filler entered the hand"
        );
        // The 4 fillers went to the deck BOTTOM (not the trash).
        assert!(
            c.players[0].trash.is_empty(),
            "rest returned to deck, not trashed"
        );
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-FILL").count(),
            4,
            "4 fillers back in deck"
        );
    }

    // Inherited [On Deletion]: deleting the carrier ＜De-Digivolve 1＞s a chosen opponent Digimon.
    #[test]
    fn inherited_on_deletion_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        // iid 1: an opponent-facing carrier over a buried Elecmon (inherited box live).
        g.players[0].battle.push(inst(1, &["EX5-044", "T-OTOP"]));
        g.players[0].battle.push(inst(9, &["T-DEL"]));
        g.players[1].battle.push(inst(10, &["T-OUND", "T-OTOP"])); // a 2-card stack to de-digivolve
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .cloned()
            .unwrap();
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OUND"),
            "top dv-card trashed by ＜De-Digivolve＞"
        );
    }
}
