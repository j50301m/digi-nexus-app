//! BT16-036 Chaosmon（カオスモン） — Digimon / Yellow,Black / Lv.7 / DP 15000 / play 15 / Mega / Vaccine
//! Traits: Unique · (Rule) Boss · (Rule) D-Brigade
//! Digivolve: Yellow,Black Lv.6: Cost 5.
//! [Special Digivolution Condition] [DNA Digivolution] Yellow Lv.6 + black Lv.6: Cost 0 — digivolve
//!   unsuspended with the 2 specified Digimon stacked on top of each other.
//! [Effect]
//!   ＜Barrier＞ ＜Blocker＞ ＜Partition (yellow Lv.6 & black Lv.6)＞
//!   [When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. Then, 1 of their Digimon gets
//!     -8000 DP for the turn.
//!   [End of Opponent's Turn] Trash the top card of both players' security stacks.
//!   (Rule) Trait: Has [Boss] and [D-Brigade].
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2631 — the [End of Opponent's Turn] effect activates even when a player has 0 security; only
//!   the player(s) with ≥1 security trash their top (a `TrashSecurityTop` on an empty stack is a
//!   no-op, so applying to BOTH players is correct).
//!
//! - DNA: `DnaReq{ left: yellow Lv.6, right: black Lv.6, cost 0 }`.
//! - ＜Barrier＞ + ＜Blocker＞ printed `Property` icons.
//! - ＜Partition＞ (§16-29): the engine-fixed keyword — `Property::Partition { specs: &SPECS }`, the
//!   PRINTED top-box icon only. §4-3-3: a Digimon gains the INHERITED effects of its digivolution
//!   cards, and this face prints no inherited box, so a buried copy grants its host nothing.
//! - effect `[When Digivolving]`: ＜De-Digivolve 3＞ a chosen opponent Digimon, then a chosen opponent
//!   Digimon gets −8000 DP for the turn.
//! - effect `[End of Opponent's Turn]` `When::EndOfOpponentTurn`: trash the top of BOTH players'
//!   security stacks (Q2631).
//! - `rule_traits: [Boss, D-Brigade]` ((Rule) Trait — observed by trait filters).

use crate::cards::prelude::*;

/// The ＜Partition＞ spec-set for the printed top icon.
static SPECS: [PartitionSpec; 2] = [
    PartitionSpec {
        colors: &[Color::Yellow],
        level: Some(6),
        name: None,
    },
    PartitionSpec {
        colors: &[Color::Black],
        level: Some(6),
        name: None,
    },
];

use crate::decision::prompt::catalog::bt16_036::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt16_036::DEDIGIVOLVE_PICK;

/// `[When Digivolving]`: ＜De-Digivolve 3＞ 1 opp Digimon, then 1 opp Digimon gets −8000 DP this turn.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        ops.push(Op::DeDigivolve { iid, max: 3 });
    }
    if ops.is_empty() {
        return debuff_after_dedigivolve(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        debuff_after_dedigivolve(ctx)
    }))
}

