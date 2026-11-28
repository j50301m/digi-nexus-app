//! BT25-011 Aquilamon（アクィラモン） — Digimon / Red·Green / Lv.4 / DP 4000 / play 4 / Champion / Free /
//!   [Giant Bird]/[Iliad]/[TS].
//! Digivolve: Red Lv.3: Cost 3 / Yellow Lv.3: Cost 3 (§4-24 dual dump row
//!   `colors:["red","yellow"]` = TWO single-colour OR lines, never an AND).
//!   [Special Digivolution Condition] [Digivolve] [Hawkmon]/Lv.3 w/[TS] trait: Cost 2
//!   (= TWO lines: the bare-name `[Hawkmon]` §2-3-1-2 exact line + the Lv.3 w/[TS] line, both 2).
//! [Effect]
//!   ＜Raid＞ [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, if it's
//!     your turn, 2 of your Digimon may DNA digivolve into [Silphymon] in the hand.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//! Q&A: (no official Q&A)

use crate::card_query::catalog::bt25_011 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_011::SUSPEND_PICK;

use crate::decision::prompt::catalog::bt25_011::DNA_SET_PROMPT;

/// `[On Play]/[When Digivolving]`: suspend 1 opponent Digimon; then, if it's your turn, 2 of
/// your Digimon may DNA digivolve into a [Silphymon] in the hand (BT24-035 idiom).
fn suspend_then_dna(ctx: &Ctx) -> RunResult {
    // "Suspend 1 of your opponent's Digimon." — mandatory when a candidate exists.
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? else {
        return then_dna_if_your_turn(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: t }],
        |ctx, _applied| then_dna_if_your_turn(ctx),
    ))
}

