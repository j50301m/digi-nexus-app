//! EX7-007 Vorvomon（ヴォーボモン） — Red Digimon, Lv.3, DP 1000, play cost 3, Rookie, Virus, [Rock Dragon].
//! Digivolve: Red/Black Lv.2: Cost 0 (§4-24 dual-colour = TWO single-colour OR lines).
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Rock Dragon], [Earth Dragon],
//!     [Machine Dragon] or [Sky Dragon] trait and 1 [Hina Kurihara] among them to the hand. Return the
//!     rest to the bottom of the deck.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A:
//!   Q3828 — "add as many as possible": each of the two adds is FORCED up to its available maximum
//!           (you cannot decline an available add). Modeled with a per-criterion `RevealGroup` where
//!           `min == max == available(≤1)`.

use crate::card_query::catalog::ex7_007 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex7_007::GROUP_DRAGON_TRAIT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex7_007::GROUP_HINA_KURIHARA;

use crate::decision::prompt::catalog::ex7_007::REVEAL_ADD;

/// A [Rock Dragon]/[Earth Dragon]/[Machine Dragon]/[Sky Dragon] trait card (group A).
fn dragon_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex7_007::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex7_007::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::ex7_007::TRAIT_EXACT_3.matches(&d)
        || crate::card_query::catalog::ex7_007::TRAIT_EXACT_4.matches(&d)
}

/// A [Hina Kurihara] card (group B) — a bare-bracket reference is an EXACT card-name match (§2-3-1-2).
fn hina_kurihara(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last Vec element; `o < look <= len` keeps the index in range.
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let group = |accept: fn(&RevealedCard) -> bool, heading: &HeadingRef| -> RevealGroup {
                let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, accept);
                // "add as many as possible" → each criterion is FORCED to its available maximum (≤1).
                let n = eligible.len().min(1) as u8;
                RevealGroup {
                    label: GroupLabel::Text(heading.clone()),
                    eligible,
                    min: n,
                    max: n,
                }
            };
            // Groups are DISJOINT for the pick machinery. A [Hina Kurihara] never carries a dragon trait, and
            // a dragon-trait card is never named [Hina Kurihara], so the two candidate sets don't overlap.
            let groups = vec![
                group(dragon_trait, &GROUP_DRAGON_TRAIT),
                group(hina_kurihara, &GROUP_HINA_KURIHARA),
            ];
            let to_hand_offsets =
                ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_ADD)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-007",
    name: "ヴォーボモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    // §4-24 dual-colour Red/Black Lv.2 cost 0 = two single-colour OR lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ROCK_DRAGON],
    effect_texts: &[EffectText {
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Rock Dragon], [Earth Dragon], [Machine Dragon] or [Sky Dragon] trait and 1 [Hina Kurihara] among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「岩竜型」/「地竜型」/「機竜型」/「天竜型」を持つカード1枚と「栗原ヒナ」1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「岩龍型」/「地龍型」/「機龍型」/「天龍型」特徵的卡片和1張「栗原陽菜」加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“岩龙型”/“地龙型”/“机龙型”/“天龙型”特征的卡牌和1张“栗原阳菜”加入手牌。剩余的卡牌放回到卡组最下方。",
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
    // [Inherited] [Your Turn] this Digimon gets +2000 DP (role-scoped self grant).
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

    static DRAGON: CardDef = CardDef {
        number: "T-DRAGON",
        name: "Dragmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MACHINE_DRAGON],
        ..CardDef::EMPTY
    };
    static HINA: CardDef = CardDef {
        number: "T-HINA",
        name: "栗原ヒナ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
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

    /// Play Vorvomon from hand onto `deck` (head = bottom, tail = top) and return the committed
    /// board. `script` answers the forced grouped add.
    fn play_on(deck: &[&str], script: &[Answer]) -> Game {
        let reg = Registry::new(vec![&CARD, &DRAGON, &HINA, &VANILLA]);
        let mut g = base_game();
        g.memory = 5; // above the play cost 3, so the turn does not hand over mid-effect
        g.players[0].hand = vec!["EX7-007".into()];
        g.players[0].deck = deck.iter().map(|c| c.to_string()).map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, script);
        e.committed().clone()
    }

    // [On Play]: reveals top 3 (dragon, Hina, vanilla) and FORCE-adds the dragon + the Hina to the
    // hand (both criteria forced to their available maximum), rest to deck bottom.
    #[test]
    fn on_play_adds_one_dragon_and_one_hina() {
        // Deck top→down: dragon (offset 0, the very top), Hina (offset 1), vanilla (offset 2).
        let c = play_on(
            &["T-VAN", "T-HINA", "T-DRAGON"],
            &[Answer::Indices(vec![0, 1])],
        );
        let mut hand = c.players[0].hand.clone();
        hand.sort_by(|a, b| a.number().cmp(b.number()));
        assert_eq!(hand, vec!["T-DRAGON".to_string(), "T-HINA".to_string()]);
        assert_eq!(
            c.players[0].deck,
            vec!["T-VAN".to_string()],
            "the rest went to the bottom of the deck"
        );
    }

    // Only a dragon among the top 3 (no Hina) → the dragon add is forced, the Hina group is empty.
    #[test]
    fn on_play_adds_only_the_available_criterion() {
        let c = play_on(
            &["T-VAN", "T-VAN", "T-DRAGON"],
            &[Answer::Indices(vec![0]), Answer::Indices(vec![0, 1])],
        );
        assert_eq!(c.players[0].hand, vec!["T-DRAGON".to_string()]);
        assert_eq!(c.players[0].deck.len(), 2, "the two vanillas went back");
    }

    // Inherited [Your Turn] +2000 DP fires when Vorvomon sits UNDER another Digimon on your turn.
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
        // EX7-007 as a digivolution card under Hostmon (top).
        g.players[0].battle.push(inst(1, &["EX7-007", "T-HOST"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Dp(2000)),
            "inherited [Your Turn] +2000 DP applies on your turn"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
