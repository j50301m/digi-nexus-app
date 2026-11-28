//! EX5-042 Merukimon（メルクリモン） — Digimon / Green / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Shaman]·[Olympos XII].
//! Digivolve: Green Lv.5: Cost 4.
//! [Effect]
//!   ＜Fortitude＞ (When this Digimon with digivolution cards is deleted, play this card without
//!     paying the cost.)
//!   [On Play][When Digivolving] Reveal the top card of your deck. If that card is a level 5 or lower
//!     Digimon card with ＜Fortitude＞, play it without paying the cost. Add the rest to the hand.
//!   [Your Turn] All your Digimon with ＜Fortitude＞ and no digivolution cards gain ＜Rush＞.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

/// The revealed-play filter: a Digimon card that is level ≤ 5 (printed, or reveal-scoped "also
/// treated as" — folded by `RevealedCard::is_level_at_most`) AND printed ＜Fortitude＞.
fn fortitude_le5_digimon(d: &RevealedCard) -> bool {
    d.is_digimon_card() && d.is_level_at_most(5) && d.properties().contains(&Property::Fortitude)
}

/// The board-grant recipient predicate: a field Digimon with printed ＜Fortitude＞ and no
/// digivolution cards (its stack is just its top card). Static fields only (no recursion).
fn fortitude_no_dvc(d: &FieldCard<'_>, inst: CardInstanceRead<'_>) -> bool {
    d.is_digimon() && d.has_keyword(Property::Fortitude) && inst.digivolution_len() == 0
}
/// `[On Play]`/`[When Digivolving]`: reveal the top card — play it free if it's a Lv.5-or-lower
/// ＜Fortitude＞ Digimon, else add it to the hand.
fn reveal_top_play_or_hand(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        1,
        RevealRemainder::Hand,
        |ctx, batch| {
            let Some(offset) =
                revealed_offsets_where(&ctx.revealed(&batch.clone()), fortitude_le5_digimon)
                    .first()
                    .copied()
            else {
                return Ok(finish_reveal(ctx, batch));
            };
            Ok(Outcome::then_sequence(
                vec![Op::PlayRevealedCard {
                    batch: batch.clone(),
                    offset,
                    trigger_on_play: true,
                    enters_suspended: false,
                }],
                move |ctx, _| Ok(finish_reveal(ctx, batch)),
            ))
        },
    ))
}

fn finish_reveal(ctx: &Ctx, batch: RevealBatch) -> Outcome {
    let offsets = ctx
        .revealed(&batch.clone())
        .iter()
        .map(|card| card.offset)
        .collect::<Vec<_>>();
    let mut ops = Vec::new();
    if !offsets.is_empty() {
        ops.push(Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets,
        });
    }
    ops.push(Op::ReturnRevealed {
        batch,
        to_top_offsets: vec![],
    });
    Outcome::Sequence(ops)
}

