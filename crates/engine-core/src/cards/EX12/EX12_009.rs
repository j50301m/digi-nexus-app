//! EX12-009 Wankomon（ワンコモン） — Digimon / Red / Lv.3 / DP 2000 / play cost 3 / Rookie / Vaccine /
//!   [Beast]/[Shambala]/[TB].
//! Digivolve: Red 0 from Lv.2.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[Shambala] trait: Cost 0
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Shambala] trait and
//!   1 card with the [TB] trait among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited Effect]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_009::GROUP_SHAMBALA_TRAIT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_009::GROUP_TB_TRAIT;

use crate::decision::prompt::catalog::ex12_009::REVEAL_ADD;

/// A card with the [Shambala] trait.
fn shambala_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex12_009::TRAIT_EXACT_1.matches(&d)
}

/// A card with the [TB] trait.
fn tb_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex12_009::TRAIT_EXACT_2.matches(&d)
}

fn on_play_reveal_add(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let group = |accept: fn(&RevealedCard) -> bool, heading: &HeadingRef| -> RevealGroup {
                let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, accept);
                let n = eligible.len().min(1) as u8; // forced "add 1" per criterion, up to availability
                RevealGroup {
                    label: GroupLabel::Text(heading.clone()),
                    eligible,
                    min: n,
                    max: n,
                }
            };
            // Keep shared candidates so distinct cards can fill both roles.
            let a = group(shambala_trait, &GROUP_SHAMBALA_TRAIT);
            let b = group(tb_trait, &GROUP_TB_TRAIT);

            let to_hand_offsets =
                ctx.pick_grouped_from_revealed_prompt(&reveal, vec![a, b], &REVEAL_ADD)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-009",
    name: "ワンコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.2 w/[Shambala] trait" — trait line, no colour gate.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["シャンバラ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::TB,
    ],
    effect_texts: &[EffectText {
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Shambala] trait and 1 card with the [TB] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴「シャンバラ」を持つカード1枚と特徴「TB」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「香巴拉」特徵的卡片和1張擁有「TB」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“香巴拉”特征的卡牌和1张拥有“TB”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal_add(ctx),
        },
    )],
    persistent: &[Persistent {
        // [Inherited][Your Turn] This Digimon gets +2000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Shambala]-only card (not [TB]).
    static SHAM: CardDef = CardDef {
        number: "T-SHAM",
        name: "Shambalamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::SHAMBALA],
        ..CardDef::EMPTY
    };
    // A [TB]-only card (not [Shambala]).
    static TB: CardDef = CardDef {
        number: "T-TB",
        name: "Tbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TB],
        ..CardDef::EMPTY
    };
    // A card with BOTH traits (the overlap-dedupe case).
    static BOTH: CardDef = CardDef {
        number: "T-BOTH",
        name: "Bothmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SHAMBALA, crate::TypeTrait::TB],
        ..CardDef::EMPTY
    };
    // A vanilla with neither trait (never added).
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-009");
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "Red Lv.2 line + Lv.2 [Shambala] SDC"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["シャンバラ"] && r.level == Some(2) && r.cost == 0)
        );
        assert_eq!(
            CARD.persistent.len(),
            1,
            "the inherited [Your Turn] +2000 DP"
        );
    }

    /// Play Wankomon from hand onto `deck` (head = bottom, tail = top); `script` answers the
    /// forced grouped add. Returns the committed board.
    fn play_on(deck: &[&str], script: &[Answer]) -> Game {
        let reg = Registry::new(vec![&CARD, &SHAM, &TB, &BOTH, &VANILLA]);
        let mut g = base_game();
        g.memory = 5; // above the play cost 3, so the turn does not hand over mid-effect
        g.players[0].hand = vec!["EX12-009".into()];
        g.players[0].deck = deck.iter().map(|c| c.to_string()).map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, script);
        e.committed().clone()
    }

    // [On Play]: reveals a [Shambala]-only, a [TB]-only, and a vanilla → force-adds the first two.
    #[test]
    fn on_play_adds_shambala_and_tb() {
        // Deck top→down: SHAM (offset 0), TB (offset 1), vanilla (offset 2).
        let c = play_on(&["T-VAN", "T-TB", "T-SHAM"], &[Answer::Indices(vec![0, 1])]);
        let mut hand = c.players[0].hand.clone();
        hand.sort_by(|a, b| a.number().cmp(b.number()));
        assert_eq!(hand, vec!["T-SHAM".to_string(), "T-TB".to_string()]);
        assert_eq!(c.players[0].deck, vec!["T-VAN".to_string()]);
    }

    // A single revealed card with BOTH traits is added ONCE (the disjoint-group dedupe drops it
    // from group A, leaving it only in group B).
    #[test]
    fn on_play_overlap_card_added_once() {
        let c = play_on(
            &["T-VAN", "T-VAN", "T-BOTH"],
            &[Answer::Indices(vec![0]), Answer::Indices(vec![0, 1])],
        );
        assert_eq!(c.players[0].hand, vec!["T-BOTH".to_string()]);
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // No matching cards revealed → both groups are empty, so nothing is even asked and all 3
    // go back to the bottom.
    #[test]
    fn on_play_no_matches_all_to_bottom() {
        let c = play_on(
            &["T-VAN", "T-VAN", "T-VAN"],
            &[Answer::Indices(vec![0, 1, 2])],
        );
        assert!(c.players[0].hand.is_empty());
        assert_eq!(c.players[0].deck.len(), 3);
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }

    #[test]
    fn reveal_keeps_all_available_overlapping_roles() {
        for seat in [0, 1] {
            let filler = &crate::cards::card_bt1_010::CARD;
            let matched = &CARD;
            let reg = Registry::new(vec![&CARD, filler]);
            for count in [0usize, 1, 2] {
                let mut g = Game::new();
                g.turn = 0;
                g.phase = Phase::Main;
                g.turn_count = 5;
                g.memory = 10;
                g.next_iid = 100;
                g.players[0].hand = vec![CARD.number.into()];
                g.players[0].deck = vec![filler.number.into(); 3 - count];
                g.players[0]
                    .deck
                    .extend(std::iter::repeat_n(matched.number.into(), count));
                let script = if count == 0 {
                    vec![]
                } else {
                    vec![Answer::Indices((0..count).collect())]
                };
                let mut e =
                    Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
                crate::cards::common::act_scripted_with_placement_order(
                    &mut e,
                    Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    },
                    &script,
                );
                assert_eq!(e.committed().players[seat].hand.len(), count);
                assert!(
                    e.committed().players[seat]
                        .hand
                        .iter()
                        .all(|card| card.number() == matched.number)
                );
                assert_eq!(e.committed().players[seat].deck.len(), 3 - count);
            }
        }
    }
}
