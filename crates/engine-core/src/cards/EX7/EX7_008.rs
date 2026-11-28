//! EX7-008 ToyAgumon（トイアグモン） — Red Digimon, Lv.3, DP 1000, play cost 3, Rookie, Vaccine, [Puppet].
//! Digivolve: Red Lv.2: Cost 0.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.2 w/[Three Musketeers] in text: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Three Musketeers] in its text and
//!     1 Option card with a use cost of 6 among them to the hand. Return the rest to the bottom of the
//!     deck.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A:
//!   Q3829 — "add as many as possible": each of the two adds is FORCED up to its available maximum.
//!
//! Q&A references: Q5846.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex7_008::GROUP_OPTION_USE_COST_6;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex7_008::GROUP_THREE_MUSKETEERS_IN_TEXT;

use crate::decision::prompt::catalog::ex7_008::REVEAL_ADD;

/// A card with [Three Musketeers] in its text (name / traits / effect text — the §A7 text family).
fn three_musketeers_in_text(d: &impl CardFacts) -> bool {
    crate::card_query::catalog::ex7_008::TEXT_THREEMUSKETEERS.matches(d)
}

/// An Option card with a use cost of exactly 6 (an Option's play cost IS its §9-1-1 use cost).
fn option_use_cost_6(ctx: &Ctx, d: &impl CardFacts) -> bool {
    d.is_option_card()
        && ctx
            .option_use_cost(ctx.controller, CardZone::Deck, d)
            .equal_to(6)
}

fn on_play(ctx: &Ctx) -> RunResult {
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
            let group =
                |accept: &dyn Fn(&RevealedCard) -> bool, heading: &HeadingRef| -> RevealGroup {
                    let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, accept);
                    let n = eligible.len().min(1) as u8; // "add as many as possible" → forced ≤1 each
                    RevealGroup {
                        label: GroupLabel::Text(heading.clone()),
                        eligible,
                        min: n,
                        max: n,
                    }
                };
            // Keep shared candidates so distinct cards can fill both roles.
            let a = group(&three_musketeers_in_text, &GROUP_THREE_MUSKETEERS_IN_TEXT);
            let b = group(&|d| option_use_cost_6(ctx, d), &GROUP_OPTION_USE_COST_6);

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
    number: "EX7-008",
    name: "トイアグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Three Musketeers] in text: Cost 0 — the `name` slot
        // convention (`digivolve_line_ok` accepts a source whose name/text references [3M]). No colour
        // gate (the special line is text-scoped, not colour-scoped).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Three Musketeers] in its text and 1 Option card with a use cost of 6 among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の「三銃士」の記述があるカード1枚と使用コスト6のオプションカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「三槍手」的卡片和1張消耗值6的行動卡加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“三枪手”的卡牌和1张费用为6的选项卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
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

    // A [3M]-in-text card without the trait — via a whitelisted number (BT21-054 Shotmon).
    static SHOTMON: CardDef = CardDef {
        number: "BT21-054",
        name: "ショットモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPT6: CardDef = CardDef {
        number: "T-OPT6",
        name: "Big Option",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // The special-dv line accepts a Lv.2 source whose TEXT references [3M] (via the allowlist).
    #[test]
    fn special_dv_line_accepts_three_musketeers_in_text_source() {
        static M_EGG: CardDef = CardDef {
            number: "BT21-054", // whitelisted [3M]-in-text (stand-in for a Lv.2 in-text source)
            name: "InTextEgg",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let line = &CARD.digivolve[1];
        assert!(
            crate::sim::digivolve_line_ok(line, &crate::LiveCard::loose(&M_EGG)),
            "a Lv.2 source that references [3M] in text satisfies the special line"
        );
        // A plain Lv.2 with no [3M] in text does NOT satisfy the special line.
        static PLAIN: CardDef = CardDef {
            number: "T-PLAIN",
            name: "Plainmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        assert!(!crate::sim::digivolve_line_ok(
            line,
            &crate::LiveCard::loose(&PLAIN)
        ));
    }

    // [On Play]: reveals a [3M]-in-text card + an Option cost-6 + a vanilla → force-adds the first two.
    #[test]
    fn on_play_adds_in_text_card_and_option_cost_6() {
        let reg = Registry::new(vec![&CARD, &SHOTMON, &OPT6, &VANILLA]);
        let mut g = base_game();
        g.memory = 6; // above the play cost of 3
        g.players[0].hand = vec!["EX7-008".into()];
        // Deck top→down: Shotmon (offset0, the very top = the tail), OPT6, vanilla.
        g.players[0].deck = vec!["T-VAN".into(), "T-OPT6".into(), "BT21-054".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1])], // Shotmon (group A) + OPT6 (group B)
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "BT21-054"));
        assert!(c.players[0].hand.iter().any(|x| x == "T-OPT6"));
        assert_eq!(
            c.players[0].deck,
            vec!["T-VAN".to_string()],
            "the unpicked card went back to the bottom of the deck"
        );
    }

    #[test]
    fn inherited_your_turn_dp_2000() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-008", "T-HOST"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Dp(2000)),
            "inherited [Your Turn] +2000 DP applies on your turn"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }

    #[test]
    fn reveal_keeps_all_available_overlapping_roles() {
        for seat in [0, 1] {
            let filler = &crate::cards::card_bt1_010::CARD;
            let matched = &crate::cards::card_ex7_070::CARD;
            let reg = Registry::new(vec![&CARD, filler, matched]);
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