pub static CARD: CardDef = CardDef {
    number: "EX5-042",
    name: "メルクリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::SHAMAN, crate::TypeTrait::OLYMPOS_XII],
    properties: &[Property::Fortitude],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Reveal the top card of your deck. If that card is a level 5 or lower Digimon card with ＜Fortitude＞, play it without paying the cost. Add the rest to the hand.",
            "【登場時】【進化時】自分のデッキの上から1枚オープンする。そのカードが≪不屈≫を持つLv.5以下のデジモンカードなら、コストを支払わずに登場させる。残りは手札に加える。",
            "【登場時】【進化時】從我方卡組最上面翻開1張卡片。若該張卡片是持有《不屈》Lv.5以下的數碼寶貝卡，不需耗費消耗值即可登場。其餘卡片加入手牌。",
            "【登场时】【进化时】翻开我方卡组最上方的1张卡牌。若该卡牌为拥有《不屈》效果且等级不高于Lv.5的数码宝贝卡牌，则不支付费用登场该卡牌。剩余的卡牌加入手牌。",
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
                run: |ctx| reveal_top_play_or_hand(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_top_play_or_hand(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourInstanceMatching(fortitude_no_dvc),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Rush)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A base to digivolve Merukimon onto.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lv.5 Digimon with ＜Fortitude＞ — the qualifying revealed card (played free).
    static FORT5: CardDef = CardDef {
        number: "T-FORT5",
        name: "Fort5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        properties: &[Property::Fortitude],
        ..CardDef::EMPTY
    };
    // A Lv.6 Digimon with ＜Fortitude＞ — does NOT qualify (level > 5) → added to hand.
    static FORT6: CardDef = CardDef {
        number: "T-FORT6",
        name: "Fort6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        properties: &[Property::Fortitude],
        ..CardDef::EMPTY
    };
    // A Lv.4 Digimon WITHOUT ＜Fortitude＞ — does NOT qualify → added to hand.
    static PLAIN4: CardDef = CardDef {
        number: "T-PLAIN4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn reveal_finishes_its_batch_for_empty_hand_and_play_routes() {
        let reg = Registry::new(vec![&CARD, &FORT5, &PLAIN4]);
        for top in [None, Some(PLAIN4.number), Some(FORT5.number)] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 15;
            g.next_iid = 40;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = top
                .into_iter()
                .map(str::to_string)
                .map(Into::into)
                .collect();
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::Idle
            );
            let saved = serde_json::to_value(e.committed()).unwrap();
            assert_eq!(saved["owned_reveals"], serde_json::json!([]), "{top:?}");
            assert_eq!(
                e.committed().players[0].hand.len(),
                usize::from(top == Some(PLAIN4.number))
            );
            assert_eq!(
                e.committed().players[0].battle.len(),
                1 + usize::from(top == Some(FORT5.number))
            );
        }
    }

    // [On Play]: a qualifying Lv.5 ＜Fortitude＞ top card is PLAYED free (to the field), not added to
    // hand. Revert-proof: without the `play_offsets: [0]` branch it would be added to hand instead.
    #[test]
    fn reveal_qualifying_fortitude_digimon_is_played_free() {
        let reg = Registry::new(vec![&CARD, &FORT5, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 15;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-042".into()];
        // Deck top (last element) = the qualifying FORT5.
        g.players[0].deck = vec!["T-BASE".into(), "T-BASE".into(), "T-FORT5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|s| s == "T-FORT5")),
            "the qualifying ＜Fortitude＞ Digimon was played to the field for free"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FORT5".to_string()),
            "it was not added to the hand"
        );
    }

    // [When Digivolving] (effect index 1): the same reveal-1 body off a real Green Lv.5
    // digivolution — the qualifying Lv.5 ＜Fortitude＞ top card is played free.
    #[test]
    fn when_digivolving_plays_qualifying_fortitude_free() {
        let reg = Registry::new(vec![&CARD, &BASE, &FORT5, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX5-042".into()];
        // tail = top: the §8-1-3 digivolve draw takes T-PLAIN4, leaving T-FORT5 as the revealed top.
        g.players[0].deck = vec!["T-PLAIN4".into(), "T-FORT5".into(), "T-PLAIN4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FORT5")),
            "the revealed Lv.5 ＜Fortitude＞ Digimon was played free"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FORT5".to_string()),
            "…not added to the hand"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 4,
            "only the Green Lv.5 digivolution cost 4 was paid"
        );
    }

    // [On Play]: a NON-qualifying top card (Lv.6, or no ＜Fortitude＞) is added to the hand instead.
    #[test]
    fn reveal_non_qualifying_card_goes_to_hand() {
        let reg = Registry::new(vec![&CARD, &FORT6, &PLAIN4, &BASE]);
        for (top, label) in [
            ("T-FORT6", "Lv.6 ＜Fortitude＞"),
            ("T-PLAIN4", "Lv.4 no ＜Fortitude＞"),
        ] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 15;
            g.next_iid = 40;
            g.players[0].hand = vec!["EX5-042".into()];
            g.players[0].deck = vec!["T-BASE".into(), "T-BASE".into(), top.into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = e.answer_choice(Answer::Bool(false));
            }
            let c = e.committed();
            assert!(
                c.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == &top.to_string()),
                "{label} top card added to hand"
            );
            assert!(
                !c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|s| s == top)),
                "{label} was NOT played to the field"
            );
        }
    }

    // [Your Turn] board grant: a friendly ＜Fortitude＞ Digimon with NO digivolution cards gains
    // ＜Rush＞; one WITH digivolution cards does not; and the grant is off on the opponent's turn.
    #[test]
    fn fortitude_no_dvc_digimon_gain_rush_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &FORT5, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-042"])); // Merukimon (source), no dvc → also gains Rush
        g.players[0].battle.push(inst(2, &["T-FORT5"])); // ＜Fortitude＞, no dvc → Rush
        g.players[0].battle.push(inst(3, &["T-BASE", "T-FORT5"])); // ＜Fortitude＞ but HAS a dvc → no Rush
        g.players[0].battle.push(inst(4, &["T-BASE"])); // no ＜Fortitude＞ → no Rush
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Rush),
            "＜Fortitude＞ + no dvc gains ＜Rush＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "Merukimon itself (no dvc) gains ＜Rush＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Rush),
            "a ＜Fortitude＞ Digimon WITH dvc does not"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 4, Property::Rush),
            "a non-＜Fortitude＞ Digimon does not"
        );
        // [Your Turn] only.
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Rush),
            "[Your Turn] grant off on opponent's turn"
        );
    }

    // An aura that grants every friendly Digimon ＜Fortitude＞ (§16 "has" — a keyword the
    // board gave, which the printed icon list cannot see).
    static FORTITUDE_AURA: CardDef = CardDef {
        number: "T-AURA-F",
        name: "Fortitude Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Keyword(Property::Fortitude)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "your Digimon with ＜Fortitude＞" is the possession question (持つ) — a
    // Digimon GRANTED ＜Fortitude＞ by another effect qualifies and gains ＜Rush＞. (The printed-icon
    // read answered "no icon" and withheld it.)
    #[test]
    fn a_digimon_with_fortitude_only_by_grant_gains_rush() {
        let reg = Registry::new(vec![&CARD, &BASE, &FORTITUDE_AURA]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-042"]));
        g.players[0].battle.push(inst(4, &["T-BASE"])); // no printed ＜Fortitude＞
        g.players[0].battle.push(inst(5, &["T-AURA-F"]));
        assert!(
            crate::has_keyword(&g, &reg, 4, Property::Rush),
            "the Digimon HAS ＜Fortitude＞ NOW (granted) ⇒ ＜Rush＞"
        );
    }
}
