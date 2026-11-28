//! EX3-062 WarGrowlmon（メガログラウモン） — Purple/Red Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Cyborg], Virus,
//! rarity U.
//! Digivolve: Purple Lv.4, cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve]3 from Lv.4 if name contains [Growlmon]
//!         [When Digivolving] Trash the top 3 cards of both players' decks. Then, if either player has
//!         5 or more cards in their trash, you may play 1 [Guilmon] or [Takato Matsuki] from your hand
//!         or trash without paying the cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: printed Purple Lv.4 cost 4 PLUS the special line `[Digivolve]3 from Lv.4 if name
//!   contains [Growlmon]` (§2-3-1-3 name-CONTAINS `name: Some("グラウモン")`, `level: Some(4)`, cost 3).
//! - effect[0] `[When Digivolving]`: (1) trash the top 3 of BOTH decks (`Op::TrashTopDeck` ×2) as
//!   step 1 of an `Outcome::then_sequence`. (2) the continuation reads the REAL post-mill trash:
//!   "Then, if either player has 5 or more cards in their trash", an OPTIONAL "you may play 1
//!   [Guilmon] or [Takato Matsuki] from your hand or trash without paying the cost". The old count
//!   was `trash.len() + min(3, deck.len())`, which assumed both mills landed. Two things follow from
//!   reading instead: a [Guilmon]/[Takato Matsuki] this same effect milled IS now a play candidate
//!   (the documented limitation is gone), and the play's trash index is the live one. The opt-in goes
//!   through `play_one_card_from_zones_step`, whose yes/no is a SECONDARY question, not a
//!   `Ctx::activation_gate` — a continuation is past the activation decision, and
//!   declining here has never aborted the run: the mill already happened. That helper builds the
//!   candidate set BEFORE asking, so a threshold met with nothing to play asks nothing at all.

use crate::card_query::catalog::ex3_062 as query;
use crate::cards::prelude::*;

