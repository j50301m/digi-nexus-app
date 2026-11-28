//! BT16-097 Advent of the Ancient Steel Angel（鋼臨の古代天使） — Option / Black/Yellow / play cost 3
//! [Effect]
//!   [Main] You may play 1 [Ankylomon] or [Angemon] from your hand without paying the cost. Then, 2 of
//!     your Digimon may DNA digivolve into a Digimon card in your hand. If this effect DNA digivolved,
//!     ＜Recovery +1 (Deck)＞.
//! [Inherited] (none)
//! [Security] You may play 1 [Armadillomon] or [Patamon] from your hand or trash without paying the
//!   cost. Then, add this card to the hand.
//! Q&A: Q2694 — you CAN use the [Main] to play a Digimon WITHOUT DNA digivolving. Q2695 — you may skip
//!   the play and DNA digivolve using 2 Digimon ALREADY in the battle area.
//!
//! Whole-card ownership. The Adventure-02 DNA-fusion option shape (091/092/097 share the structure;
//! with a local play continuation and an actual DNA result):
//! - `[Main]` (`ActiveAt::Hand`): (1) optional "play 1 [Ankylomon]/[Angemon] free" — a labeled gate
//!   then a pick; the play is step 1 of an `Outcome::then_sequence`. (2) optional "2 of your Digimon
//!   MAY DNA digivolve into a hand card" — runs in the continuation, on the board the play really
//!   left: the played Digimon is an ordinary field source when it entered and absent when a §15-1-3
//!   play lock blocked it, and the played card has already left the hand so no index adjustment is
//!   needed (`dna_cost` still re-validates at apply time — an illegal pair is a no-op, the ST9-08
//!   contract). (3) "if this effect DNA digivolved, ＜Recovery +1 (Deck)＞" — `Op::ToSecurityFromDeck{n:1}`,
//!   queued only when this DNA operation reports a new instance (Q2694: no Recovery if you didn't DNA
//!   digivolve).
//! - `[Security]`: optional free play of 1 [Armadillomon]/[Patamon] from hand/trash, then add this card
//!   to hand.

use crate::card_query::catalog::bt16_097 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_097::SEC_PLAY_GATE;

use crate::decision::prompt::catalog::bt16_097::DNA_SET_PROMPT;

use crate::decision::prompt::catalog::bt16_097::PLAY_GATE;
use crate::decision::prompt::catalog::bt16_097::PLAY_PICK;
/// A Digimon named [Ankylomon] or [Angemon] (exact-name brackets — the [Main] hand free-play candidate).
fn ankylomon_or_angemon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_1.matches(&d) || query::NAME_EXACT_ANGEMON.matches(&d))
}
/// A Digimon named [Armadillomon] or [Patamon] (the security free-play candidate).
fn armadillomon_or_patamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_ARMADILLOMON.matches(&d) || query::NAME_EXACT_PATAMON.matches(&d))
}

/// Play [A]/[B] free, then offer DNA using the resulting field and hand.
///
/// The free play is step 1 of an `Outcome::then_sequence`, so the DNA half reads the board that
/// play really left instead of forecasting the iid it would take. A §15-1-3 play lock (or BT14-017's
/// DP threshold) makes `Op::PlayCardFromZone` report `Failed` and leaves the card in hand; the old
/// forecast still offered that phantom as a DNA source, which could carry the window — and with it
/// the ＜Recovery＞ tail — on a fusion that never had two real sources.
fn play_then_dna(
    ctx: &Ctx,
    play_accept: fn(LiveCard<'_>) -> bool,
    _play_gate: &PromptRef,
    play_pick: &PromptRef,
) -> RunResult {
    let p = ctx.controller;
    // (1) "You may play 1 [A]/[B] from your hand without paying the cost." (labeled gate → pick)
    let play_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(play_accept))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !play_cands.is_empty() {
        let opts: Vec<CardId> = play_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&sel) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, play_pick),
            )?
            .first()
            && let Some(&(hand_idx, _)) = play_cands.get(sel)
        {
            return Ok(Outcome::then_sequence(
                vec![Op::PlayCardFromZone {
                    player: p,
                    zone: Zone::Hand,
                    index: hand_idx,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }],
                |ctx, _applied| dna_then_recovery(ctx),
            ));
        }
    }
    dna_then_recovery(ctx)
}