fn debuff_after_dedigivolve(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        ops.push(Op::ModifyDp {
            iid,
            delta: -8000,
            duration: Duration::ThisTurn,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[End of Opponent's Turn]`: trash the top of BOTH players' security stacks (Q2631).
fn end_of_opponent_turn(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::TrashSecurityTop { player: 0, n: 1 },
        Op::TrashSecurityTop { player: 1, n: 1 },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-036",
    name: "カオスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Yellow),
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: Some(Color::Black),
            level: Some(6),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::UNIQUE],
    rule_traits: &["バンチョー", "D-ブリガード"],
    properties: &[
        Property::Barrier,
        Property::Blocker,
        Property::Partition { specs: &SPECS },
    ],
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
                "[When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. Then, 1 of their Digimon gets -8000 DP for the turn.",
                "【進化時】相手のデジモン1体を≪退化3≫。その後、ターン終了まで、相手のデジモン1体をDP-8000。",
                "【進化時】將對方1隻數碼寶貝《退化3》。之後，在回合結束前，對方1隻數碼寶貝的DP值-8000。",
                "【进化时】将对方的1只数码宝贝《退化3》。此后，直到回合结束为止，对方1只数码宝贝的DP-8000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] Trash the top card of both players' security stacks.",
                "【相手のターン終了時】お互いのセキュリティを上から1枚破棄する。",
                "【對方回合結束時】雙方從安全區最上面廢除1張卡片。",
                "【对方的回合结束时】丢弃双方安防区最上方的1张卡牌。",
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
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_opponent_turn(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL6: CardDef = CardDef {
        number: "T-Y6",
        name: "Yellow6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static BLK6: CardDef = CardDef {
        number: "T-K6",
        name: "Black6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_STACK: CardDef = CardDef {
        number: "T-OSTK",
        name: "OppStackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_barrier_blocker_and_rule_traits() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT16-036"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "printed ＜Barrier＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "バンチョー"),
            "(Rule) [Boss]"
        );
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "D-ブリガード"),
            "(Rule) [D-Brigade]"
        );
    }

    // DNA digivolve: ＜De-Digivolve 3＞ + −8000 DP (here both on the same opponent Digimon).
    #[test]
    fn dna_digivolve_dedigivolves_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &YEL6, &BLK6, &OPP_STACK, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y6"])); // yellow Lv.6 source
        g.players[0].battle.push(inst(2, &["T-K6"])); // black Lv.6 source
        g.players[0].hand = vec!["BT16-036".into()];
        g.players[0].deck = vec!["T-Y6".into(); 3];
        // Opp: a 9000 Lv.5 (T-OSTK) under a Lv.4 top → §16-12 ＜De-Digivolve 3＞ trashes from the TOP,
        // peeling T-UND and revealing the 9000 Lv.5 as the new top (which then survives the −8000).
        g.players[1].battle.push(inst(9, &["T-OSTK", "T-UND"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&DEBUFF_PICK) {
                assert_eq!(
                    e.game().players[1].battle[0].stack(),
                    vec!["T-OSTK".to_string()]
                );
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 9)
            .expect("opp present");
        assert_eq!(
            opp.stack(),
            vec!["T-OSTK".to_string()],
            "＜De-Digivolve 3＞ peeled the L4 top, revealing the L5"
        );
        // −8000 on the 9000 base → effective 1000.
        assert_eq!(
            crate::effective_dp(c, &reg, 9),
            1000,
            "-8000 DP applied (9000 → 1000)"
        );
    }

    // [End of Opponent's Turn]: trash the top of BOTH players' security stacks (Q2631).
    #[test]
    fn end_of_opponent_turn_trashes_both_security_tops() {
        let reg = Registry::new(vec![&CARD, &YEL6, &BLK6, &UNDER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn → its end fires Chaosmon's [End of Opponent's Turn]
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT16-036"]));
        g.players[0].security = vec!["T-UND".into(), "T-UND".into()]; // p0 has 2
        g.players[1].security = vec!["T-UND".into()]; // p1 has 1
        let mut e = Engine::new(g, &reg);
        // Advance p1's turn to its end (Pass moves memory to p0's side → ends p1's turn).
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                Some(kind @ DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "p0's top security trashed");
        assert_eq!(c.players[1].security.len(), 0, "p1's top security trashed");
    }

    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // box2 ＜Partition＞ (Top): a non-effect / non-battle leave (opponent bounce) replays both materials.
    #[test]
    fn partition_replays_both_materials_as_top() {
        let reg = Registry::new(vec![&CARD, &YEL6, &BLK6, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1's effect bounces p0's Chaosmon
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-Y6", "T-K6", "BT16-036"]));
        g.players[1].battle.push(inst(20, &["T-BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                Some(kind @ DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Chaosmon still left (no prevent)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-Y6".to_string()]),
            "yellow material re-entered"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-K6".to_string()]),
            "black material re-entered"
        );
    }

    // §4-3-3: a Digimon gains only the INHERITED effects of its digivolution cards. This face
    // prints ＜Partition＞ in the TOP box alone, so a buried Chaosmon offers its host nothing.
    #[test]
    fn partition_does_not_reach_the_host_while_buried() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(15),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YEL6, &BLK6, &BOUNCER, &TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1's effect bounces p0's host
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-Y6", "T-K6", "BT16-036", "T-TOP"]));
        g.players[1].battle.push(inst(20, &["T-BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut partition_gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                partition_gate_seen = true;
            }
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                Some(kind @ DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !partition_gate_seen,
            "a buried copy prints no inherited box, so no ＜Partition＞ gate may be offered"
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-Y6".to_string()]),
            "the yellow material stayed under the host"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-K6".to_string()]),
            "the black material stayed under the host"
        );
    }

    // §15-10 / §15-11-1: when a ＜Partition＞ slot has more than one specified card under the
    // host, WHICH one is played is the player's choice. Slot 0 is a non-qualifying filler, so the
    // second candidate is the THIRD slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_specified_card_partition_plays() {
        static PART_A1: CardDef = CardDef {
            number: "PBT16036A1",
            name: "PartmonA1",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_A2: CardDef = CardDef {
            number: "PBT16036A2",
            name: "PartmonA2",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_B: CardDef = CardDef {
            number: "PBT16036B",
            name: "Partmon6B",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_FILL: CardDef = CardDef {
            number: "PBT16036F",
            name: "Partmon6F",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        // A p1 [Main] Digimon that bounces p0's iid 1 — an opponent-effect, non-battle leave.
        static PART_BOUNCER: CardDef = CardDef {
            number: "PBT16036BNC",
            name: "Partbouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &PART_A1,
            &PART_A2,
            &PART_B,
            &PART_FILL,
            &PART_BOUNCER,
        ]);
        let mk = |iid: crate::Iid, cards: &[&str]| {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        };
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their effect makes the host leave
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 60;
        g.players[0].battle.push(mk(
            1,
            &[
                "PBT16036F",
                "PBT16036A1",
                "PBT16036A2",
                "PBT16036B",
                "BT16-036",
            ],
        ));
        g.players[1].battle.push(mk(20, &["PBT16036BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    options,
                    constraints,
                    min,
                    ..
                } if options.contains(&"PBT16036A1".to_string())
                    && options.contains(&"PBT16036A2".to_string()) =>
                {
                    candidates = options
                        .iter()
                        .filter(|card| {
                            card.as_str() == "PBT16036A1" || card.as_str() == "PBT16036A2"
                        })
                        .cloned()
                        .collect();
                    let chosen = options
                        .iter()
                        .position(|card| card == "PBT16036A2")
                        .unwrap();
                    e.answer_choice(Answer::Indices(
                        constraints.complete_selection(&[chosen], min).unwrap(),
                    ))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["PBT16036A1".to_string(), "PBT16036A2".to_string()],
            "both cards the slot admits were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16036A2".to_string()]),
            "the specified card the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16036A1".to_string()]),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16036B".to_string()]),
            "the other slot's card was played too (＜Partition＞ is all-or-nothing)"
        );
    }
}
