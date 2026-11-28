//! BT18-041 MetalEtemon（メタルエテモン） — Digimon / Yellow·Black / Lv.6 / DP 11000 / play cost 11 / Mega / Virus /
//!   [Cyborg][NSp].
//! Digivolve: Yellow·Black Lv.5: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[NSp] trait: Cost 3
//!         [DNA Digivolve] Blue/yellow Lv.5 + green/black Lv.5: Cost 0 Stack the 2 specified Digimon
//!           and digivolve unsuspended.
//!         [On Play] [When Digivolving] [On Deletion] Give 1 of your opponent's Digimon ＜Security A.
//!           -2＞ until the end of their turn. Then, ＜De-Digivolve 1＞ 1 of their Digimon.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2965 — the DNA digivolution can use a level 5 blue OR yellow Digimon and a level 5 green OR
//!   black Digimon.
//!
//! - digivolve: BOTH printed lines are carried. The earlier note folded the printed
//!   "Yellow·Black Lv.5 cost 3" cost-area line into the trait line "[Digivolve] Lv.5 w/[NSp] trait:
//!   Cost 3" on the grounds that the trait line subsumes it at the same cost — it does not: a
//!   Yellow or Black Lv.5 WITHOUT the [NSp] trait meets the cost-area line and not the trait line.
//!   The cost-area line is a colour list in ONE requirement slot, which is an OR (Q2965,):
//!   two single-colour lines (Yellow, Black), not one `colors: &[Yellow, Black]` AND.
//! - dna: "Blue/yellow Lv.5 + green/black Lv.5" — the per-source colour OR (Q2965) is FOUR `DnaReq`
//!   lines, one per (blue|yellow)×(green|black) combination (each `DnaSourceSpec.color` is a single
//!   colour). "Stack the 2 specified and digivolve unsuspended" is the engine's default DNA behaviour.
//! - effect[0]/[1]/[2] SAME body `[On Play]`/`[When Digivolving]`/`[On Deletion]`: give 1 opponent
//!   Digimon ＜Security A. -2＞ until the end of their turn (`Op::GrantKeyword{ Kw::SecurityAttack(-2) }`),
//!   then ＜De-Digivolve 1＞ 1 of their Digimon (`Op::DeDigivolve { max: 1 }`). Two independent picks
//!   (may target the same opponent or two different ones); each is mandatory when a target exists.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_041::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt18_041::SEC_ATTACK_PICK;

fn combined_body(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Give 1 of your opponent's Digimon ＜Security A. -2＞ until the end of their turn."
    if let Some(t1) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_ATTACK_PICK)?
    {
        ops.push(Op::GrantKeyword {
            targets: vec![t1],
            keyword: Kw::SecurityAttack(-2),
            duration: until_their_turn_end(ctx),
        });
    }
    if ops.is_empty() {
        then_de_digivolve(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| then_de_digivolve(ctx)))
    }
}

fn then_de_digivolve(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT18-041",
    name: "メタルエテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        // The trait line is distinct from the printed colour line.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
        // Printed colour alternatives.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Blue/yellow Lv.5 + green/black Lv.5: Cost 0 — the per-source colour OR (Q2965)
    // is the four (blue|yellow)×(green|black) combinations.
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(5),
            },
            cost: 0,
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::NSP],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1, 2],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving] [On Deletion]",
            "【登場時】【進化時】【消滅時】",
            "【登場時】【進化時】【消滅時】",
            "【登场时】【进化时】【消灭时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] [On Deletion] Give 1 of your opponent's Digimon ＜Security A. -2＞ until the end of their turn. Then, ＜De-Digivolve 1＞ 1 of their Digimon.",
            "【登場時】【進化時】【消滅時】相手のターン終了まで、相手のデジモン1体に≪Sアタック-2≫を与える。その後、相手のデジモン1体を≪退化1≫。",
            "【登場時】【進化時】【消滅時】在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-2》。之後，將對方1隻數碼寶貝《退化1》。",
            "【登场时】【进化时】【消灭时】直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-2》效果。此后，将对方的1只数码宝贝《退化1》。",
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
                run: |ctx| combined_body(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| combined_body(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| combined_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NSP5: CardDef = CardDef {
        number: "T-NSP5",
        name: "Nsp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OU",
        name: "OppUndermon",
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

    // [DNA Digivolve]: a blue Lv.5 + a green Lv.5 (the blue/yellow × green/black OR) DNA-digivolve into
    // MetalEtemon for cost 0; the [When Digivolving]/DNA body then debuffs + De-Digivolves the opponent.
    #[test]
    fn dna_digivolve_blue_green_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &GREEN5, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B5"])); // blue Lv.5 source
        g.players[0].battle.push(inst(2, &["T-G5"])); // green Lv.5 source
        g.players[0].hand = vec!["BT18-041".into()];
        g.players[0].deck = vec!["T-B5".into(); 3]; // §8-1-3 draw
        // Opponent Digimon with 1 under-card (so ＜De-Digivolve 1＞ strips it).
        g.players[1].battle.push(inst(20, &["T-OU", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The DNA result is a NEW merged instance (its own next_iid, not a source iid); the merged
        // stack is green (right) on bottom, blue (left), MetalEtemon on top. Locate it by its top.
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT18-041"))
            .expect("DNA host");
        assert_eq!(
            me.stack(),
            vec!["T-G5", "T-B5", "BT18-041"],
            "DNA digivolved into MetalEtemon"
        );
        // Opponent got ＜Security A. -2＞ and was De-Digivolved (its TOP card trashed, §16-12).
        assert!(
            crate::has_keyword(c, &reg, 20, Property::SecurityAttack(-2)),
            "opponent gained ＜Security A. -2＞"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-OU".to_string()],
            "opponent De-Digivolved (Lv.5 top trashed → Lv.4 left)"
        );
    }

    // effect[0] [On Play]: same body, driven via a direct play from hand.
    #[test]
    fn on_play_debuffs_and_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT18-041".into()];
        g.players[1].battle.push(inst(20, &["T-OU", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut target_picks = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    if target_picks > 0 {
                        assert!(crate::has_keyword(
                            e.game(),
                            &reg,
                            20,
                            Property::SecurityAttack(-2)
                        ));
                    }
                    target_picks += 1;
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 20, Property::SecurityAttack(-2)),
            "opponent gained ＜Security A. -2＞ from [On Play]"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-OU".to_string()],
            "opponent De-Digivolved from [On Play]"
        );
    }

    // effect[2] [On Deletion]: same body, driven via a real deletion.
    #[test]
    fn on_deletion_debuffs_and_dedigivolves() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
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
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's deleter acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT18-041"]));
        g.players[1].battle.push(inst(20, &["T-OU", "T-OT"]));
        g.players[1].battle.push(inst(30, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 30 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 20, Property::SecurityAttack(-2)),
            "opponent gained ＜Security A. -2＞ from [On Deletion]"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-OU".to_string()],
            "opponent De-Digivolved from [On Deletion]"
        );
    }

    // [Digivolve] from a Lv.5 [NSp] source for cost 3.
    #[test]
    fn nsp_trait_digivolve_line() {
        let reg = Registry::new(vec![&CARD, &NSP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-NSP5"]));
        g.players[0].hand = vec!["BT18-041".into()];
        g.players[0].deck = vec!["T-NSP5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("NSp") && labels[1].en.contains("Yellow"))
        );
        r = e.answer_choice(Answer::Number(0));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT18-041"),
            "digivolved via the [NSp] line"
        );
        assert_eq!(c.memory, 5, "the [NSp] line cost 3 paid (8 → 5)");
    }
}
