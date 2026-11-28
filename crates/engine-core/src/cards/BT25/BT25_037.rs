//! BT25-037 Pegasusmon（ペガスモン） — Digimon / Yellow·Blue / Lv.4 / DP 6000 / play 6 / Armor Form / Free /
//!   [Holy Beast]/[Iliad]/[TS].
//! Digivolve: Yellow Lv.3: Cost 3 | Black Lv.3: Cost 3 (the official page prints the top-left line
//!   as Yellow·Black — the dump's `digivolve_requirements` and the Q&A header agree — so the §4-24
//!   two single-colour OR lines are yellow/BLACK, not the card's own yellow/blue face colours).
//! [Special Digivolution Condition] [Digivolve] [Patamon]/Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   ＜Armor Purge＞
//!   [On Play] [When Digivolving] Add your top security card to the hand. Then, you may place
//!     1 [Angel], [Archangel], [Three Great Angels] or [Iliad] trait Digimon card or 1 [TS] trait
//!     Tamer card from your hand as the top or bottom security card.
//! [Inherited] / [Security]: (none)
//! (ja) ≪アーマー解除≫【登場時】【進化時】自分のセキュリティを上から1枚手札に加える。その後、自分の
//!   手札から、特徴「天使型」/「大天使型」/「三大天使」/「イリアス」を持つデジモンカードか特徴「TS」を
//!   持つテイマーカード1枚をセキュリティの上か下に置ける。
//! Q&A: Q6304 — the effect activates with 0 security cards; the add is skipped and the place
//!   still happens.
//!
//! - ＜Armor Purge＞ = `Property::ArmorPurge` (§16-19, printed icon — the prevent is engine-fixed).
//! - Special lines: bare `[Patamon]` = an EXACT-name line (`name_exact`, §2-3-1-2) at cost 2, OR
//!   a colour-free Lv.3 w/[TS] line at cost 2.
//! - `[On Play]/[When Digivolving]`: a two-step effect. Step 1 is the mandatory top-security
//!   → hand (skipped at 0 security, Q6304); the continuation is the optional placement (gate →
//!   mandatory pick → top/bottom mode → `Op::PlaceHandCardOnSecurityTopFacedown`) whose candidates
//!   are the hand AS IT THEN STANDS (§15-8-3-7) — the just-added security card is an ordinary
//!   candidate at its real index.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_037::MODE_BOTTOM_SECURITY;
use crate::decision::prompt::catalog::bt25_037::MODE_TOP_SECURITY;
use crate::decision::prompt::catalog::bt25_037::PLACE_PICK;
use crate::decision::prompt::catalog::bt25_037::PLACE_WHERE;

/// "1 [Angel], [Archangel], [Three Great Angels] or [Iliad] trait Digimon card or 1 [TS] trait
/// Tamer card".
fn placeable(d: LiveCard<'_>) -> bool {
    (d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt25_037::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt25_037::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt25_037::TRAIT_EXACT_3.matches(&d)
            || crate::card_query::catalog::bt25_037::TRAIT_EXACT_4.matches(&d)))
        || (d.printed_card_type() == CardType::Tamer
            && crate::card_query::catalog::bt25_037::TRAIT_EXACT_5.matches(&d))
}

/// `[On Play]/[When Digivolving]`: mandatory top-security → hand, then the optional hand → top or
/// bottom security placement.
fn add_then_place(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Step 1 — mandatory; skipped with 0 security (Q6304: the rest still runs).
    let Some(top) = ctx.game.security_len(p).checked_sub(1) else {
        return then_place_from_hand(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![top],
        }],
        |ctx, _applied| then_place_from_hand(ctx),
    ))
}

