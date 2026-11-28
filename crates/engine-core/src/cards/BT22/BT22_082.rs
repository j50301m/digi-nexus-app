//! BT22-082 Eater Adam（イーター・アダム） — Digimon / White / DP 10000 / play 8 / Eater / [CS]/[Eater].
//! Digivolve: [Arata Sanada]: Cost 4 (a Tamer-source special digivolution condition).
//! [Effect]
//!   ＜Security A. +1＞
//!   [On Play][When Digivolving] Delete 1 of your opponent's play cost 7 or lower Digimon. Then, if
//!     this Digimon has no digivolution cards, you may place 1 [Arata Sanada] from your hand or trash
//!     as this Digimon's bottom digivolution card.
//!   [All Turns] When this Digimon would leave the battle area, you may play 1 [Arata Sanada] from its
//!     digivolution cards without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q4949 — digivolving from a Tamer played this turn still can't attack that turn. Q6698 — a
//!   Tamer-source digivolve does NOT trigger board "when digivolving" observers (F2), but THIS card's
//!   own boxes fire. Q6699 — the bonus draw still happens. Q6700/Q6702 — a Tamer under a Digimon is a
//!   digivolution card and its inherited effects are gained; Q6701 — its [Security] effects are not.

use crate::card_query::catalog::bt22_082 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_082::DELETE_PICK;

use crate::decision::prompt::catalog::bt22_082::LEAVE_GATE;
use crate::decision::prompt::catalog::bt22_082::LEAVE_PICK;
use crate::decision::prompt::catalog::bt22_082::PLACE_PICK;

/// The "then, if this Digimon has no digivolution cards, you may place 1 [Arata Sanada] from hand/trash
/// as the bottom digivolution card" clause. Appends its op to `ops` (nothing when it doesn't apply).
fn append_place_arata(ctx: &Ctx, me: Iid, ops: &mut Vec<Op>) -> Result<(), NeedDecision> {
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(());
    };
    if inst.digivolution_len() > 0 {
        return Ok(()); // "if this Digimon has no digivolution cards"
    }
    let p = ctx.controller;
    let mut cands: Vec<(CardZone, usize, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx
            .registry
            .get(c)
            .is_some_and(|d| query::PRINTED_1.matches(&d))
        {
            cands.push((CardZone::Hand, i, c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx
            .registry
            .get(c)
            .is_some_and(|d| query::PRINTED_1.matches(&d))
        {
            cands.push((CardZone::Trash, i, c.clone()));
        }
    }
    if cands.is_empty() {
        return Ok(());
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
    let zones: Vec<CardZone> = cands.iter().map(|(z, _, _)| *z).collect();
    let Some(&pos) = ctx
        .pick_from_cards_zoned_prompt(opts, zones, 0, 1, &PLACE_PICK)?
        .first()
    else {
        return Ok(());
    };
    let Some((zone, idx, _)) = cands.get(pos) else {
        return Ok(());
    };
    match zone {
        CardZone::Hand => ops.push(Op::PlaceHandCardUnderAsDigivolution {
            host: me,
            hand_index: *idx,
            bottom: true,
        }),
        CardZone::Trash => ops.push(Op::PlaceTrashCardsUnder {
            order: PlacementOrder::Choose,
            player: p,
            host: me,
            indices: vec![*idx],
            below_top: false,
        }),
        _ => {}
    }
    Ok(())
}

/// `[On Play][When Digivolving]`: delete 1 opp Digimon with play cost ≤ 7; then (only on a hard play —
/// no digivolution cards) optionally place a [Arata Sanada] under this card.
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(7),
        false,
        &DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid: target });
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Sequence(ops));
    };
    let place = move |ctx: &Ctx| {
        let mut ops = Vec::new();
        append_place_arata(ctx, me, &mut ops)?;
        Ok(ops_or_nothing(ops))
    };
    if ops.is_empty() {
        place(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| place(ctx)))
    }
}