/// "Then, 2 of your Digimon MAY DNA digivolve into a Digimon card in your hand", plus the per-card
/// tail. Reads the LIVE board: whatever step 1 played is an ordinary field source and its card has
/// already left the hand, so there is no predicted iid and no index to adjust. `dna_cost`
/// re-validates the pair at apply time (ST9-08), so an illegal pair is still a no-op.
fn dna_then_recovery(ctx: &Ctx) -> RunResult {
    let dna_hand: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon && !d.dna().is_empty())
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let source_pool: Vec<DnaSourceCand> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .map(DnaSourceCand::Field)
        .collect();
    // The choice alone does not prove a fusion: Would processing can invalidate its sources.
    if !dna_hand.is_empty()
        && source_pool.len() >= 2
        && let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: dna_hand,
            },
            DnaSourceSlots::PoolMin0(source_pool),
            None,
            &DNA_SET_PROMPT,
        )?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::DnaDigivolve {
                hand_idx,
                sources,
                then: None,
            }],
            |ctx, applied| {
                Ok(if applied.played().is_empty() {
                    Outcome::Nothing
                } else {
                    Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    }])
                })
            },
        ));
    }
    Ok(Outcome::Nothing)
}

fn main_advent(ctx: &Ctx) -> RunResult {
    play_then_dna(ctx, ankylomon_or_angemon, &PLAY_GATE, &PLAY_PICK)
}

