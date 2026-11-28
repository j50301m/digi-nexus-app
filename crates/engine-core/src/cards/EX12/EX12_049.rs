//! EX12-049 Angoramon（アンゴラモン） — Digimon / Green·Black / Lv.3 / DP 2000 / play cost 3 / Rookie / Vaccine /
//!   [Beast]/[NSp].
//! Digivolve (standard): Green·Black Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [Bosamon]/Lv.2 w/[NSp] trait: Cost 0
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Angoramon] in its text and
//!   1 card with the [NSp] trait among them to the hand. Return the rest to the bottom of the
//!   deck.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//!
//! References: Q6824, §2-3-1-2.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_049::GROUP_ANGORAMON_TEXT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_049::GROUP_NSP_TRAIT;

use crate::decision::prompt::catalog::ex12_049::REVEAL_ADD;

/// A card with the [NSp] trait.
fn nsp_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex12_049::TRAIT_EXACT_1.matches(&d)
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
            let a = group(
                |candidate| crate::card_query::catalog::ex12_049::TEXT_ANGORAMON.matches(candidate),
                &GROUP_ANGORAMON_TEXT,
            );
            let b = group(nsp_trait, &GROUP_NSP_TRAIT);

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
    number: "EX12-049",
    name: "アンゴラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::NSP],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // SDC "[Bosamon]" — a §2-3-1-2 bare-bracket exact-name slot, no level/colour gate.
        DigivolveReq {
            name_exact: Some("ボサモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.2 w/[NSp] trait".
        DigivolveReq {
            traits: &["NSp"],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Angoramon] in its text and 1 card with the [NSp] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の「アンゴラモン」の記述があるカード1枚と特徴「NSp」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「安哥拉獸」的卡片和1張擁有「NSp」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“安哥拉兽”的卡牌和1张拥有“NSp”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
        // [Inherited][All Turns] This Digimon gets +1000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Angoramon]-in-text card WITHOUT [NSp] (group A only — name-contains).
    static ATEXT: CardDef = CardDef {
        number: "T-ATEXT49",
        name: "Xアンゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An [NSp]-trait card without Angoramon text (group B only).
    static NSP: CardDef = CardDef {
        number: "T-NSP49",
        name: "Nspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    // BOTH criteria (Angoramon in name + [NSp]) — the overlap-dedupe case.
    static BOTH: CardDef = CardDef {
        number: "T-BOTH49",
        name: "ジンバーアンゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    // Neither criterion.
    static VAN: CardDef = CardDef {
        number: "T-VAN49",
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
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "two §4-24 colour lines + the [Bosamon] name slot + the Lv.2 [NSp] line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ボサモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["NSp"] && r.level == Some(2) && r.cost == 0)
        );
        assert_eq!(
            CARD.persistent.len(),
            1,
            "the inherited [All Turns] +1000 DP"
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Angoramon).matches(&CARD),
            "this card names itself"
        );
    }

    // [On Play]: an Angoramon-text card + an [NSp] card among the 3 → both force-added.
    #[test]
    fn on_play_adds_text_and_nsp_cards() {
        let reg = Registry::new(vec![&CARD, &ATEXT, &NSP, &VAN]);
        let mut g = base_game();
        g.memory = 6; // above the play cost of 3
        g.players[0].hand = vec!["EX12-049".into()];
        // Deck top→down: ATEXT (offset 0, the tail), NSP (offset 1), vanilla (offset 2).
        g.players[0].deck = vec!["T-VAN49".into(), "T-NSP49".into(), "T-ATEXT49".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-ATEXT49"));
        assert!(c.players[0].hand.iter().any(|x| x == "T-NSP49"));
        assert_eq!(
            c.players[0].deck,
            vec!["T-VAN49".to_string()],
            "the unpicked card went back to the bottom"
        );
    }

    // A single card matching BOTH groups is added ONCE (dropped from group A, kept in group B).
    #[test]
    fn on_play_overlap_card_added_once() {
        let reg = Registry::new(vec![&CARD, &ATEXT, &NSP, &BOTH, &VAN]);
        let mut g = base_game();
        g.memory = 6;
        g.players[0].hand = vec!["EX12-049".into()];
        g.players[0].deck = vec!["T-VAN49".into(), "T-VAN49".into(), "T-BOTH49".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0]), Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .hand
                .iter()
                .filter(|x| *x == "T-BOTH49")
                .count(),
            1,
            "the dual-criteria card is added exactly once"
        );
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // No matches → nothing added, all 3 revealed cards to the bottom (and no pause at all).
    #[test]
    fn on_play_no_matches_all_to_bottom() {
        let reg = Registry::new(vec![&CARD, &ATEXT, &NSP, &VAN]);
        let mut g = base_game();
        g.memory = 6;
        g.players[0].hand = vec!["EX12-049".into()];
        g.players[0].deck = vec!["T-VAN49".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1, 2])],
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "nothing added");
        assert_eq!(c.players[0].deck.len(), 3, "all three back to the bottom");
    }

    // Inherited [All Turns] +1000 DP on the carrier.
    #[test]
    fn inherited_all_turns_dp_1000() {
        let reg = Registry::new(vec![&CARD, &ATEXT]);
        let mut g = base_game();
        g.players[0].battle.push(Instance::new(
            1,
            vec!["EX12-049".into(), "T-ATEXT49".into()],
        ));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 1000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000 + 1000);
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
