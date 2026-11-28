//! EX7-047 Eldradimon（エルドラディモン） — Black Digimon, Lv.6, DP 12000, play cost 12, Mega, Data, [Mutant]/[NSp].
//! Digivolve: Black Lv.5: Cost 4.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[NSp] trait: Cost 3.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] Reveal the top 4 cards of your deck. You may play up to 7 play cost's
//!     total worth of [NSp] trait Digimon cards among them without paying the costs. Return the rest to
//!     the bottom of the deck.
//!   [End of Your Turn] [Once Per Turn] 2 of your Digimon may DNA digivolve into an [NSp] trait Digimon
//!     card in the hand.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_047::DNA_GATE;
use crate::decision::prompt::catalog::ex7_047::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::ex7_047::PLAY_PICK;

/// A [NSp] trait Digimon card (the reveal-play candidate predicate).
fn is_nsp_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && crate::card_query::catalog::ex7_047::TRAIT_EXACT_1.matches(&d)
}

/// A DNA-capable [NSp] Digimon card (the DNA-into hand target predicate).
fn is_dna_nsp(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && !d.dna().is_empty()
        && crate::card_query::catalog::ex7_047::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: reveal 4, optionally play [NSp] Digimon cards among them whose
/// total play-cost ≤7 for free, rest to deck bottom.
fn reveal_play_nsp(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        route_reveal,
    ))
}

fn route_reveal(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let look = reveal.len();
    // "up to 7 total worth" — a 0..=N pick re-validated against the ≤7 SUM (the count-only primitive
    // enforces only count; an over-cap answer re-asks under the replay model).
    let chosen_offsets: Vec<DeckOffset> = loop {
        let picked = ctx.for_play(
            ctx.controller,
            CardZone::Deck,
            pick_cards_from_revealed_where(
                ctx,
                &reveal,
                // Ruling 57 (1): a card with NO play cost cannot be an ADDEND of a play-cost total
                // (Q856 / the isomorphic Q2807 level sum), so it is not a candidate at all.
                |r| is_nsp_digimon(r) && r.play_cost().exists(),
                0,
                look as u8,
                &PLAY_PICK,
            ),
        )?;
        // `Option`-summed: a cost-less member invalidates the subset instead of costing 0.
        let sum: CardNumber<i32> = picked
            .iter()
            .filter_map(|&o| revealed_at(&reveal, o))
            .map(|r| r.play_cost())
            .sum();
        if sum.matches(|s| s <= 7) {
            break picked;
        }
        // sum > 7: loop → re-ask (the rejected answer was consumed by the `?` above).
    };
    let mut ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
        sources: chosen_offsets
            .into_iter()
            .map(|offset| PlaySource::Revealed {
                batch: batch.clone(),
                offset,
            })
            .collect(),
        trigger_on_play: true,
        enters_suspended: false,
        then_grant: None,
    }
    .into_ops();
    ops.push(Op::ReturnRevealed {
        batch,
        to_top_offsets: vec![],
    });
    Ok(Outcome::Sequence(ops))
}