fn security_play_add_self(ctx: &ActivationCtx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Outcome::Sequence(play) = play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        armadillomon_or_patamon,
        &SEC_PLAY_GATE,
    )? {
        ops.extend(play);
    }
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-097",
    name: "鋼臨の古代天使",
    card_type: CardType::Option,
    colors: &[Color::Black, Color::Yellow],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may play 1 [Ankylomon] or [Angemon] from your hand without paying the cost. Then, 2 of your Digimon may DNA digivolve into a Digimon card in your hand. If this effect DNA digivolved, ＜Recovery +1 (Deck)＞.",
                "【メイン】自分の手札から、「アンキロモン」/「エンジェモン」1枚をコストを支払わずに登場できる。その後、自分のデジモン2体で手札のデジモンカードにジョグレス進化できる。この効果でジョグレス進化したなら、≪リカバリー+1《デッキ》≫。",
                "【主要】從我方手牌中，1張「戰甲獸」/「天使獸」不需耗費消耗值即可登場。之後，可以將我方2隻數碼寶貝合體進化成手牌中的數碼寶貝卡。若以此效果合體進化，《復活+1《卡組》》。",
                "【主要】可以从我方的手牌中，不支付费用登场1张“甲龙兽”/“天使兽”。此后，可以将我方2只数码宝贝合步进化成手牌中的数码宝贝卡牌。若通过此效果进行了合步进化，则《恢复+1〈卡组〉》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Armadillomon] or [Patamon] from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、「アルマジモン」/「パタモン」1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張「穿山獸」/「巴達獸」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张“犰狳兽”/“巴达兽”。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_advent(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_add_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANKYLOMON: CardDef = CardDef {
        number: "T-ANKY",
        name: "アンキロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ANGEMON: CardDef = CardDef {
        number: "T-ANGE",
        name: "エンジェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A DNA-capable Lv.6 hand card (black Lv.4 + yellow Lv.4) — Shakkoumon-shaped.
    static SHAKKOUMON: CardDef = CardDef {
        number: "T-SHAK",
        name: "シャッコウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static PATAMON: CardDef = CardDef {
        number: "T-PATA",
        name: "パタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YELLOW4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLACK4: CardDef = CardDef {
        number: "T-B4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &ANKYLOMON,
            &ANGEMON,
            &SHAKKOUMON,
            &PATAMON,
            &YELLOW4,
            &BLACK4,
        ])
    }

    // [Main] Q2695: skip the play, DNA digivolve 2 already-in-play Digimon → ＜Recovery +1 (Deck)＞.
    #[test]
    fn main_dna_with_in_play_grants_recovery() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-B4")); // black Lv.4 source
        g.players[0].battle.push(inst(2, "T-Y4")); // yellow Lv.4 source
        g.players[0].hand = vec!["BT16-097".into(), "T-SHAK".into()];
        g.players[0].deck = vec!["T-PATA".into(), "T-PATA".into()]; // a deck to ＜Recovery＞ from
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Q2695: no [Ankylomon]/[Angemon] in hand → the play gate is skipped, so the only
                // YesNo gate is the DNA gate (＜Recovery＞ is automatic) — accept it.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The one DNA window: the hand Shakkoumon target + the two field sources.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-SHAK",
                    &["T-B4", "T-Y4"],
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the play pick
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The DNA-merged Shakkoumon is on the field.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SHAK")),
            "DNA digivolved into Shakkoumon"
        );
        // ＜Recovery +1 (Deck)＞ added 1 card to security.
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1 (Deck)＞ applied"
        );
    }

    // Q2694: play a Digimon WITHOUT DNA digivolving → no ＜Recovery＞.
    #[test]
    fn main_play_without_dna_no_recovery() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        // §4-22: the Black/Yellow Option needs a black AND a yellow field card to be USABLE.
        g.players[0].battle.push(inst(1, "T-B4")); // black field card (colour requirement)
        g.players[0].battle.push(inst(2, "T-Y4")); // yellow field card (colour requirement)
        g.players[0].hand = vec!["BT16-097".into(), "T-ANGE".into()];
        g.players[0].deck = vec!["T-PATA".into(), "T-PATA".into()];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Accept the play gate; with no DNA-capable hand card (only Angemon) no DNA gate appears.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play Angemon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ANGE")),
            "Angemon played for free"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "no ＜Recovery＞ (no DNA digivolve, Q2694)"
        );
    }

    // [Security]: play an [Armadillomon]/[Patamon] for free, then add this card to hand.
    #[test]
    fn security_plays_and_adds_self() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-ANGE")); // p1 attacker
        g.players[0].hand = vec!["T-PATA".into()];
        g.players[0].security = vec!["BT16-097".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PATA")),
            "a [Patamon] played for free"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT16-097".to_string()),
            "the Option added to hand"
        );
    }

    // Blocked step 1: the §15-1-3 turn flag stops the free play, so the Ankylomon stays in
    // hand. The DNA half then runs on the real board — the hand card the player chose is still at its
    // own index. The old forecast assumed the play had emptied that slot and shifted the DNA index
    // down by one, fusing into the card BEFORE the chosen one (here the Ankylomon, which has no DNA
    // requirement at all, so the fusion silently evaporated).
    #[test]
    fn a_blocked_free_play_does_not_shift_the_dna_target() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.cant_play_digimon_by_effect = Some(0); // §15-1-3: this play can't happen
        g.players[0].battle.push(inst(1, "T-B4")); // black Lv.4 source
        g.players[0].battle.push(inst(2, "T-Y4")); // yellow Lv.4 source
        // The Ankylomon sits DIRECTLY before the DNA target, so a one-slot shift lands on it.
        g.players[0].hand = vec!["BT16-097".into(), "T-ANKY".into(), "T-SHAK".into()];
        g.players[0].deck = vec!["T-PATA".into(), "T-PATA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-SHAK",
                    &["T-B4", "T-Y4"],
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the play pick
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ANKY"),
            "the play lock held: the Ankylomon never left the hand, got {:?}",
            c.players[0].hand
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SHAK")),
            "the fusion used the hand card the player chose, got {:?}",
            c.players[0]
                .battle
                .iter()
                .map(|i| i.stack().to_vec())
                .collect::<Vec<_>>()
        );
    }
    #[test]
    fn a_would_window_that_removes_a_dna_source_does_not_recover() {
        static LEAVER: CardDef = CardDef {
            number: "T-LEAVE",
            name: "WouldSourceLeaver",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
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
        let reg = Registry::new(vec![
            &CARD,
            &BLACK4,
            &YELLOW4,
            &SHAKKOUMON,
            &PATAMON,
            &LEAVER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle = vec![
            inst(1, BLACK4.number),
            inst(2, YELLOW4.number),
            inst(3, LEAVER.number),
        ];
        g.players[0].hand = vec![CARD.number.into(), SHAKKOUMON.number.into()];
        g.players[0].deck = vec![PATAMON.number.into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut chose_dna = false;
        for _ in 0..16 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => {
                    chose_dna = true;
                    e.answer_choice(dna_grouped_answer(
                        &options,
                        &groups,
                        SHAKKOUMON.number,
                        &[BLACK4.number, YELLOW4.number],
                    ))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert!(chose_dna);
        let game = e.committed();
        assert!(game.players[0].trash.iter().any(|c| c == BLACK4.number));
        assert!(game.players[0].battle.iter().any(|i| i.iid == 2));
        assert!(!game.players[0].battle.iter().any(|i| i.iid == 1));
        assert_eq!(game.players[0].hand, vec![SHAKKOUMON.number.to_string()]);
        assert!(
            game.players[0].security.is_empty(),
            "choosing DNA is not a successful fusion"
        );
        assert_eq!(game.players[0].deck, vec![PATAMON.number.to_string(); 2]);
        assert_eq!(game.memory, 2);
    }
}
