//! BT24-035 Gatomon（テイルモン） — Digimon / Yellow / Lv.4 / DP 4000 / play 4 / Champion / Vaccine /
//!   [Holy Beast]/[Iliad]/[TS].
//! Digivolve: Yellow·Red Lv.3: Cost 2 (§4-24 dual colour = TWO single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn. Then,
//!     if it's your turn, 2 of your Digimon may DNA digivolve into [Silphymon] in the hand.
//! [Inherited] ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top
//!   security card, it isn't deleted.)
//! [Security] (none)
//!
//! Equal-cost evolution lines retain their requirement groups.
//!
//! Q&A references: Q5614.

use crate::card_query::catalog::bt24_035 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_035::DNA_SET_PROMPT;

use crate::decision::prompt::catalog::bt24_035::DEBUFF_PICK;
/// `[On Play]/[When Digivolving]`: -3000 to 1 opponent Digimon; then, if it's your turn, 2 of your
/// Digimon may DNA digivolve into a [Silphymon] in the hand (BT16-065 idiom; the engine
/// re-validates the DNA pair, Q5614 the DP→0 deletion waits for the §17 rule check).
fn debuff_then_dna(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        ops.push(Op::ModifyDp {
            iid: t,
            delta: -3000,
            duration: Duration::ThisTurn,
        });
    }
    let next = move |ctx: &Ctx| -> RunResult {
        let mut ops = Vec::new();
        // "Then, if it's your turn, …" — the DNA half is gated on the controller being the turn player
        // (an effect-play on the opponent's turn skips it).
        if ctx.game.turn() == ctx.controller {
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
            let enough_sources = ctx.all_digimons(Filter::your_digimon()).len() >= 2;
            if !hand_cands.is_empty() && enough_sources {
                // The op re-validates the [DNA Digivolve] pair (either orientation) — a
                // mismatched pick is a fail-closed no-op.
                if let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
                    DnaTargetSlot {
                        zone: CardZone::Hand,
                        candidates: hand_cands,
                    },
                    DnaSourceSlots::optional_pool(ctx.all_digimons(Filter::your_digimon())),
                    None,
                    &DNA_SET_PROMPT,
                )? {
                    ops.push(Op::DnaDigivolve {
                        hand_idx,
                        sources,
                        then: None,
                    });
                }
            }
        }
        Ok(if ops.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(ops)
        })
    };
    if ops.is_empty() {
        next(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| next(ctx)))
    }
}
pub static CARD: CardDef = CardDef {
    number: "BT24-035",
    name: "テイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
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
            "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn. Then, if it's your turn, 2 of your Digimon may DNA digivolve into [Silphymon] in the hand.",
            "【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-3000。その後、自分のターンなら、自分のデジモン2体で手札の「シルフィーモン」にジョグレス進化できる。",
            "【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-3000。之後，若是我方回合，可將我方2隻數碼寶貝合體進化成手牌中的「人面戰鷹獸」。",
            "【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-3000。此后，若在我方的回合中，则可以将我方2只数码宝贝合步进化成手牌中的“西尔芙兽”。",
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
                run: |ctx| debuff_then_dna(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_then_dna(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Silphymon]-named DNA card: Yellow Lv.4 + Red Lv.4: Cost 0 (a stand-in for BT24-037).
    static SIL: CardDef = CardDef {
        number: "T-SIL",
        name: "シルフィーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yell4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static R4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
    // Yellow Lv.3 digivolve target for Gatomon's printed line (cost 2).
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        // §4-24: dual-colour digivolve = two single-colour OR lines + the [TS] special line.
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(3) && r.cost == 2)
        );
        assert!(CARD.dna.is_empty(), "Gatomon prints no DNA line of its own");
    }

    // [On Play] on your turn: -3000 to the opponent, then the DNA half merges 2 sources into the
    // hand [Silphymon] for cost 0.
    #[test]
    fn on_play_debuffs_then_dna_digivolves() {
        let reg = Registry::new(vec![&CARD, &SIL, &Y4, &R4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-Y4"]));
        g.players[0].battle.push(inst(2, &["T-R4"]));
        g.players[0].hand = vec!["BT24-035".into(), "T-SIL".into()];
        g.players[0].deck = vec!["T-Y4".into(); 3]; // the §8-1-3 DNA draw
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
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(crate::effective_dp(e.game(), &reg, 20), 4000);
                    e.answer_choice(Answer::Bool(true))
                }
                // The one DNA window: the hand [Silphymon] target + both field sources.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-SIL",
                    &["T-Y4", "T-R4"],
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            7000 - 3000,
            "-3000 for the turn"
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

    // Declining the gate leaves the sources alone (the -3000 still applies).
    #[test]
    fn dna_gate_declinable() {
        let reg = Registry::new(vec![&CARD, &SIL, &Y4, &R4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-Y4"]));
        g.players[0].battle.push(inst(2, &["T-R4"]));
        g.players[0].hand = vec!["BT24-035".into(), "T-SIL".into()];
        g.players[0].deck = vec!["T-Y4".into(); 3];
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
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![])), // decline the DNA gate
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 20), 4000);
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SIL")),
            "declined — no DNA digivolution"
        );
        assert!(c.players[0].hand.iter().any(|h| h == "T-SIL"));
    }

    // Inherited ＜Barrier＞ while buried under a carrier.
    #[test]
    fn inherited_barrier_when_buried() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-035", "T-OPP"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "inherited ＜Barrier＞ when buried"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Gatomon debuffs the opponent then DNA-digivolves 2 sources into the hand [Silphymon].
    #[test]
    fn when_digivolving_debuffs_then_dna_digivolves() {
        let reg = Registry::new(vec![&CARD, &HOST3, &SIL, &Y4, &R4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST3"]));
        g.players[0].battle.push(inst(3, &["T-Y4"]));
        g.players[0].battle.push(inst(4, &["T-R4"]));
        g.players[0].hand = vec!["BT24-035".into(), "T-SIL".into()];
        g.players[0].deck = vec!["T-Y4".into(); 3]; // the §8-1-3 DNA draw
        g.players[1].battle.push(inst(20, &["T-OPP"]));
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(crate::effective_dp(e.game(), &reg, 20), 4000);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-SIL",
                    &["T-Y4", "T-R4"],
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            7000 - 3000,
            "-3000 for the turn"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SIL")),
            "the two sources DNA digivolved into the hand [Silphymon]"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
