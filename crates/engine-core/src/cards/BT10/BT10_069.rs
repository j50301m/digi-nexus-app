//! BT10-069 DarkKnightmon (X Antibody)（ダークナイトモンX抗体） — Black/Purple Digimon, Lv.6, DP 12000, play cost 13, Mega,
//! Virus, [Dark Knight]/[X-Antibody].
//! Digivolve: from a Black OR a Purple Lv.5: cost 5.  [Special Digivolution Condition] [Digivolve] 4
//! from [DarkKnightmon].
//! Effect: [When Digivolving] Return 1 black or purple Digimon card other than [DarkKnightmon (X
//!         Antibody)] from your trash to your hand. Then, if [DarkKnightmon] or [X Antibody] is in
//!         this Digimon's digivolution cards, delete 1 Tamer, and unsuspend this Digimon.
//!         [On Deletion] You may play 1 [DarkKnightmon] from your trash without paying its play cost.
//! Inherited: (none)
//! Security: (none)
//!
//! Boxes:
//!
//! - effect[0] `[When Digivolving]`: (1) return 1 black/purple Digimon (≠ this card) from trash to
//!   hand (mandatory if any). (2) "Then, if [DarkKnightmon] OR [X Antibody] in this Digimon's
//!   digivolution cards" — "[X Antibody]" is a §2-3-1-2 exact NAME reference (Q1827/Q1834: a card
//!   carrying the [X Antibody] TRAIT does NOT count; BT9-109, the Option named [X Antibody], does):
//!   delete 1 Tamer (Q1992: MANDATORY if ANY exists, either side — you can't
//!   decline even if only you have one) AND unsuspend this Digimon (Q1991: ALWAYS when the condition
//!   holds, even if no Tamer to delete).
//!
//! - effect[1] `[On Deletion]`: optionally play 1 [DarkKnightmon] from your trash for free (gated).

use crate::card_query::catalog::bt10_069 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_069::DELETE_TAMER_PICK;
use crate::decision::prompt::catalog::bt10_069::PLAY_DK_GATE;
use crate::decision::prompt::catalog::bt10_069::RETURN_PICK;

/// A black or purple Digimon card that is NOT [DarkKnightmon (X Antibody)] itself.
fn black_or_purple_digimon_not_self(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Black)
            || d.printed_colors().contains(&Color::Purple))
        && !query::NAME_EXACT_1.matches(&d)
}

/// Is [DarkKnightmon] OR [X Antibody] in `me`'s digivolution cards (below the top)?
///
/// "[X Antibody]" is a §2-3-1-2 exact NAME reference — Q1827/Q1834 answer this exact idiom with
/// "having a card with [X Antibody] in its traits doesn't count", so only a card actually named
/// [X Antibody] (BT9-109, which carries no such trait) matches.
/// BOTH brackets are bare, so BOTH are §2-3-1-2 exact names — Q1827 answers this
/// idiom as "a card whose name IS EITHER [DarkKnightmon] OR [X Antibody]", one ruling covering the
/// pair. A "DarkKnightmon (X Antibody)"-shaped card satisfies neither.
fn dk_or_x_antibody_under(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::bt10_069::PRINTED_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::bt10_069::NAME_EXACT_2)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = Vec::new();
    // (1) Return 1 black/purple Digimon (≠ self) from trash to hand (mandatory if any).
    let return_cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(black_or_purple_digimon_not_self)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !return_cands.is_empty() {
        let opts: Vec<CardId> = return_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
            && let Some((idx, _)) = return_cands.get(j).cloned()
        {
            ops.push(Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![idx],
            });
        }
    }
    if ops.is_empty() {
        delete_after_return(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            delete_after_return(ctx, me)
        }))
    }
}

