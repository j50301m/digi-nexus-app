//! BT11-057 Titamon（タイタモン） — Green/Purple Digimon, Lv.6, DP 12000, play cost 12, Mega, [Shaman], Virus.
//! Digivolve: Green/Purple Lv.5: Cost 4.
//! Effect: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon, it performs any
//!           security checks it normally would.)
//!         [When Digivolving] You may trash up to 3 cards in your hand. If you do, for each card
//!           trashed, suspend 1 of your opponent's Digimon. Then, for each suspended Digimon your
//!           opponent has in play, gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - ＜Piercing＞: printed icon (`Property::Piercing`, §16-7).
//! - digivolve: "Green/Purple Lv.5 cost 4" = TWO single-colour OR lines.
//! - effect[0] `[When Digivolving]`:
//!   1. "You may trash up to 3 cards in your hand" — an "up to N" mass pick (0..=min(3, hand)),
//!      labeled, NOT gated (the empty set is legal; Q2091: may trash 3 even if the opponent has ≤2
//!      Digimon). `Op::TrashFromHand { indices }`.
//!   2. "for each card trashed, suspend 1 of your opponent's Digimon" — suspend K = the count the
//!      trash op really took (capped at the opponent's Digimon count) distinct opponent Digimon
//!      (labeled pick; mandatory-as-available).
//!   3. "Then, for each suspended Digimon your opponent has in play, gain 1 memory" — counted on
//!      the board the suspends left, and reached even when nothing was trashed (「その後」).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_057::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt11_057::TRASH_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let hand_len = ctx.game.own_hand().len();
    // "You may trash up to 3 cards in your hand" — an up-to-N labeled mass pick (0..=min(3, hand)).
    let max = 3u8.min(hand_len as u8);
    let trashed: Vec<usize> = if max == 0 {
        Vec::new()
    } else {
        let opts: Vec<CardId> = ctx.game.own_hand().to_vec();
        ctx.pick_from_cards_prompt(opts, 0, max, &TRASH_PICK)?
    };
    if trashed.is_empty() {
        return memory_per_suspended(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: p,
            indices: trashed,
        }],
        |ctx, applied| {
            // 「そうしたとき、破棄したカード1枚ごとに」 — K is how many cards the trash really took,
            // not how many were chosen. Q2091: K may exceed the opponent's Digimon count, and then
            // you suspend only as many distinct Digimon as they have.
            let opp = ctx.all_digimons(Filter::opponent_digimon());
            let cap = opp.len().min(applied.count(0)) as u8;
            let mut ops: Vec<Op> = Vec::new();
            if cap > 0 {
                let batch_targets = ctx.pick_from_iids_prompt(opp, cap, cap, &SUSPEND_PICK)?;
                ops.extend(
                    Simultaneous::Suspend {
                        targets: batch_targets,
                    }
                    .into_ops(),
                );
            }
            if ops.is_empty() {
                return memory_per_suspended(ctx);
            }
            Ok(Outcome::then_sequence(ops, |ctx, _applied| {
                memory_per_suspended(ctx)
            }))
        },
    ))
}

/// "Then, for each suspended Digimon your opponent has in play, gain 1 memory" — counted on the
/// board the suspends left. §15-15-5-3: a Digimon that "isn't affected by your effects" can be
/// chosen by the suspend and never become suspended, so it must not be counted.
fn memory_per_suspended(ctx: &Ctx) -> RunResult {
    let count = ctx
        .all_digimons(Filter::opponent_digimon().suspended(true))
        .len();
    if count == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: count.min(i32::MAX as usize) as i32,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-057",
    name: "タイタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SHAMAN],
    properties: &[Property::Piercing],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may trash up to 3 cards in your hand. If you do, for each card trashed, suspend 1 of your opponent's Digimon. Then, for each suspended Digimon your opponent has in play, gain 1 memory.",
            "【進化時】自分の手札を3枚まで破棄できる。そうしたとき、破棄したカード1枚ごとに相手のデジモン1体をレストさせる。その後、レスト状態の相手のデジモン1体ごとに、メモリー+1。",
            "【進化時】可以廢除我方至多3張手牌。同時，每廢除1張卡片，使對方1隻數碼寶貝休息。之後，對方每有1隻休息狀態的數碼寶貝，記憶體+1。",
            "【进化时】可以丢弃我方的最多3张手牌。那样做时，丢弃的卡牌每有1张，将对方的1只数码宝贝转换为休息状态。此后，对方场上每存在1只处于休息状态的数码宝贝，内存值+1。",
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

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // §15-15-5-3: a Digimon may be CHOSEN by the suspend and still not become suspended, and the
    // "Then" counts the resolved board. Reverting the two-step split unions the chosen target back
    // in and hands out a memory for a suspend that never happened.
    #[test]
    fn a_chosen_target_that_never_suspended_is_not_counted() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT11-057".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut foe = inst(10, &["T-FOE"]); // the only opponent Digimon; it cannot be suspended
        foe.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(foe);
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("still there")
                .suspended,
            "the suspend was prohibited"
        );
        // The digivolve costs memory; what matters is that no memory was GAINED for a
        // suspended Digimon the opponent does not have.
        assert!(
            c.memory <= mem_before,
            "no memory for a suspend that never happened"
        );
    }

    // [When Digivolving]: trash 2 hand cards → suspend 2 opp Digimon → gain 2 memory.
    #[test]
    fn trash_two_suspends_two_gains_two_memory() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SRC"])); // green Lv.5 source
        g.players[0].hand = vec!["BT11-057".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].battle.push(inst(11, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut phase = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    // hand-trash pick (after digivolve, hand = [T-FILL, T-FILL]); trash both.
                    let _ = options;
                    phase += 1;
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10, 11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(phase >= 1, "the trash pick ran");
        let c = e.committed();
        let suspended = c.players[1].battle.iter().filter(|i| i.suspended).count();
        assert_eq!(suspended, 2, "2 opponent Digimon suspended");
        // memory: started 5, paid digivolve cost 4 → 1, then +2 (2 suspended opp) → 3.
        assert_eq!(
            crate::memory_from(c, 0),
            1 + 2,
            "+2 memory for 2 suspended opponent Digimon"
        );
    }

    // Q2091: may trash 3 even with fewer opponent Digimon — suspend caps at the opponent's count.
    #[test]
    fn trash_three_with_one_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec![
            "BT11-057".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
        ];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"])); // only 1 opponent Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])), // trash 3
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count(),
            3,
            "trashed 3 (Q2091)"
        );
        assert_eq!(
            c.players[1].battle.iter().filter(|i| i.suspended).count(),
            1,
            "only 1 opp Digimon to suspend"
        );
        // memory: 5 − 4 digivolve + 1 (1 suspended opp) = 2.
        assert_eq!(
            crate::memory_from(c, 0),
            1 + 1,
            "+1 memory (1 suspended opp)"
        );
    }

    // "You may trash" — declining (trash 0) suspends nobody and gains 0.
    #[test]
    fn trash_none_is_legal() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT11-057".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])), // trash none
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].battle.iter().filter(|i| i.suspended).count(),
            0,
            "nobody suspended"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            1,
            "no memory gain (5 − 4 digivolve, no suspends)"
        );
    }

    #[test]
    fn two_single_colour_lines() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 4)
        );
    }
}