/// "Then, you may place 1 [Angel]/[Archangel]/[Three Great Angels]/[Iliad] Digimon card or 1 [TS]
/// Tamer card from your hand on the top or the bottom of your security stack." — the candidates are
/// the hand as it stands after the add (§15-8-3-7), so the security card step 1 moved is an ordinary
/// hand candidate at its real index.
fn then_place_from_hand(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(placeable))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(index) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?
        .first()
        .and_then(|&pos| cands.get(pos).map(|(i, _)| *i))
    else {
        return Ok(Outcome::Nothing);
    };
    let bottom =
        ctx.pick_mode_prompt(&[&MODE_TOP_SECURITY, &MODE_BOTTOM_SECURITY], &PLACE_WHERE)? == 1;
    Ok(Outcome::Sequence(vec![
        Op::PlaceHandCardOnSecurityTopFacedown {
            player: p,
            index,
            bottom,
            face_up: false,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-037",
    name: "ペガスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // Printed top-left line: Yellow·Black Lv.3 cost 3 = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Patamon] (exact name) OR Lv.3 w/[TS]: Cost 2.
        DigivolveReq {
            name_exact: Some("パタモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Add your top security card to the hand. Then, you may place 1 [Angel], [Archangel], [Three Great Angels] or [Iliad] trait Digimon card or 1 [TS] trait Tamer card from your hand as the top or bottom security card.",
            "【登場時】【進化時】自分のセキュリティを上から1枚手札に加える。その後、自分の手札から、特徴「天使型」/「大天使型」/「三大天使」/「イリアス」を持つデジモンカードか特徴「TS」を持つテイマーカード1枚をセキュリティの上か下に置ける。",
            "【登場時】【進化時】從我方安全區最上面將1張卡片加入手牌。之後，從我方手牌中，可將1張擁有「天使型」/「大天使型」/「三大天使」/「伊利亞斯」特徵的數碼寶貝卡或擁有「TS」特徵的馴獸師卡放置在安全區的上面或下面。",
            "【登场时】【进化时】将我方安防区最上方的1张卡牌加入手牌。此后，可以从我方的手牌中，将1张拥有“天使型”/“大天使型”/“三大天使”/“伊利亚斯”特征的数码宝贝卡牌或拥有“TS”特征的驯兽师卡牌置于安防区最上方或最下方。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| add_then_place(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| add_then_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL4: CardDef = CardDef {
        number: "T-ANGEL4",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    // A [TS] Tamer — the Tamer arm of the placement predicate.
    static TS_TAMER: CardDef = CardDef {
        number: "T-TSTAMER",
        name: "Tstamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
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

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::ArmorPurge));
        assert_eq!(CARD.digivolve.len(), 4);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "two-colour printed line = two single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("パタモン") && r.cost == 2),
            "the bare [Patamon] special line"
        );
    }

    // C-2 prediction: the JUST-ADDED top security card is itself a placement candidate — add it to
    // the hand, then place it back as the BOTTOM security card.
    #[test]
    fn just_added_security_card_can_be_placed_back() {
        let reg = Registry::new(vec![&CARD, &ANGEL4, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-037".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-ANGEL4".into()),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(PLACE_PICK.text().clone())
        );
        match e.decision().expect("pick").kind.selection_kind().clone() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    vec!["T-ANGEL4".to_string()],
                    "the just-added [Angel] card (predicted in hand) is the only candidate"
                );
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle); // bottom
        let c = e.committed();
        assert_eq!(c.memory, 8 - 6, "play cost 6 paid");
        assert!(
            c.players[0].hand.is_empty(),
            "the added card was placed back"
        );
        assert_eq!(c.players[0].security.len(), 2);
        let bottom = c.players[0].security.first().expect("bottom");
        assert_eq!(
            bottom.card, "T-ANGEL4",
            "placed as the BOTTOM security card"
        );
        assert!(!bottom.faceup, "placed face down (§3-1-3-5)");
    }

    // Q6304: with 0 security cards the add is skipped, the place still happens (a [TS] Tamer
    // from the hand, to the TOP).
    #[test]
    fn zero_security_still_offers_the_place() {
        let reg = Registry::new(vec![&CARD, &TS_TAMER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-037".into(), "T-TSTAMER".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle); // top
        let c = e.committed();
        assert!(c.players[0].hand.is_empty());
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the [TS] Tamer was placed (Q6304)"
        );
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-TSTAMER")
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Pegasusmon also adds top security to
    // hand, then places a qualifying hand card as bottom security.
    #[test]
    fn when_digivolving_adds_and_places_security() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &ANGEL4, &FILL]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["T-SRC3".to_string()]));
        g.players[0].hand = vec!["BT25-037".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-ANGEL4".into()),
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Bool(true),
                Answer::Indices(vec![0]),
                Answer::Number(1),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the added card was placed back"
        );
        assert_eq!(c.players[0].security.len(), 2);
        let bottom = c.players[0].security.first().expect("bottom");
        assert_eq!(
            bottom.card, "T-ANGEL4",
            "placed as the BOTTOM security card"
        );
    }

    // Declined place: only the mandatory add happens; a non-matching hand card is no candidate.
    #[test]
    fn declined_place_only_adds() {
        let reg = Registry::new(vec![&CARD, &ANGEL4, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-037".into(), "T-ANGEL4".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-ANGEL4".to_string(), "T-FILL".to_string()],
            "the security top joined the hand; nothing was placed"
        );
        assert!(c.players[0].security.is_empty());
    }
}
