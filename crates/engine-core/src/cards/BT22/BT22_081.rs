//! BT22-081 Eater Eve（イーター・イヴ） — Digimon / White / DP 7000 / play 6 / Eater / [CS]/[Eater].
//! Digivolve: [Yuuko Kamishiro]: Cost 3 (a Tamer-source special digivolution condition).
//! [Effect]
//!   ＜Raid＞
//!   [On Play][When Digivolving] Until your opponent's turn ends, 1 of their Digimon can't suspend.
//!     Then, if this Digimon has no digivolution cards, you may place 1 [Yuuko Kamishiro] from your
//!     hand or trash as this Digimon's bottom digivolution card.
//!   [All Turns] When this Digimon would leave the battle area, you may play 1 [Yuuko Kamishiro] from
//!     its digivolution cards without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4948, Q6693, Q6694, Q6695, Q6696, Q6697.

use crate::card_query::catalog::bt22_081 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_081::CANT_SUSPEND_PICK;

use crate::decision::prompt::catalog::bt22_081::LEAVE_GATE;
use crate::decision::prompt::catalog::bt22_081::LEAVE_PICK;
use crate::decision::prompt::catalog::bt22_081::PLACE_PICK;

/// The "then, if this Digimon has no digivolution cards, you may place 1 [Yuuko] from hand/trash as the
/// bottom digivolution card" clause. Appends its place op to `ops` (nothing if a digivolution card
/// exists, no [Yuuko] anywhere, or the player declines).
fn append_place_yuuko(ctx: &Ctx, me: Iid, ops: &mut Vec<Op>) -> Result<(), NeedDecision> {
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

/// `[On Play][When Digivolving]`: 1 opp Digimon can't suspend until their turn ends; then (only on a
/// hard play — no digivolution cards) optionally place a [Yuuko Kamishiro] under this card.
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &CANT_SUSPEND_PICK)?
    {
        ops.push(Op::Restrict {
            iid: target,
            restriction: Restriction::Suspend,
            duration: until_their_turn_end(ctx),
        });
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Sequence(ops));
    };
    let place = move |ctx: &Ctx| {
        let mut ops = Vec::new();
        append_place_yuuko(ctx, me, &mut ops)?;
        Ok(ops_or_nothing(ops))
    };
    if ops.is_empty() {
        place(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| place(ctx)))
    }
}

/// `[All Turns]` `When::WouldLeaveSelf`: optionally play 1 [Yuuko Kamishiro] from this card's own
/// digivolution cards for free, as a Tamer.
fn would_leave_play_yuuko(ctx: &ActivationCtx) -> RunResult {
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
    number: "BT22-081",
    name: "イーター・イヴ",
    card_type: CardType::Digimon,
    form: Form::Eater,
    colors: &[Color::White],
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        name_exact: Some("神代悠子"),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CS],
    properties: &[Property::Raid],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Until your opponent's turn ends, 1 of their Digimon can't suspend. Then, if this Digimon has no digivolution cards, you may place 1 [Yuuko Kamishiro] from your hand or trash as this Digimon's bottom digivolution card.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体はレストできない。その後、このデジモンが進化元を持たないなら、自分の手札/トラッシュから、「神代悠子」1枚をこのデジモンの進化元の下に置ける。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝無法休息。之後，若此數碼寶貝未持有進化元，從我方手牌/廢卡區中，可將1張「神代悠子」放置在此數碼寶貝的進化元下面。",
                "【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝无法转换为休息状态。此后，若此数码宝贝没有进化源，则可以从我方的手牌/废弃区中，将1张“神代悠子”置于此数码宝贝的进化源最下方。",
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
                "[All Turns] When this Digimon would leave the battle area, you may play 1 [Yuuko Kamishiro] from its digivolution cards without paying the cost.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、「神代悠子」1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，1張「神代悠子」不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张“神代悠子”。",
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
                run: |ctx| would_leave_play_yuuko(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YUUKO: CardDef = CardDef {
        number: "T-YUUKO",
        name: "神代悠子",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_line_names_yuuko_tamer_source() {
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].name_exact, Some("神代悠子"));
        assert_eq!(CARD.digivolve[0].cost, 3);
    }

    #[test]
    fn has_raid_keyword() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT22-081"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Raid));
    }

    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // above the play cost of 6
        g.next_iid = 40;
        g
    }

    // [On Play] (no digivolution cards): restrict an opponent Digimon from suspending AND place a
    // hand [Yuuko] as the bottom digivolution card.
    #[test]
    fn on_play_restricts_and_places_yuuko() {
        let reg = Registry::new(vec![&CARD, &YUUKO, &OPP, &BIG]);
        let mut g = base();
        g.players[0].hand = vec!["BT22-081".into(), "T-YUUKO".into()];
        g.players[1].battle.push(inst(5, &["T-OPP"])); // the sole opp Digimon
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
        assert!(
            crate::collect_modifiers(e.game(), &reg, 5)
                .contains(&Modifier::Restrict(Restriction::Suspend))
        );
        e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        let eve = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT22-081"))
            .expect("Eater Eve is on the field");
        assert_eq!(
            eve.stack_bottom().map(String::as_str),
            Some("T-YUUKO"),
            "the hand [Yuuko] became the BOTTOM digivolution card"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 5)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "the chosen opponent Digimon can't suspend"
        );
    }

    // [When Digivolving] off the [Yuuko Kamishiro] Tamer source: the restrict still lands, and the
    // "no digivolution cards" clause is skipped (the Tamer source became one).
    #[test]
    fn when_digivolving_from_yuuko_restricts_only() {
        let reg = Registry::new(vec![&CARD, &YUUKO, &OPP, &BIG]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-YUUKO"])); // the Tamer digivolve source
        g.players[0].hand = vec!["BT22-081".into(), "T-YUUKO".into()];
        g.players[0].deck = vec!["T-OPP".into()]; // §8-1-3 bonus draw (Q6694)
        g.players[1].battle.push(inst(5, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        // Only ONE answer: a second [Yuuko] sits in hand, so an offered place gate would consume
        // another — its absence is what proves the clause was skipped.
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
        let eve = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance");
        assert_eq!(
            eve.stack(),
            vec!["T-YUUKO".to_string(), "BT22-081".to_string()]
        );
        assert!(
            crate::collect_modifiers(c, &reg, 5)
                .contains(&Modifier::Restrict(Restriction::Suspend))
        );
        assert_eq!(c.memory, 7, "the [Yuuko Kamishiro] line cost 3");
    }

    // [All Turns] When this Digimon would leave the battle area: play the [Yuuko] out of its own
    // digivolution cards for free, as a Tamer.
    #[test]
    fn would_leave_plays_yuuko_from_digivolution() {
        let reg = Registry::new(vec![&CARD, &YUUKO, &OPP, &BIG]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-YUUKO", "BT22-081"])); // Yuuko under Eve
        let mut defender = inst(6, &["T-BIG"]);
        defender.suspended = true; // §11-2: only a suspended Digimon may be attacked
        g.players[1].battle.push(defender);
        let mut e = Engine::new(g, &reg);
        // Eve (7000) loses to the 12000 defender, so it leaves the battle area.
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(6),
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1), "Eve left");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-YUUKO")),
            "the under-Tamer [Yuuko] was played for free"
        );
    }
}