fn is_guilmon_or_takato(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_GUILMON.matches(&d) || query::NAME_EXACT_2.matches(&d)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    Ok(Outcome::then_sequence(
        vec![
            Op::TrashTopDeck { player: p, n: 3 },
            Op::TrashTopDeck { player: opp, n: 3 },
        ],
        move |ctx, _applied| {
            // "Then, if either player has 5 or more cards in their trash" — counted on the trash the
            // mill really left (a deck with fewer than 3 cards, or a mill a replacement absorbed,
            // adds fewer than the old `min(3, deck.len())` assumed).
            let trash_len = |idx: usize| ctx.game.trash_len(idx);
            if trash_len(p) < 5 && trash_len(opp) < 5 {
                return Ok(Outcome::Nothing);
            }
            // `_yesno`, not `_gated`: a continuation is past the activation decision, and
            // declining here has never aborted the run — the mill already happened. The helper reads
            // the live post-mill hand+trash for candidates and asks NOTHING when that set is empty,
            // so the yes/no never appears with nothing behind it.
            play_one_card_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], is_guilmon_or_takato)
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-062",
    name: "メガログラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve]3 from Lv.4 if name contains [Growlmon].
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("グラウモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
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
            "[When Digivolving] Trash the top 3 cards of both players' decks. Then, if either player has 5 or more cards in their trash, you may play 1 [Guilmon] or [Takato Matsuki] from your hand or trash without paying the cost.",
            "【進化時】お互いのデッキの上から3枚破棄する。その後、自分か相手のトラッシュが5枚以上なら、自分の手札かトラッシュから、「ギルモン」か「松田啓人」1枚をコストを支払わずに登場できる。",
            "【進化時】從雙方卡組最上面廢除3張卡片。之後，若我方或對方的廢卡區有5張卡片以上，從我方的手牌或廢卡區中，1張「基爾獸」或「松田啓人」不需耗費消耗值即可登場。",
            "【进化时】丢弃双方卡组最上方的3张卡牌。此后，若我方或对方的废弃区中有5张或更多卡牌，可以从我方的手牌或废弃区中，不支付费用登场1张“基尔兽”或“松田启人”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Red-only Lv.4 [Growlmon] → matches ONLY the special "Lv.4 name contains [Growlmon]" line
    // (cost 3), not the Purple Lv.4 line — so the digivolve cost is forced (no line-choice prompt).
    static GROWLMON4: CardDef = CardDef {
        number: "T-GROW",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GUILMON: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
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

    // Special line: digivolve WarGrowlmon onto a [Growlmon] Lv.4 for cost 3 → mill 3 of both decks;
    // with p0's trash reaching 5, play 1 [Guilmon] from hand for free.
    #[test]
    fn special_line_mills_both_and_plays_guilmon() {
        let reg = Registry::new(vec![&CARD, &GROWLMON4, &GUILMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-GROW"])); // a [Growlmon] Lv.4 source
        g.players[0].hand = vec!["EX3-062".into(), "T-GUIL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 6]; // draw 1 + mill 3
        g.players[0].trash = vec!["T-FILL".into(), "T-FILL".into()]; // 2 → post-mill 5
        g.players[1].deck = vec!["T-FILL".into(); 6];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt in to play Guilmon
                DecisionKind::ChooseCards { options, .. } => {
                    let pos = options.iter().position(|c| c == "T-GUIL").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].deck.len() <= 2,
            "own deck: draw 1 + mill 3 (6 → 2)"
        );
        assert_eq!(c.players[1].deck.len(), 3, "opponent deck milled by 3");
        assert!(
            c.players[0].trash.len() >= 5,
            "own trash reached 5+ after the mill"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GUIL")),
            "a [Guilmon] was played from hand"
        );
        // Paid the special [Growlmon] line cost 3; the [Guilmon] play was free.
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 3,
            "paid only the digivolve cost 3"
        );
    }

    // The play candidates come from the trash the mill really left, so a [Guilmon] this
    // same effect milled is a legal target — the limitation the old header documented. The old run
    // built its candidate list from the pre-mill snapshot, where that card was still in the deck, and
    // offered nothing at all.
    #[test]
    fn a_milled_guilmon_is_a_play_candidate() {
        let reg = Registry::new(vec![&CARD, &GROWLMON4, &GUILMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-GROW"]));
        g.players[0].hand = vec!["EX3-062".into()]; // no [Guilmon] in hand — the trash is the source
        // Top of the deck is the tail: the §8-2-3 digivolve draw takes T-FILL, the mill then takes
        // T-GUIL + 2 fillers, so [Guilmon] lands in the trash during this very effect.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-GUIL".into(),
            "T-FILL".into(),
        ];
        g.players[0].trash = vec!["T-FILL".into(), "T-FILL".into()]; // 2 + 3 milled = 5
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GUIL")),
            "the [Guilmon] this effect milled was playable from the trash, board {:?}",
            c.players[0]
                .battle
                .iter()
                .map(|i| i.stack().to_vec())
                .collect::<Vec<_>>()
        );
    }

    // The trash threshold is MET but no [Guilmon]/[Takato Matsuki] is anywhere in hand or trash:
    // an optional "you may play 1 …" with an empty candidate pool asks nothing at all, gate included
    // (decision-UX rule in `crates/engine-core/AGENTS.md`). A yes/no here would be a phantom prompt — the
    // only honest answer is the one the player cannot act on.
    #[test]
    fn five_trash_but_no_candidate_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &GROWLMON4, &GUILMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-GROW"]));
        g.players[0].hand = vec!["EX3-062".into()]; // no [Guilmon] / [Takato Matsuki] in hand
        g.players[0].deck = vec!["T-FILL".into(); 6]; // draw 1 + mill 3, all fillers
        g.players[0].trash = vec!["T-FILL".into(), "T-FILL".into()]; // 2 → post-mill 5 (threshold met)
        g.players[1].deck = vec!["T-FILL".into(); 6];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_play_gate = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if let DecisionKind::YesNo = kind {
                saw_play_gate = true;
            }
            r = match kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_play_gate,
            "5-trash reached but no [Guilmon]/[Takato Matsuki] to play ⇒ no gate offered"
        );
        assert!(
            e.committed().players[0].trash.len() >= 5,
            "the threshold really was met — otherwise the assertion above is vacuous"
        );
    }

    // With no player reaching 5 trash after the mill, the play clause is skipped entirely.
    #[test]
    fn no_five_trash_skips_play() {
        let reg = Registry::new(vec![&CARD, &GROWLMON4, &GUILMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-GROW"]));
        g.players[0].hand = vec!["EX3-062".into(), "T-GUIL".into()];
        // Both decks have only 1 card → mill trashes 1 each; neither trash reaches 5.
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_play_gate = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            if let DecisionKind::YesNo = d.kind {
                saw_play_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(!saw_play_gate, "no 5-trash ⇒ no play gate offered");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GUIL"),
            "Guilmon stayed in hand (not played)"
        );
    }
}
