//! EX8-039 Tentomon（テントモン） — Digimon / Green / Lv.3 / DP 1000 / play cost 3 / Rookie / Vaccine /
//!   [Insectoid]/[NSp].
//! Digivolve: Green Lv.2: Cost 0.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[NSp] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Insectoid] trait and 1 card
//!     with the [NSp] trait among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex8_039::GROUP_INSECTOID;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex8_039::GROUP_NSP;

use crate::decision::prompt::catalog::ex8_039::REVEAL_ADD;

/// A card with the [Insectoid] trait.
fn insectoid_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex8_039::TRAIT_EXACT_1.matches(&d)
}

/// A card with the [NSp] trait.
fn nsp_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex8_039::TRAIT_EXACT_2.matches(&d)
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
            let a = group(insectoid_trait, &GROUP_INSECTOID);
            let b = group(nsp_trait, &GROUP_NSP);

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
    number: "EX8-039",
    name: "テントモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::NSP],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Insectoid] trait and 1 card with the [NSp] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「昆虫型」を持つカード1枚と特徴に「NSp」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「昆蟲型」特徵的卡片和擁有「NSp」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“昆虫型”特征的卡牌和1张拥有“NSp”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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

    // An [Insectoid]-only card (not [NSp]).
    static INSECT_ONLY: CardDef = CardDef {
        number: "T-INS",
        name: "Insectmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    // An [NSp]-trait card WITHOUT [Insectoid] (only group B eligible).
    static NSP_ONLY: CardDef = CardDef {
        number: "T-NSP",
        name: "Nspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A yellow Lv.2 [NSp] — satisfies ONLY the trait special line (not the green colour line).
    static NSP2: CardDef = CardDef {
        number: "T-NSP2",
        name: "Nspbabymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        traits: &[crate::TypeTrait::NSP],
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

    /// Play Tentomon from hand onto `deck` (head = bottom, tail = top); `script` answers the
    /// forced grouped add. Returns the committed board.
    fn play_on(deck: &[&str], script: &[Answer]) -> Game {
        let reg = Registry::new(vec![&CARD, &INSECT_ONLY, &NSP_ONLY, &VANILLA, &NSP2]);
        let mut g = base_game();
        g.memory = 5; // above the play cost 3, so the turn does not hand over mid-effect
        g.players[0].hand = vec!["EX8-039".into()];
        g.players[0].deck = deck.iter().map(|c| c.to_string()).map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, script);
        e.committed().clone()
    }

    // [On Play]: reveals an [Insectoid]-only, an [NSp], and a vanilla → force-adds the first two.
    #[test]
    fn on_play_adds_insectoid_and_nsp() {
        // Deck top→down: INSECT_ONLY (offset 0), NSP_ONLY (offset 1), vanilla (offset 2).
        let c = play_on(&["T-VAN", "T-NSP", "T-INS"], &[Answer::Indices(vec![0, 1])]);
        let mut hand = c.players[0].hand.clone();
        hand.sort_by(|a, b| a.number().cmp(b.number()));
        assert_eq!(hand, vec!["T-INS".to_string(), "T-NSP".to_string()]);
        assert_eq!(c.players[0].deck, vec!["T-VAN".to_string()]);
    }

    // Only an [NSp]-only card revealed (no [Insectoid]) → group A empty, only 1 added.
    #[test]
    fn on_play_adds_only_available_group() {
        let c = play_on(
            &["T-VAN", "T-VAN", "T-NSP"],
            &[Answer::Indices(vec![0]), Answer::Indices(vec![0, 1])],
        );
        assert_eq!(c.players[0].hand, vec!["T-NSP".to_string()]);
        assert_eq!(c.players[0].deck.len(), 2);
    }

    #[test]
    fn inherited_your_turn_dp_2000() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-039", "T-HOST"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Dp(2000)),
            "inherited [Your Turn] +2000 DP applies on your turn"
        );
        g.turn = 1; // opponent's turn — no [Your Turn] grant
        assert!(
            !crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Dp(2000)),
            "no +2000 DP on the opponent's turn"
        );
    }

    // The [NSp] trait special line: a YELLOW Lv.2 [NSp] digivolves in for cost 0.
    #[test]
    fn digivolves_via_nsp_trait_line() {
        let reg = Registry::new(vec![&CARD, &NSP2]);
        let mut g = base_game();
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle = vec![inst(1, &["T-NSP2"])];
        g.players[0].hand = vec!["EX8-039".into()];
        g.players[0].deck = vec!["T-NSP2".into(); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // The yellow source matches only the [NSp] trait line, so there is no cost-line
            // choice to make; the [On Play] box does not fire on a digivolve.
            &[],
        );
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-NSP2", "EX8-039"]);
        assert_eq!(c.memory, 5, "the [NSp] trait line costs 0");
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