/// "Then, if it's your turn, …" — the hand and the source pool are read on the board the
/// suspend left (§15-8-3-7); an effect-play on the opponent's turn skips this half.
fn then_dna_if_your_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    // Alias-aware [Silphymon] Digimon cards in the hand that print DNA lines.
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && query::NAME_EXACT_SILPHYMON.matches(&d)
                    && !d.dna().is_empty()
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let sources = ctx.all_digimons(Filter::your_digimon());
    if hand_cands.is_empty() || sources.len() < 2 {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    // The op re-validates the [DNA Digivolve] pair (either orientation) — a mismatched pick is
    // a fail-closed no-op.
    Ok(Outcome::Sequence(
        ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: hand_cands,
            },
            DnaSourceSlots::optional_pool(sources),
            None,
            &DNA_SET_PROMPT,
        )?
        .map(|(hand_idx, sources)| {
            vec![Op::DnaDigivolve {
                hand_idx,
                sources,
                then: None,
            }]
        })
        .unwrap_or_default(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-011",
    name: "アクィラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // §4-24 dual printed line: two single-colour OR lines (never &[Red, Yellow]).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Hawkmon]/Lv.3 w/[TS] trait: Cost 2 (two lines).
        DigivolveReq {
            name_exact: Some("ホークモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::GIANT_BIRD,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Raid],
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
            "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, if it's your turn, 2 of your Digimon may DNA digivolve into [Silphymon] in the hand.",
            "【登場時】【進化時】相手のデジモン1体をレストさせる。その後、自分のターンなら、自分のデジモン2体で手札の「シルフィーモン」にジョグレス進化できる。",
            "【登場時】【進化時】使對方1隻數碼寶貝休息。之後，若是我方回合，可將我方2隻數碼寶貝合體進化成手牌中的「人面戰鷹獸」。",
            "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。此后，若在我方的回合中，则可以将我方2只数码宝贝合步进化成手牌中的“西尔芙兽”。",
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
                run: |ctx| suspend_then_dna(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_dna(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Silphymon]-named DNA card: Red Lv.4 + Green Lv.4: Cost 0 (a stand-in for the real one).
    static SIL: CardDef = CardDef {
        number: "T-SIL",
        name: "シルフィーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static R4: CardDef = CardDef {
        number: "T-R4",
        name: "Redfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static G4: CardDef = CardDef {
        number: "T-G4",
        name: "Greenfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [On Play] on your turn: suspend the opponent Digimon, then DNA digivolve the two sources
    // into the hand [Silphymon] for cost 0.
    #[test]
    fn on_play_suspends_then_dna_digivolves() {
        let reg = Registry::new(vec![&CARD, &SIL, &R4, &G4, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-R4"]));
        g.players[0].battle.push(inst(2, &["T-G4"]));
        g.players[0].hand = vec!["BT25-011".into(), "T-SIL".into()];
        g.players[0].deck = vec!["T-R4".into(); 3]; // the §8-1-3 DNA draw
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The one DNA window: the hand [Silphymon] target + both field sources.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-SIL",
                    &["T-R4", "T-G4"],
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .expect("opp")
                .suspended,
            "the opponent Digimon was suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SIL")),
            "the two sources DNA digivolved into the hand [Silphymon]"
        );
        assert_eq!(c.memory, 10 - 4, "play cost 4 paid; the DNA itself costs 0");
    }

    // [When Digivolving] (effect index 1): digivolving from [Hawkmon] into Aquilamon on your turn
    // suspends the opponent Digimon, then DNA digivolves the two sources into hand [Silphymon].
    #[test]
    fn when_digivolving_suspends_then_dna_digivolves() {
        static HAWKMON: CardDef = CardDef {
            number: "T-HWK",
            name: "ホークモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HAWKMON, &SIL, &R4, &G4, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-HWK"])); // digivolve source
        g.players[0].battle.push(inst(2, &["T-R4"]));
        g.players[0].battle.push(inst(3, &["T-G4"]));
        g.players[0].hand = vec!["BT25-011".into(), "T-SIL".into()];
        g.players[0].deck = vec!["T-R4".into(); 3]; // the §8-1-3 DNA draw
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                // T-HWK's top matches BOTH the printed Yellow Lv.3 line (cost 3) and the
                // [Hawkmon] exact-name special line (cost 2) — take the cheaper line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-SIL",
                    &["T-R4", "T-G4"],
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .expect("opp")
                .suspended,
            "the opponent Digimon was suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SIL")),
            "the two sources DNA digivolved into the hand [Silphymon]"
        );
    }

    // Declining the DNA gate leaves the sources alone — the suspend still resolves ("may").
    #[test]
    fn dna_gate_declinable() {
        let reg = Registry::new(vec![&CARD, &SIL, &R4, &G4, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-R4"]));
        g.players[0].battle.push(inst(2, &["T-G4"]));
        g.players[0].hand = vec!["BT25-011".into(), "T-SIL".into()];
        g.players[0].deck = vec!["T-R4".into(); 3];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the DNA gate
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![])),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .expect("opp")
                .suspended
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SIL")),
            "declined — no DNA digivolution"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-SIL"),
            "[Silphymon] stayed in hand"
        );
    }

    // No opponent Digimon and no [Silphymon]: the whole body is a silent no-op.
    #[test]
    fn no_targets_no_decision() {
        let reg = Registry::new(vec![&CARD, &R4]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-011".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no suspend target, no DNA candidate — no pause"
        );
    }

    // Static shape: ＜Raid＞, red+yellow OR lines, [Hawkmon] exact-name + [TS] special lines,
    // inherited [Your Turn] DP.
    #[test]
    fn static_shape_and_inherited_dp() {
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(3) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(3) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ホークモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(3) && r.cost == 2)
        );

        let reg = Registry::new(vec![&CARD, &R4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-011", "T-R4"])); // Aquilamon buried
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 2000,
            "[Your Turn] +2000"
        );
        g.turn = 1;
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "no boost on the opponent's turn"
        );
    }

    // "Then, …" is asked on the board the suspend left: the opponent is already suspended when
    // the DNA question arrives.
    #[test]
    fn dna_question_arrives_after_the_suspend_happened() {
        let reg = Registry::new(vec![&CARD, &SIL, &R4, &G4, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-R4"]));
        g.players[0].battle.push(inst(2, &["T-G4"]));
        g.players[0].hand = vec!["BT25-011".into(), "T-SIL".into()];
        g.players[0].deck = vec!["T-R4".into(); 3];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut checked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseGrouped { .. } => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .any(|i| i.iid == 20 && i.suspended),
                        "the suspend has already happened when the DNA question is asked"
                    );
                    checked = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(checked, "the DNA gate was asked");
        assert_eq!(r, StepResult::Idle);
    }
}
