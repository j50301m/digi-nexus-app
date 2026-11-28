//! EX4-008 BlackGrowlmon（ブラックグラウモン） — Digimon / Red·Purple / Lv.4 / DP 5000 / play 5 / Champion / Virus /
//!   [Dark Dragon].
//! Digivolve: Red/Purple Lv.3: Cost 3 (§4-24 dual-colour = two single-colour OR lines).
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/[Guilmon] in name
//!   [When Digivolving] Trash the top 2 cards of both players' decks. Then, you may return 1 [Guilmon]
//!     or 1 card with [Growlmon] or [Gallantmon] in its name from your trash to your hand.
//! [Inherited]
//!   [On Deletion] You may return 1 [Guilmon] or 1 card with [Growlmon] or [Gallantmon] in its name
//!     from your trash to your hand.
//! [Security] (none)
//! Q&A:
//!   Q3442 — the trash-top-2 is MANDATORY for BOTH players (each mills 2 if possible).
//!   Q3443 — the return is a "you may" (may decline even with a valid target); the mill still happens.
//!   Q3444 — the inherited [On Deletion] return is likewise a "you may".
//!
//! - digivolve: printed Red/Purple Lv.3 → two single-colour OR lines; PLUS `[Digivolve] 2 from Lv.3
//!   w/[Guilmon] in name` = `{ level:3, name:"ギルモン" (contains), cost:2 }`.
//! - effect[0] `[When Digivolving]`: mill top 2 of both decks (`Op::TrashTopDeck` ×2) as step 1,
//!   then the optional return (labeled yes/no gate → mandatory pick) over the trash that mill
//!   produced — Q749: a card this effect just trashed IS a legal target.
//! - inherited `[On Deletion]`: the same optional return over the current trash.

use crate::card_query::catalog::ex4_008 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_008::RETURN_PICK;

/// "1 [Guilmon] (exact name) OR a card with [Growlmon] or [Gallantmon] in its name".
fn guilmon_line_card(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d) || query::PRINTED_2.matches(&d) || query::PRINTED_3.matches(&d)
}

/// The optional "you may return 1 … from your trash" clause, over the trash as it stands now.
/// Empty on decline / empty pool.
fn may_return(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let me = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(me)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(guilmon_line_card))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Vec::new());
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let picked = ctx.pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?;
    let Some((idx, _)) = picked.first().and_then(|&pos| cands.get(pos)) else {
        return Ok(Vec::new());
    };
    Ok(vec![Op::MoveToHand {
        player: me,
        zone: CardZone::Trash,
        indices: vec![*idx],
    }])
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    Ok(Outcome::then_sequence(
        vec![
            Op::TrashTopDeck { player: me, n: 2 },
            Op::TrashTopDeck { player: opp, n: 2 },
        ],
        |ctx, _applied| {
            let ops = may_return(ctx)?;
            Ok(if ops.is_empty() {
                Outcome::Nothing
            } else {
                Outcome::Sequence(ops)
            })
        },
    ))
}

fn on_deletion_return(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(may_return(ctx)?))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-008",
    name: "ブラックグラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("ギルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    effect_texts: &[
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
                "[When Digivolving] Trash the top 2 cards of both players' decks. Then, you may return 1 [Guilmon] or 1 card with [Growlmon] or [Gallantmon] in its name from your trash to your hand.",
                "【進化時】お互いのデッキの上から2枚破棄する。その後、自分のトラッシュから、「ギルモン」か名称に「グラウモン」か「デュークモン」を含むカード1枚を手札に戻せる。",
                "【進化時】從雙方卡組最上面廢除2張卡片。之後，從我方廢卡區中，可將1張「基爾獸」或名稱包含「古拉獸」或「紅蓮騎士獸」的卡片放回手牌。",
                "【进化时】丢弃双方卡组最上方的2张卡牌。此后，可以从我方的废弃区中，将1张“基尔兽”，或1张名称中包含“古拉兽”或“公爵兽”的卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may return 1 [Guilmon] or 1 card with [Growlmon] or [Gallantmon] in its name from your trash to your hand.",
                "【消滅時】自分のトラッシュから、「ギルモン」か名称に「グラウモン」か「デュークモン」を含むカード1枚を手札に戻せる。",
                "【消滅時】從我方廢卡區中，可將1張「基爾獸」或名稱包含「古拉獸」或「紅蓮騎士獸」的卡片放回手牌。",
                "【消灭时】可以从我方的废弃区中，将1张“基尔兽”，或1张名称中包含“古拉兽”或“公爵兽”的卡牌放回到手牌中。",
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
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GUILMON: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A Tamer whose [Main] deletes instance 1 — the carrier's [On Deletion] trigger.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Inherited [On Deletion] (effect index 1): the carrier dying returns a [Guilmon] from the trash.
    #[test]
    fn inherited_on_deletion_returns_guilmon() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &FILLER, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-008", "T-FILL"])); // the carrier wearing the box
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        g.players[0].trash = vec!["T-GUIL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier was deleted"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GUIL".to_string()),
            "the [Guilmon] returned from the trash to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-GUIL"),
            "…leaving the trash"
        );
    }

    #[test]
    fn digivolving_mills_both_decks_and_returns_guilmon() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3;
        // A source Guilmon-named Lv.3 to digivolve from (satisfies the special line).
        g.players[0].battle.push(inst(1, &["T-GUIL"]));
        g.players[0].hand = vec!["EX4-008".into()];
        // A Guilmon already in the trash → the return target.
        g.players[0].trash = vec!["T-GUIL".into()];
        // p0 deck must survive the §8-1-3 digivolve draw (1) AND the mill (2).
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        let p1_deck_before = g.players[1].deck.len();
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
                // The digivolve offers cost lines "2" (Guilmon special) / "3" (colour) — pick cost 2.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { options, .. } => {
                    // Return the Guilmon (index of the [Guilmon] in the option list).
                    let pos = options.iter().position(|c| c == "T-GUIL").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // p1's deck is untouched by p0's digivolve draw, so its mill count is a clean check.
        assert_eq!(c.players[1].deck.len(), p1_deck_before - 2, "p1 milled 2");
        assert!(
            c.players[0].hand.iter().any(|card| card == "T-GUIL"),
            "returned a Guilmon from the trash to the hand"
        );
    }

    // §15-1-6 (A−) / Q749 (A): the return pool is the trash the mill produced. A [Guilmon] on top of
    // the deck is not yet a candidate, so with an empty trash nothing is even offered.
    #[test]
    fn the_return_pool_is_the_trash_not_the_deck_about_to_be_milled() {
        let reg = Registry::new(vec![&CARD, &GUILMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].trash = vec![];
        g.players[0].deck = vec!["T-GUIL".into(), "T-GUIL".into()];
        let answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX4-008".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            when_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected the two-step mill-then-return shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [
                crate::OpData::TrashTopDeck { player: 0, n: 2 },
                crate::OpData::TrashTopDeck { player: 1, n: 2 }
            ]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![
                        crate::OpReportData::Took,
                        crate::OpReportData::Took
                    ])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a [Guilmon] still in the deck is not a return candidate"
        );
    }
}
