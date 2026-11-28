//! BT17-011 Agunimon（アグニモン） — Red/Purple Digimon / Lv.4 / DP 5000 / play 6 / Hybrid / Variable / [Wizard].
//! Digivolve: Red/Purple Lv.3: Cost 3.
//! Special Digivolution Condition: [Digivolve] [Takuya Kanbara]: Cost 2 / [BurningGreymon]: Cost 1
//! Effect: This card may digivolve from the hand onto one of your red Tamers as if that card is a
//!         level 3 red Digimon.
//!         [When Digivolving] If [BurningGreymon] is in this Digimon's digivolution cards or you have
//!         a blue or green Digimon or Tamer, this Digimon may digivolve into [AncientGreymon] in the
//!         hand for a digivolution cost of 3, ignoring its digivolution requirements. If this effect
//!         digivolved, delete this Digimon at the end of this turn.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//!
//! Q&A references: Q2723, Q2724, Q4657, Q2728, Q2729.

use crate::card_query::catalog::bt17_011 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_011::JUMP_GATE;
use crate::decision::prompt::catalog::bt17_011::JUMP_PICK;

/// "[BurningGreymon] is in this Digimon's digivolution cards" — a NAME check over the under-cards.
fn has_burninggreymon_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_BURNINGGREYMON.matches(&d))
    })
}

/// "you have a blue or green Digimon or Tamer" — a controller's battle-area card (Digimon OR Tamer)
/// whose effective colours include Blue or Green.
fn has_blue_or_green(ctx: &Ctx) -> bool {
    let p = ctx.controller;
    {
        ctx.game.battle(p).any(|inst| {
            let is_card = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer());
            if !is_card {
                return false;
            }
            let cols = ctx.game.effective_colors(ctx.registry, &inst.iid());
            cols.contains(&Color::Blue) || cols.contains(&Color::Green)
        })
    }
}

