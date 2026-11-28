//! EX8-018 Gomamon（ゴマモン） — Digimon / Blue / Lv.3 / DP 1000 / play cost 3 / Rookie / Vaccine / [Sea Beast]/[DS].
//! Digivolve: Blue Lv.2: Cost 0.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[DS] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [DS] trait and 1 card with the
//!     [Sea Beast] or [Plesiosaur] trait among them to the hand. Return the rest to the bottom of the
//!     deck.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] If you have 7 or fewer cards in your hand, ＜Draw 1＞.
//! [Security] (none)
//!

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex8_018::GROUP_DS_TRAIT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex8_018::GROUP_SEA_BEAST_OR_PLESIOSAUR;

use crate::decision::prompt::catalog::ex8_018::REVEAL_ADD;

/// A card with the [DS] trait.
fn ds_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex8_018::TRAIT_EXACT_1.matches(&d)
}

/// A card with the [Sea Beast] or [Plesiosaur] trait.
fn sea_beast_or_plesiosaur(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex8_018::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::ex8_018::TRAIT_EXACT_3.matches(&d)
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
            let a = group(ds_trait, &GROUP_DS_TRAIT);
            let b = group(sea_beast_or_plesiosaur, &GROUP_SEA_BEAST_OR_PLESIOSAUR);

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

/// Inherited `[When Attacking][Once Per Turn]`: if ≤7 hand cards, ＜Draw 1＞ (mandatory).
fn inherited_attack_draw(ctx: &Ctx) -> RunResult {
    let hand_ok = ctx.game.hand_len(ctx.controller) <= 7;
    if !hand_ok {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-018",
    name: "ゴマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SEA_BEAST, crate::TypeTrait::DS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【アタック時】[ターンに1回]自分の手札が7枚以下なら、≪1ドロー≫。",
                "【攻擊時】［每回合1次］若我方手牌在7張卡片以下，《1抽》。",
                "【攻击时】[每回合1次]若我方持有的手牌不多于7张，则《抽1张卡》。",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [DS] trait and 1 card with the [Sea Beast] or [Plesiosaur] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「DS」を持つカード1枚と特徴に「海獣型」/「首長竜型」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「DS」特徵的卡片和1張擁有「海獸型」/「蛇頸龍型」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“DS”特征的卡牌和1张拥有“海兽型”/“长颈龙型”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| on_play_reveal_add(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [DS]-only card (not [Sea Beast]/[Plesiosaur]).
    static DS_ONLY: CardDef = CardDef {
        number: "T-DS",
        name: "Dsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AQUATIC, crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A [Sea Beast]-trait card WITHOUT [DS] (only group B eligible).
    static SEABEAST: CardDef = CardDef {
        number: "T-SB",
        name: "Seabeastmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SEA_BEAST],
        ..CardDef::EMPTY
    };
    // A vanilla with neither trait (never added).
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
    // A blue Lv.4 carrier for the inherited box.
    static B4: CardDef = CardDef {
        number: "T-B4",
        name: "Bluefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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

    // [On Play]: reveals a [DS]-only, a [Sea Beast], and a vanilla → force-adds the first two.
    #[test]
    fn on_play_adds_ds_and_sea_beast() {
        let reg = Registry::new(vec![&CARD, &DS_ONLY, &SEABEAST, &VANILLA]);
        let mut g = base_game();
        // Deck top→down: vanilla (offset2), SEABEAST (offset1), DS_ONLY (offset0, very top).
        g.players[0].deck = vec!["T-VAN".into(), "T-SB".into(), "T-DS".into()];
        let answers = [Answer::Indices(vec![0, 1])]; // DS_ONLY (A) + SEABEAST (B)
        let top: Vec<_> = g.players[0]
            .deck
            .iter()
            .rev()
            .map(|c| c.number().clone())
            .collect();
        let game = play_reveal_fixture(g, &reg, CARD.number, answers.to_vec());
        let hand = &game.players[0]
            .hand
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        let trash = &game.players[0]
            .trash
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        assert!(
            hand.len() == 2 && hand.contains(&top[0]) && hand.contains(&top[1]),
            "hand={hand:?}, trash={trash:?}"
        );
    }

    // Box coverage: the same `[On Play]` (effect[0]) driven through `Engine` — both
    // siblings build a `Ctx` by hand, so the box never executed inside a run.
    #[test]
    fn on_play_through_engine_adds_ds_and_sea_beast() {
        let reg = Registry::new(vec![&CARD, &DS_ONLY, &SEABEAST, &VANILLA]);
        let mut g = base_game();
        g.memory = 6; // play cost 3 → 3 left, so the turn does not pass mid-effect
        g.players[0].hand = vec!["EX8-018".into()];
        // Deck bottom→top: vanilla, SEABEAST (offset 1), DS_ONLY (offset 0 = the very top).
        g.players[0].deck = vec!["T-VAN".into(), "T-SB".into(), "T-DS".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DS".to_string())
                && c.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == &"T-SB".to_string()),
            "both forced adds reached the hand: {:?}",
            c.players[0].hand
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-VAN".to_string()],
            "the unpicked card went to the BOTTOM of the deck"
        );
    }

    // Only a [DS] card revealed (no [Sea Beast]/[Plesiosaur]) → group B is empty, only 1 added.
    #[test]
    fn on_play_adds_only_available_group() {
        let reg = Registry::new(vec![&CARD, &DS_ONLY, &VANILLA]);
        let mut g = base_game();
        g.players[0].deck = vec!["T-VAN".into(), "T-VAN".into(), "T-DS".into()];
        let answers = [Answer::Indices(vec![0])];
        let top: Vec<_> = g.players[0]
            .deck
            .iter()
            .rev()
            .map(|c| c.number().clone())
            .collect();
        let game = play_reveal_fixture(g, &reg, CARD.number, answers.to_vec());
        let hand = &game.players[0]
            .hand
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        let trash = &game.players[0]
            .trash
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        assert!(
            hand.len() == 1 && hand.contains(&top[0]),
            "hand={hand:?}, trash={trash:?}"
        );
    }

    // Inherited [When Attacking][OPT]: hand ≤7 → mandatory draw.
    #[test]
    fn inherited_draws_when_hand_small() {
        let reg = Registry::new(vec![&CARD, &B4, &FILL]);
        let mut g = base_game();
        g.turn_count = 2;
        g.players[0].battle = vec![inst(1, &["EX8-018", "T-B4"])];
        g.players[0].hand = vec!["T-FILL".into(); 3];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 4, "drew 1 (3 + 1)");
    }

    // Inherited: 8+ cards → no draw (the OPT is not spent).
    #[test]
    fn inherited_no_draw_with_big_hand() {
        let reg = Registry::new(vec![&CARD, &B4, &FILL]);
        let mut g = base_game();
        g.turn_count = 2;
        g.players[0].battle = vec![inst(1, &["EX8-018", "T-B4"])];
        g.players[0].hand = vec!["T-FILL".into(); 8];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 8, "no draw at 8 cards");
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
