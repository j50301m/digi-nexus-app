//! EX12-007 Gammamon（ガンマモン） — Digimon / Red·Yellow / Lv.3 / DP 2000 / play cost 3 / Rookie / Virus /
//!   [Ceratopsian]/[VB].
//! Digivolve (standard): Red·Yellow Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [Gurimon]/Lv.2 w/[VB] trait: Cost 0
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Gammamon] in its text and
//!   1 card with the [VB] trait among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//!
//! Q&A references: Q6729.
//!
//! References: §2-3-1-2.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_007::GROUP_GAMMAMON_TEXT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_007::GROUP_VB_TRAIT;

use crate::decision::prompt::catalog::ex12_007::REVEAL_ADD;

/// A card with the [VB] trait.
fn vb_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex12_007::TRAIT_EXACT_1.matches(&d)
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
                |candidate| crate::card_query::catalog::ex12_007::TEXT_GAMMAMON.matches(candidate),
                &GROUP_GAMMAMON_TEXT,
            );
            let b = group(vb_trait, &GROUP_VB_TRAIT);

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
    number: "EX12-007",
    name: "ガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::CERATOPSIAN, crate::TypeTrait::VB],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // SDC "[Gurimon]" — a §2-3-1-2 bare-bracket name slot (exact, alias-aware).
        DigivolveReq {
            name_exact: Some("グリモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.2 w/[VB] trait" — trait line, no colour gate.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["VB"],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Gammamon] in its text and 1 card with the [VB] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の「ガンマモン」の記述があるカード1枚と特徴「VB」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「伽馬獸」的卡片和1張擁有「VB」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“伽马兽”的卡牌和1张拥有“VB”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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

    // A [Gammamon]-in-text card (name-contains) without [VB].
    static GTEXT: CardDef = CardDef {
        number: "T-GTEXT7",
        name: "ベテルガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [VB]-trait card without [Gammamon] in its text.
    static VB1: CardDef = CardDef {
        number: "T-VB7",
        name: "Vbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    // A card satisfying BOTH groups (Gammamon-named AND [VB]) — the overlap-dedupe case.
    static BOTH: CardDef = CardDef {
        number: "T-BOTH7",
        name: "ガンマモンX",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    // A vanilla matching neither group.
    static VAN: CardDef = CardDef {
        number: "T-VAN7",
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
        assert_eq!(CARD.number, "EX12-007");
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "Red + Yellow Lv.2 cost-1 lines + the [Gurimon] and Lv.2-[VB] SDC lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("グリモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["VB"] && r.level == Some(2) && r.cost == 0)
        );
        assert_eq!(
            CARD.persistent.len(),
            1,
            "the inherited [Your Turn] +2000 DP"
        );
    }

    // [On Play]: reveals a Gammamon-text card, a [VB] card and a vanilla → the two matches reach
    // the HAND and the vanilla goes to the deck BOTTOM. The offsets are resolved by the engine
    // against the real deck, so a mis-numbered offset shows up as the wrong card in hand.
    #[test]
    fn on_play_adds_gammamon_text_and_vb() {
        let reg = Registry::new(vec![&CARD, &GTEXT, &VB1, &VAN]);
        let mut g = base_game();
        g.memory = 6; // above the play cost 3
        g.players[0].hand = vec!["EX12-007".into()];
        // Deck top→down: GTEXT (offset 0), VB1 (offset 1), vanilla (offset 2). Tail = top.
        g.players[0].deck = vec!["T-VAN7".into(), "T-VB7".into(), "T-GTEXT7".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        let mut hand = c.players[0].hand.clone();
        hand.sort_by(|a, b| a.number().cmp(b.number()));
        assert_eq!(
            hand,
            vec!["T-GTEXT7".to_string(), "T-VB7".to_string()],
            "the [Gammamon]-text card and the [VB] card reached the hand"
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-VAN7".to_string()],
            "the rest went to the bottom of the deck"
        );
    }

    // A single card matching BOTH groups is added ONCE (dropped from group A, kept in group B).
    #[test]
    fn on_play_overlap_card_added_once() {
        let reg = Registry::new(vec![&CARD, &BOTH, &VAN]);
        let mut g = base_game();
        g.memory = 6;
        g.players[0].hand = vec!["EX12-007".into()];
        // Deck top→down: BOTH (offset 0), vanilla, vanilla.
        g.players[0].deck = vec!["T-VAN7".into(), "T-VAN7".into(), "T-BOTH7".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0]), Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-BOTH7".to_string()],
            "the dual-match card is added exactly once"
        );
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // No matching cards revealed → nothing is asked, nothing added, all 3 to the bottom.
    #[test]
    fn on_play_no_matches_all_to_bottom() {
        let reg = Registry::new(vec![&CARD, &VAN]);
        let mut g = base_game();
        g.memory = 6;
        g.players[0].hand = vec!["EX12-007".into()];
        g.players[0].deck = vec!["T-VAN7".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1, 2])],
        );
        let c = e.committed();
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