/// `[End of Your Turn][Once Per Turn]`: 2 of your Digimon MAY DNA digivolve into an [NSp] Digimon card
/// in the hand. Both materials are your Digimon (Eldradimon may itself be a material — the text says
/// "2 of your Digimon", no self-exclusion).
fn end_of_turn_dna(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let yours = ctx.all_digimons(Filter::your_digimon());
    if yours.len() < 2 {
        return Ok(Outcome::Nothing); // need 2 materials
    }
    // DNA-capable [NSp] Digimon cards in hand.
    let dna_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| is_dna_nsp(&d)))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if dna_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        // The engine re-validates the pair against the card's DnaReq.
        let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: dna_cands,
            },
            DnaSourceSlots::pool(yours),
            None,
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DnaDigivolve {
            hand_idx,
            sources,
            then: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-047",
    name: "エルドラディモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[NSp] trait: Cost 3 (trait-slot convention).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT, crate::TypeTrait::NSP],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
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
                "[On Play] [When Digivolving] Reveal the top 4 cards of your deck. You may play up to 7 play cost's total worth of [NSp] trait Digimon cards among them without paying the costs. Return the rest to the bottom of the deck.",
                "【登場時】【進化時】自分のデッキの上から4枚オープンする。その中の特徴に「NSp」を持つデジモンカードを登場コスト合計7まで、コストを支払わずに登場できる。残りはデッキの下に戻す。",
                "【登場時】【進化時】從我方卡組最上面翻開4張卡片。其中擁有「NSp」特徵的數碼寶貝卡合計在登場消耗值7以內不需耗費消耗值即可登場。其餘卡片放回卡組下面。",
                "【登场时】【进化时】翻开我方卡组最上方的4张卡牌。可以不支付费用，登场其中拥有“NSp”特征且登场费用合计最多为7的数码宝贝卡牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 2 of your Digimon may DNA digivolve into an [NSp] trait Digimon card in the hand.",
                "【自分のターン終了時】[ターンに1回]自分のデジモン2体で手札の特徴に「NSp」を持つデジモンカードにジョグレス進化できる。",
                "【我方回合結束時】［每回合1次］使用我方2隻數碼寶貝可以合體進化成手牌中擁有「NSp」特徵的數碼寶貝卡。",
                "【我方的回合结束时】[每回合1次]可以将我方的2只数码宝贝合步进化成手牌中拥有“NSp”特征的数码宝贝卡牌。",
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
                run: |ctx| reveal_play_nsp(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_play_nsp(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_dna(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NSP3: CardDef = CardDef {
        number: "T-NSP3",
        name: "Nsp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    static NSP5: CardDef = CardDef {
        number: "T-NSP5",
        name: "Nsp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // DNA fixtures: two Lv.4 sources → a Lv.5 [NSp] DNA hand card.
    static SRC_A: CardDef = CardDef {
        number: "T-SA",
        name: "SrcAmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SRC_B: CardDef = CardDef {
        number: "T-SB",
        name: "SrcBmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DNA_NSP: CardDef = CardDef {
        number: "T-DNANSP",
        name: "DnaNspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::NSP],
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A plain black Lv.5 digivolve base — NOT [NSp], so only the printed line fits and the engine
    // never has to ask which cost to pay.
    static BLACK5: CardDef = CardDef {
        number: "T-B5",
        name: "Blackfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &NSP3, &NSP5, &PLAIN, &SRC_A, &SRC_B, &DNA_NSP, &BLACK5,
        ])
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

    // [On Play]: reveal 4 (two [NSp] Digimon costing 3 and 5, plus fillers). Picking BOTH is 8, over
    // the 7 budget, so the effect asks again; picking just the Lv.3 is accepted and it comes out free.
    #[test]
    fn reveal_plays_nsp_within_budget_and_rejects_over_budget() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 10; // play cost 12
        // The deck's TAIL is its top: these four are the reveal.
        g.players[0].deck = vec![
            "T-PLN".into(),
            "T-PLN".into(),
            "T-NSP5".into(),
            "T-NSP3".into(),
        ];
        g.players[0].hand = vec!["EX7-047".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0, 1]), // 3 + 5 = 8 > 7 → re-asked
                Answer::Indices(vec![0]),    // just the Lv.3
                Answer::Indices(vec![0, 1, 2]),
            ],
        );
        let c = e.committed();
        let tops: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert!(
            tops.contains(&"T-NSP3"),
            "the in-budget [NSp] card was played, got {tops:?}"
        );
        assert!(
            !tops.contains(&"T-NSP5"),
            "the over-budget one was not, got {tops:?}"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-NSP5".to_string()),
            "the rest went back to the deck"
        );
        assert_eq!(
            c.memory,
            10 - 12,
            "only Eldradimon's own play cost was paid"
        );
    }

    // The same body on the [When Digivolving] side (the plain black Lv.5 line, cost 4).
    #[test]
    fn when_digivolving_plays_nsp_from_reveal() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        // The tail is drawn by §8-1-3 first, so the reveal starts one card deeper.
        g.players[0].deck = vec![
            "T-PLN".into(),
            "T-PLN".into(),
            "T-PLN".into(),
            "T-NSP3".into(),
            "T-PLN".into(),
        ];
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].hand = vec!["EX7-047".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0]), Answer::Indices(vec![0, 1, 2])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-NSP3".to_string()]),
            "the revealed [NSp] card was played for free"
        );
        assert_eq!(c.memory, 9 - 4, "the black Lv.5 line");
    }

    // Picking nothing from the reveal is allowed (a 0..=N mass pick): everything goes back.
    #[test]
    fn reveal_picking_none_plays_nothing() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].deck = vec![
            "T-PLN".into(),
            "T-PLN".into(),
            "T-NSP5".into(),
            "T-NSP3".into(),
        ];
        g.players[0].hand = vec!["EX7-047".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![]), Answer::Indices(vec![0, 1, 2, 3])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle.len(),
            1,
            "only Eldradimon is on the field"
        );
        assert_eq!(c.players[0].deck.len(), 4, "all four went back");
    }

    // [End of Your Turn][OPT]: 2 of your Digimon DNA digivolve into the [NSp] DNA card in your hand.
    #[test]
    fn end_of_turn_two_digimon_dna_into_nsp() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 0; // Pass hands memory over, opening the end-of-turn window
        g.players[0].battle.push(inst(1, &["EX7-047"]));
        g.players[0].battle.push(inst(2, &["T-SA"])); // black Lv.4 — the DnaReq's left
        g.players[0].battle.push(inst(3, &["T-SB"])); // blue Lv.4 — its right
        g.players[0].hand = vec!["T-DNANSP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1, 2,
            ]))))],
        );
        let c = e.committed();
        let result = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-DNANSP"))
            .expect("the DNA result is on the field");
        assert_eq!(
            result.stack(),
            ["T-SB", "T-SA", "T-DNANSP"],
            "both sources are stacked underneath, §8-2-2-2 left source on top"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Eldradimon was not a material"
        );
    }

    // No DNA-capable [NSp] card in hand → the box never asks (a plain Digimon is not a candidate).
    #[test]
    fn end_of_turn_skips_non_nsp_hand_card() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX7-047"]));
        g.players[0].battle.push(inst(2, &["T-SA"]));
        g.players[0].battle.push(inst(3, &["T-SB"]));
        g.players[0].hand = vec!["T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[]);
        let c = e.committed();
        assert_eq!(c.players[0].battle.len(), 3, "nothing merged");
        assert_eq!(c.players[0].hand, vec!["T-PLN".to_string()]);
    }
}