fn delete_after_return(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops = Vec::new();
    // (2) "Then, if [DarkKnightmon] or [X Antibody] is in this Digimon's digivolution cards":
    if dk_or_x_antibody_under(ctx, me.clone()) {
        // Delete 1 Tamer — Q1992: MANDATORY if any exists, EITHER side (you can't decline). Build the
        // candidate set of all battle-area Tamer instances (both players).
        let tamers: Vec<Iid> = (0..2usize)
            .flat_map(|__seat| {
                ctx.game.battle(__seat).filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                })
            })
            .map(|i| i.iid())
            .collect();
        if !tamers.is_empty()
            && let Some(t) = ctx
                .pick_from_iids_prompt(tamers, 1, 1, &DELETE_TAMER_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::Delete { iid: t });
        }
        // Unsuspend this Digimon — Q1991: ALWAYS (even when there was no Tamer to delete).
        ops.push(Op::Unsuspend { iid: me });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[On Deletion]`: optionally play 1 [DarkKnightmon] from your trash for free (gated yes/no then the
/// shared play-from-zone pick).
fn on_deletion_play_dk(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        |d| d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d),
        &PLAY_DK_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT10-069",
    name: "ダークナイトモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 4 from [DarkKnightmon].
        DigivolveReq {
            cost: 4,
            name_exact: Some("ダークナイトモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_KNIGHT, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [DarkKnightmon] from your trash without paying its play cost.",
                "【消滅時】自分のトラッシュから、「ダークナイトモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張「黑暗騎士獸」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张“黑暗骑士兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Return 1 black or purple Digimon card other than [DarkKnightmon (X Antibody)] from your trash to your hand. Then, if [DarkKnightmon] or [X Antibody] is in this Digimon's digivolution cards, delete 1 Tamer, and unsuspend this Digimon.",
                "【進化時】自分のトラッシュから、「ダークナイトモンX抗体」以外の黒か紫のデジモンカード1枚を手札に戻す。その後、このデジモンの進化元に、「ダークナイトモン」か「X抗体」があるとき、テイマー1体を消滅させ、このデジモンをアクティブにする。",
                "【進化時】從我方廢卡區中，將1張「黑暗騎士獸X抗體」以外的黑色或紫色數碼寶貝卡放回手牌。之後，此數碼寶貝的進化元中，有「黑暗騎士獸」或「X抗體」時，消滅1隻馴獸師，此數碼寶貝置為活動狀態。",
                "【进化时】从我方的废弃区中，将1张“黑暗骑士兽X抗体”以外的黑色或紫色数码宝贝卡牌放回到手牌中。此后，当此数码宝贝的进化源中存在“黑暗骑士兽”或“X抗体”时，消灭1张驯兽师，将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_dk(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DK_SRC: CardDef = CardDef {
        number: "T-DK",
        name: "ダークナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static PURPLE_D: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static MY_TAMER: CardDef = CardDef {
        number: "T-MTAM",
        name: "MyTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain Black Lv.5 digivolve source: matches neither bracket on its own.
    static BLACK5: CardDef = CardDef {
        number: "T-BLK5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // BT9-109's shape: an Option NAMED [X Antibody] with no [X-Antibody] trait (Q1827).
    static XAB_OPTION: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // The inverse fixture: the [X-Antibody] TRAIT under a name matching NEITHER bracket.
    static XTRAIT5: CardDef = CardDef {
        number: "T-XT5",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving] via the special [DarkKnightmon] line: return a purple Digimon from trash,
    // then (condition met — [DarkKnightmon] is in the digivolution cards) delete a Tamer + unsuspend.
    #[test]
    fn when_digivolving_returns_deletes_tamer_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &DK_SRC, &PURPLE_D, &MY_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        // Source = a SUSPENDED [DarkKnightmon] (so [DarkKnightmon] is in the digivolution cards after
        // the digivolve, and we can observe the unsuspend).
        g.players[0].battle.push(inst(1, &["T-DK"], true));
        g.players[0].trash = vec!["T-PUR".into()]; // a purple Digimon to return
        g.players[0].hand = vec!["BT10-069".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // A Tamer to delete (the opponent's, here p1).
        g.players[1].battle.push(inst(10, &["T-MTAM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        e.game().players[0]
                            .hand
                            .iter()
                            .any(|card| card.number() == &PURPLE_D.number.to_string()),
                        "return before Tamer question"
                    );
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PUR"),
            "the purple Digimon returned to hand"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Tamer was deleted"
        );
        let dk = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            dk.stack_top().map(String::as_str),
            Some("BT10-069"),
            "digivolved"
        );
        assert!(!dk.suspended, "this Digimon was unsuspended (Q1991)");
    }

    // Q1991: condition met but NO Tamer anywhere → still unsuspends.
    #[test]
    fn unsuspends_even_without_a_tamer() {
        let reg = Registry::new(vec![&CARD, &DK_SRC, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-DK"], true)); // suspended [DarkKnightmon] source
        g.players[0].hand = vec!["BT10-069".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let dk = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            !dk.suspended,
            "Q1991: unsuspends even with no Tamer to delete"
        );
    }

    // §2-3-1-2 / Q1827: a card NAMED [X Antibody] among the digivolution cards satisfies the bracket.
    #[test]
    fn named_x_antibody_under_deletes_tamer_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &BLACK5, &XAB_OPTION, &MY_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 30;
        // bottom→top: the [X Antibody] Option, then a plain Black Lv.5 as the (suspended) active top.
        g.players[0]
            .battle
            .push(inst(1, &["T-XAB", "T-BLK5"], true));
        g.players[0].hand = vec!["BT10-069".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-MTAM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "a card NAMED [X Antibody] under the top → the Tamer was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "and this Digimon unsuspended (Q1991)"
        );
    }

    // Q1827/Q1834: a source carrying only the [X-Antibody] TRAIT does NOT satisfy "[X Antibody] is in
    // this Digimon's digivolution cards" → no Tamer delete, no unsuspend.
    #[test]
    fn x_antibody_trait_only_under_skips_tamer_delete_and_unsuspend() {
        let reg = Registry::new(vec![&CARD, &XTRAIT5, &PURPLE_D, &MY_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 30;
        // A SUSPENDED source whose only claim is the [X-Antibody] TRAIT (name "Traitmon").
        g.players[0].battle.push(inst(1, &["T-XT5"], true));
        g.players[0].trash = vec!["T-PUR".into()]; // the mandatory return half stays available
        g.players[0].hand = vec!["BT10-069".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-MTAM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The return half proves the [When Digivolving] body ran — otherwise the two absences below
        // would be vacuous.
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PUR"),
            "the unconditional return half still fired"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the [X-Antibody] TRAIT is not the NAME [X Antibody] → the Tamer survives"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "and no unsuspend"
        );
    }

    // Own-name half: "[DarkKnightmon]" is printed BARE, so it too is a §2-3-1-2 EXACT
    // name. A buried copy of THIS card is named "DarkKnightmon (X Antibody)" — it CONTAINS
    // [DarkKnightmon] without being named it, and its [X-Antibody] trait is not the name
    // [X Antibody] (Q1827). The legacy `name_contains` read wrongly accepted it.
    #[test]
    fn buried_lookalike_name_skips_tamer_delete_and_unsuspend() {
        let reg = Registry::new(vec![&CARD, &BLACK5, &PURPLE_D, &MY_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 30;
        // A copy of this very card sits UNDER the suspended Lv.5 source.
        g.players[0]
            .battle
            .push(inst(1, &["BT10-069", "T-BLK5"], true));
        g.players[0].trash = vec!["T-PUR".into()];
        g.players[0].hand = vec!["BT10-069".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-MTAM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the run drained");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PUR"),
            "the unconditional return half still fired — the body really ran"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "a buried \"DarkKnightmon (X Antibody)\" is named neither bracket → the Tamer survives"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "and no unsuspend"
        );
    }

    static KILLER: CardDef = CardDef {
        number: "T-KILL69",
        name: "Killmon69",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static PLAIN_DK: CardDef = CardDef {
        number: "T-PDK",
        name: "ダークナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    // [On Deletion]: opt in, play the plain [DarkKnightmon] from trash without paying its cost.
    #[test]
    fn on_deletion_plays_darkknightmon_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN_DK, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — they attack
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -3; // 3 memory on p1's side, legal to attack
        g.next_iid = 30;
        // BT10-069 alone on the field, suspended so p1 can declare it as a target.
        g.players[0].battle.push(inst(1, &["BT10-069"], true));
        g.players[0].trash = vec!["T-PDK".into()];
        g.players[1].battle.push(inst(20, &["T-KILL69"], false));
        let mut e = Engine::new(g, &reg);
        // p1 attacks the suspended DarkKnightmon (X Antibody); it loses (12000 < 20000) and is
        // deleted → its [On Deletion] fires for p0 (the gate yes/no, then the trash pick).
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Digimon(1),
        });
        let before = crate::memory_from(e.committed(), 0);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-PDK"),
            "the plain DarkKnightmon left the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PDK")),
            "the plain DarkKnightmon was played to the battle area"
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before,
            "played without paying its cost — memory unchanged by the play"
        );
    }
}
