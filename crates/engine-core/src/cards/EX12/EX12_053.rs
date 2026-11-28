//! EX12-053 Hagurumon（ハグルモン） — Digimon / Black / Lv.3 / DP 2000 / play cost 3 / Rookie / Virus /
//!   [Machine]/[ME].
//! Digivolve: Black Lv.2: Cost 0.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[ME] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Machine], [Cyborg] or
//!     [Mutant] trait and 1 card with the [ME] trait among them to the hand. Return the rest to
//!     the bottom of the deck.
//! [Inherited]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (none)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_053::GROUP_MACHINE_CYBORG_OR_MUTANT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_053::GROUP_ME_TRAIT;

use crate::decision::prompt::catalog::ex12_053::REVEAL_ADD;

/// A card with the [Machine], [Cyborg] or [Mutant] trait (group A).
fn machine_cyborg_or_mutant(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex12_053::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex12_053::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::ex12_053::TRAIT_EXACT_3.matches(&d)
}

/// A card with the [ME] trait (group B).
fn me_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex12_053::TRAIT_EXACT_4.matches(&d)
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
            let a = group(machine_cyborg_or_mutant, &GROUP_MACHINE_CYBORG_OR_MUTANT);
            let b = group(me_trait, &GROUP_ME_TRAIT);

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
    number: "EX12-053",
    name: "ハグルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[ME] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ME"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::ME],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Machine], [Cyborg] or [Mutant] trait and 1 card with the [ME] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴「マシーン型」/「サイボーグ型」/「突然変異型」を持つカード1枚と特徴「ME」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「機械型」/「生化型」/「突然變異型」特徵的卡片和1張擁有「ME」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“机械型”/“改造型”/“突然变异型”特征的卡牌和1张拥有“ME”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
    // Inherited ＜Blocker＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Machine]-only card (not [ME]) — only group A eligible.
    static MACH_ONLY: CardDef = CardDef {
        number: "T-MACH",
        name: "Machinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // An [ME]-only card (no [Machine]/[Cyborg]/[Mutant]) — only group B eligible.
    static ME_ONLY: CardDef = CardDef {
        number: "T-ME",
        name: "Memon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ME],
        ..CardDef::EMPTY
    };
    // A card with BOTH ([Machine]+[ME], like Hagurumon itself) — the overlap case.
    static BOTH: CardDef = CardDef {
        number: "T-BOTH",
        name: "Bothmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::ME],
        ..CardDef::EMPTY
    };
    // Neither trait — never added.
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
    // A carrier top for the inherited ＜Blocker＞.
    static CARR: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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

    // [On Play]: reveals a [Machine]-only, an [ME]-only and a vanilla → both matches reach the
    // HAND (offsets resolved by the engine against the real deck) and the vanilla goes to the
    // deck bottom.
    #[test]
    fn on_play_adds_one_per_group() {
        let reg = Registry::new(vec![&CARD, &MACH_ONLY, &ME_ONLY, &VANILLA]);
        let mut g = base_game();
        g.memory = 6; // above the play cost 3
        g.players[0].hand = vec!["EX12-053".into()];
        // Deck top→down: MACH_ONLY (offset 0), ME_ONLY (offset 1), vanilla (offset 2).
        g.players[0].deck = vec!["T-VAN".into(), "T-ME".into(), "T-MACH".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        let mut hand = c.players[0].hand.clone();
        hand.sort_by(|a, b| a.number().cmp(b.number()));
        assert_eq!(hand, vec!["T-MACH".to_string(), "T-ME".to_string()]);
        assert_eq!(c.players[0].deck, vec!["T-VAN".to_string()]);
    }

    // A dual-trait ([Machine]+[ME]) card is dropped from group A (disjoint groups) — with only it
    // and vanillas revealed, exactly 1 card is added (as the [ME] pick).
    #[test]
    fn on_play_overlap_card_counted_once() {
        let reg = Registry::new(vec![&CARD, &BOTH, &VANILLA]);
        let mut g = base_game();
        g.memory = 6;
        g.players[0].hand = vec!["EX12-053".into()];
        g.players[0].deck = vec!["T-VAN".into(), "T-VAN".into(), "T-BOTH".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0]), Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-BOTH".to_string()]);
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // Inherited ＜Blocker＞ is granted to the host while buried; not without the source.
    #[test]
    fn inherited_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &CARR]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX12-053", "T-CARR"]));
        g.players[0].battle.push(inst(2, &["T-CARR"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "inherited grant"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "no source, no grant"
        );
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