/// `[All Turns]` `When::WouldLeaveSelf`: optionally play 1 [Arata Sanada] from this card's own
/// digivolution cards for free, as a Tamer.
fn would_leave_play_arata(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let accept = |d: LiveCard<'_>| query::PRINTED_1.matches(&d);
    if !any_under_card(ctx, me.clone(), accept) {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LEAVE_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_cards_where_prompt(&me, accept, 1, 1, &LEAVE_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsTamer {
            card,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-082",
    name: "イーター・アダム",
    card_type: CardType::Digimon,
    form: Form::Eater,
    colors: &[Color::White],
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        name_exact: Some("真田アラタ"),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CS],
    properties: &[Property::SecurityAttack(1)],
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's play cost 7 or lower Digimon. Then, if this Digimon has no digivolution cards, you may place 1 [Arata Sanada] from your hand or trash as this Digimon's bottom digivolution card.",
                "【登場時】【進化時】登場コスト7以下の相手のデジモン1体を消滅させる。その後、このデジモンが進化元を持たないなら、自分の手札/トラッシュから、「真田アラタ」1枚をこのデジモンの進化元の下に置ける。",
                "【登場時】【進化時】消滅對方1隻登場消耗值7以下的數碼寶貝。之後，若此數碼寶貝未持有進化元，從我方手牌/廢卡區中，可將1張「真田新」放置在此數碼寶貝的進化元下面。",
                "【登场时】【进化时】消灭对方1只登场费用不高于7的数码宝贝。此后，若此数码宝贝没有进化源，则可以从我方的手牌/废弃区中，将1张“真田新”置于此数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, you may play 1 [Arata Sanada] from its digivolution cards without paying the cost.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、「真田アラタ」1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，1張「真田新」不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张“真田新”。",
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
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_play_arata(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ARATA: CardDef = CardDef {
        number: "T-ARATA",
        name: "真田アラタ",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static OPP7: CardDef = CardDef {
        number: "T-OPP7",
        name: "Opp7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP8: CardDef = CardDef {
        number: "T-OPP8",
        name: "Opp8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    // Driver for the `WouldLeaveSelf` box: an opponent effect-play that deletes the highest-DP
    // Digimon on our side (deterministic, so the script stays about Eater Adam's own questions).
    static OPP_DELETER: CardDef = CardDef {
        number: "T-DELO",
        name: "Oppdeletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let best = ctx
                        .all_digimons(crate::FilterData::opponent_digimon())
                        .into_iter()
                        .max_by_key(|iid| ctx.game.dp(ctx.registry, iid).test_value());
                    Ok(match best {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Delete { iid }])
                        }
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &ARATA, &OPP7, &OPP8, &OPP_DELETER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g.players[0].deck = vec!["T-ARATA".into(); 4]; // §8-1-3 digivolve draw
        g
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_line_names_arata_tamer_source() {
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].name_exact, Some("真田アラタ"));
        assert_eq!(CARD.digivolve[0].cost, 4);
    }

    #[test]
    fn has_security_attack_plus_one() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT22-082"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }

    // [On Play] (a hard play, so no digivolution cards): delete the ≤7-cost opponent — the cost-8 one
    // is not a candidate — and then place a hand [Arata Sanada] as the bottom digivolution card.
    #[test]
    fn on_play_deletes_le7_and_places_arata() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 10; // play cost 8
        g.players[0].hand = vec!["BT22-082".into(), "T-ARATA".into()];
        g.players[1].battle.push(inst(5, &["T-OPP7"])); // cost 7 — a legal target
        g.players[1].battle.push(inst(6, &["T-OPP8"])); // cost 8 — not
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![5])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(PLACE_PICK.text())
        );
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 5));
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 6));
        assert_eq!(e.game().players[1].trash, vec!["T-OPP7".to_string()]);
        e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[1].battle.iter().all(|i| i.iid != 5));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 6),
            "the cost-8 opponent is above the cap"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "BT22-082"))
            .expect("Eater Adam is on the field");
        assert_eq!(
            me.stack(),
            ["T-ARATA", "BT22-082"],
            "the [Arata Sanada] went under as the bottom digivolution card"
        );
        assert!(c.players[0].hand.is_empty());
        assert_eq!(c.memory, 10 - 8);
    }

    // [When Digivolving] off the [Arata Sanada] Tamer line: the delete still happens, but the place
    // clause is gated on "if this Digimon has no digivolution cards" — the Tamer source IS one, so
    // nothing is placed and no question about it is raised.
    #[test]
    fn when_digivolving_deletes_but_does_not_place() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-ARATA"])); // the Tamer source
        g.players[0].hand = vec!["BT22-082".into(), "T-ARATA".into()];
        g.players[1].battle.push(inst(5, &["T-OPP7"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![5])],
        );
        let c = e.committed();
        assert!(c.players[1].battle.is_empty(), "the ≤7-cost opponent died");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec!["T-ARATA".to_string(), "BT22-082".to_string()]),
            "only the Tamer source is underneath — nothing extra was placed"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ARATA".to_string()),
            "the hand copy stayed put"
        );
        assert_eq!(c.memory, 10 - 4, "the [Arata Sanada] Tamer-source line");
    }

    // [All Turns] `WouldLeaveSelf`: when Eater Adam is about to leave, the [Arata Sanada] under it is
    // played as a Tamer for free. It does NOT prevent the leave — Eater Adam still goes.
    #[test]
    fn would_leave_plays_arata_from_digivolution() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the opponent's turn — they play the deleter
        g.memory = -10;
        g.players[0].battle.push(inst(1, &["T-ARATA", "BT22-082"]));
        g.players[1].hand = vec!["T-DELO".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 1, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "the leave was not prevented"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-ARATA".to_string()]),
            "the [Arata Sanada] came out as a Tamer"
        );
    }

    // Declining the gate plays nothing; the [Arata Sanada] goes to the trash with the rest of the stack.
    #[test]
    fn would_leave_declined_plays_nothing() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.push(inst(1, &["T-ARATA", "BT22-082"]));
        g.players[1].hand = vec!["T-DELO".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 1, idx: 0 },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert!(c.players[0].battle.is_empty());
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-ARATA".to_string())
        );
    }
}