fn when_digivolving_jump(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Gate: [BurningGreymon] under OR a blue/green Digimon/Tamer in play.
    if !has_burninggreymon_under(ctx, me.clone()) && !has_blue_or_green(ctx) {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt17_011::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_2.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&JUMP_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &JUMP_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let hand_index = cands[pos];
        Ok(Outcome::then_sequence(
            vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: me.clone(),
                hand_index,
                payment: Payment::Specified(3),
                requirements: crate::effect_evolution::catalog::bt17_011::IGNORE_ALL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }],
            move |_ctx, applied| {
                Ok(if applied.took_effect(0) {
                    Outcome::Sequence(vec![Op::DeleteAtEndOfTurn {
                        duration: EndOfTurnDuration::ThisTurn,
                        iid: me,
                    }])
                } else {
                    Outcome::Nothing
                })
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-011",
    name: "アグニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    // Printed attribute "Variable" (Frontier Hybrid) has no engine enum → `Unknown` (spirit-card convention).
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // Printed "Red/Purple Lv.3: Cost 3" — a multicolour digivolution requirement means the source
        // matches AT LEAST ONE listed colour (§8-1-2-1, BT8-009 idiom), so it is TWO single-colour
        // lines (NOT one `&[Red, Purple]` AND-line, which is the Chaosmon both-colour special case).
        // This is also what lets the spirit "treat-the-red-Tamer-as-a-Lv.3-red-Digimon" line match.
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
        // [Special Digivolution Condition] [Digivolve] [Takuya Kanbara]: Cost 2.
        DigivolveReq {
            cost: 2,
            name_exact: Some("神原拓也"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [BurningGreymon]: Cost 1.
        DigivolveReq {
            cost: 1,
            name_exact: Some("ヴリトラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Red),

        cost: SpiritCost::PrintedLine,

        ..SpiritEvolution::EMPTY
    }],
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
            "[When Digivolving] If [BurningGreymon] is in this Digimon's digivolution cards or you have a blue or green Digimon or Tamer, this Digimon may digivolve into [AncientGreymon] in the hand for a digivolution cost of 3, ignoring its digivolution requirements. If this effect digivolved, delete this Digimon at the end of this turn.",
            "【進化時】このデジモンの進化元に「ヴリトラモン」があるか、青/緑の自分のデジモン/テイマーがいるなら、このデジモンを手札の「エンシェントグレイモン」に進化条件を無視して進化コスト3で進化できる。この効果で進化したなら、このターン終了時、このデジモンを消滅させる。",
            "【進化時】若此數碼寶貝的進化元中有「炎龍獸」，或場上存在我方藍色/綠色數碼寶貝/馴獸師，此數碼寶貝可無視進化條件耗費進化消耗值3進化成手牌中的「古代暴龍獸」。若以此效果進化，此回合結束時，消滅此數碼寶貝。",
            "【进化时】若此数码宝贝的进化源中存在“炎龙兽”，或我方场上存在蓝色/绿色的数码宝贝/驯兽师，则可以无视进化条件支付3费用将此数码宝贝进化成手牌中的“古代暴龙兽”。若通过此效果进化，则当本回合结束时，消灭此数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_jump(ctx),
        },
    )],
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
    use crate::sim::Reader;

    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.3 red·purple source so Agunimon's printed line digivolves normally (to drive [When Digi]).
    static RP3: CardDef = CardDef {
        number: "T-RP3",
        name: "RedPurple3",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A green Digimon to satisfy the "blue or green Digimon or Tamer" gate.
    static GREEN_D: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ANCIENT: CardDef = CardDef {
        number: "T-ANC",
        name: "エンシェントグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        // A deliberately UN-matchable printed line so the jump genuinely ignores requirements.
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Spirit-Evolution onto a RED Tamer is legal; onto a BLUE Tamer is not.
    #[test]
    fn spirit_evolves_onto_red_tamer_only() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-RTMR"]));
        g.players[0].battle.push(inst(2, &["T-BTMR"]));
        g.players[0].hand = vec!["BT17-011".into()];
        let reader = Reader::new(&g, &reg);
        assert!(reader.can_digivolve(0, 0, 1), "onto a red Tamer = legal");
        assert!(
            !reader.can_digivolve(0, 0, 2),
            "onto a blue Tamer = illegal"
        );
    }

    // Inherited [Your Turn] +2000 DP while buried.
    #[test]
    fn inherited_plus_2000_on_your_turn() {
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 10;
        // Some Lv.5 top over Agunimon — a stand-in 7000 host.
        static HOST: CardDef = CardDef {
            number: "T-H",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        g.players[0].battle.push(inst(1, &["BT17-011", "T-H"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            9000,
            "7000 + 2000 [Your Turn]"
        );
    }

    // [When Digivolving]: with a green Digimon in play and an AncientGreymon in hand, the JUMP fires
    // (ignoring reqs at cost 3) and schedules the self-delete at end of turn.
    #[test]
    fn when_digivolving_jumps_into_ancientgreymon_and_schedules_delete() {
        let reg = Registry::new(vec![&CARD, &RP3, &GREEN_D, &ANCIENT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RP3"])); // the digivolve source → becomes Agunimon
        g.players[0].battle.push(inst(2, &["T-GRN"])); // a green Digimon (satisfies the gate)
        g.players[0].hand = vec!["BT17-011".into(), "T-ANC".into()];
        g.players[0].deck = vec!["T-RP3".into(); 3]; // §8-1-3 draw (x2 digivolves)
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // take the jump
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the AncientGreymon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-ANC"),
            "jumped into AncientGreymon"
        );
        // memory: 8 − 3 (Agunimon printed RP Lv.3 line) − 3 (the fixed-cost AncientGreymon jump) = 2.
        assert_eq!(
            c.memory, 2,
            "paid the Agunimon line (3) then the fixed jump cost (3)"
        );
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == 1),
            "scheduled for end-of-turn deletion"
        );
    }

    #[test]
    fn jump_skips_illegal_first_copy_under_real_kokuwamon() {
        static LEGAL_ANCIENT: CardDef = CardDef {
            number: "T-ANC-LEGAL",
            name: "エンシェントグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(4),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &RP3,
            &GREEN_D,
            &ANCIENT,
            &LEGAL_ANCIENT,
            &crate::cards::card_bt8_059::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RP3"])); // the digivolve source → becomes Agunimon
        g.players[0].battle.push(inst(2, &["T-GRN"])); // a green Digimon (satisfies the gate)
        g.players[1].battle.push(inst(3, &["BT8-059"]));
        g.players[0].hand = vec!["BT17-011".into(), "T-ANC".into(), "T-ANC-LEGAL".into()];
        g.players[0].deck = vec!["T-RP3".into(); 3]; // §8-1-3 draw (x2 digivolves)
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // take the jump
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the AncientGreymon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-ANC-LEGAL"),
            "jumped into AncientGreymon"
        );
        // memory: 8 − 3 (Agunimon printed RP Lv.3 line) − 3 (the fixed-cost AncientGreymon jump) = 2.
        assert_eq!(
            c.memory, 2,
            "paid the Agunimon line (3) then the fixed jump cost (3)"
        );
        assert!(c.players[0].hand.iter().any(|card| card == "T-ANC"));
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == 1),
            "scheduled for end-of-turn deletion"
        );
    }

    #[test]
    fn failed_jump_does_not_schedule_end_of_turn_deletion() {
        static LOCKER: CardDef = CardDef {
            number: "T-JUMP-LOCK",
            name: "Jump lock",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let crate::LiveEvent::WouldDigivolve { iid, into, .. } = &ctx.event else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        if into != "T-ANC" {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Restrict {
                                iid: iid.clone(),
                                restriction: Restriction::Digivolve,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RP3, &ANCIENT, &LOCKER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-RP3"]), inst(2, &["T-JUMP-LOCK"])];
        g.players[0].hand = vec!["BT17-011".into(), "T-ANC".into()];
        g.players[0].deck = vec!["T-RP3".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("BT17-011")
        );
        assert!(c.players[0].hand.iter().any(|c| c == "T-ANC"));
        assert_eq!(c.memory, 5);
        assert_eq!(c.players[0].deck.len(), 2);
        assert!(
            c.pending_eot_deletes.is_empty(),
            "failed jump must not schedule deletion"
        );
    }

    // [When Digivolving]: WITHOUT a blue/green card AND no [BurningGreymon] under → the gate fails,
    // no jump even with an AncientGreymon in hand.
    #[test]
    fn no_blue_green_and_no_burning_no_jump() {
        let reg = Registry::new(vec![&CARD, &RP3, &ANCIENT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RP3"]));
        g.players[0].hand = vec!["BT17-011".into(), "T-ANC".into()];
        g.players[0].deck = vec!["T-RP3".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut yesno = 0;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                yesno += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            yesno, 0,
            "gate fails (no blue/green, no BurningGreymon under) → no jump gate"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT17-011"),
            "stayed Agunimon (no jump)"
        );
        assert!(
            !c.pending_eot_deletes.iter().any(|d| d.iid == 1),
            "no self-delete scheduled"
        );
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SPIRIT_FILL: CardDef = CardDef {
            number: "T-SFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &SPIRIT_TAMER, &SPIRIT_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT17-011".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the spirit line cost 3");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT17-011"),
            "the Hybrid stacked onto the Tamer"
        );
    }

    // Negative: the spirit line names ONE Tamer colour. A Tamer of the OTHER colour this card's
    // printed lines mention must not host it — without this, deleting `SpiritEvolution::color`
    // leaves every test in this file green (the printed line's own colour check is not the same
    // gate, and on a dual-colour card it lets the wrong Tamer through).
    #[test]
    fn spirit_evolution_refuses_the_wrong_tamer_colour() {
        static WRONG_TAMER: CardDef = CardDef {
            number: "T-WTAM",
            name: "Wrong Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static WRONG_FILL: CardDef = CardDef {
            number: "T-WFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn wrong_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &WRONG_TAMER, &WRONG_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(wrong_inst(1, "T-WTAM"));
        g.players[0].hand = vec!["BT17-011".into()];
        g.players[0].deck = vec!["T-WFILL".into(); 6];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "the wrong-colour Tamer offers no line");
        let c = e.committed();
        assert_eq!(c.memory, 10, "no cost was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT17-011"),
            "the hand card stayed put"
        );
    }
}
