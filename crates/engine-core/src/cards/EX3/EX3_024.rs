//! EX3-024 Slayerdramon（スレイヤードラモン） — Blue Digimon, Lv.6, DP 12000, play cost 12, Mega, [Dragonkin], Vaccine, rarity SR.
//! Digivolve: (printed) Blue/Green Lv.5, cost 4 (§4-24 OR → two single-colour lines);
//!            (special)  [Digivolve]3 from [Wingdramon] or [Groundramon].
//! Effect: [All Turns][Once Per Turn] When this Digimon becomes suspended, unsuspend it.
//!         [Start of Opponent's Main Phase] By suspending 1 of your Digimon with [Dramon] or
//!         [Examon] in its name, 1 of your opponent's Digimon must attack.
//! Inherited: [Start of Opponent's Main Phase] By suspending 1 of your Digimon with [Dramon] or
//!            [Examon] in its name, 1 of your opponent's Digimon must attack.
//! Security: (none)
//!
//! References: Q3395, Q3397, Q3398.

use crate::card_query::catalog::ex3_024 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_024::ATTACKER_PICK;
use crate::decision::prompt::catalog::ex3_024::FORCE_GATE;
use crate::decision::prompt::catalog::ex3_024::SUSPEND_PICK;

fn unsuspend_self(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Digimon becomes suspended"
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

/// M2: `[Start of Opponent's Main Phase]` — pay by suspending a [Dramon]/[Examon] of
/// yours, then the OPPONENT chooses which of their Digimon must attack.
const OPP_MAIN_FORCE_ATTACK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&FORCE_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            // Cost candidates: your Digimon whose name contains [Dramon] or [Examon].
            let cost_cands: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| {
                    ctx.matches_name(iid, &query::PRINTED_1)
                        || ctx.matches_name(iid, &query::PRINTED_2)
                })
                .collect();
            if cost_cands.is_empty() {
                return Vec::new(); // the cost can't be paid
            }
            // Optional cost-bearing trigger ("by suspending …") — a labeled yes/no gate.
            cost_cands
        },
        prompt: &SUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let opp = 1 - ctx.controller;

        let mut ops: Vec<Op> = Vec::new();
        // The OPPONENT chooses which of THEIR Digimon must attack (Q3395). Q3397: a "can't attack" pick
        // is legal but performs no attack — `Op::ForceAttack` handles that. Q3398: no opponent Digimon →
        // the cost is still paid, no attacker chosen.
        let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
        if !opp_digimon.is_empty()
            && let Some(attacker) = ctx
                .pick_from_iids_for_prompt(opp, opp_digimon, 1, 1, &ATTACKER_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::ForceAttack {
                attacker,
                end_of_turn: false,
                suspend: true,
                digimon_only: false,
            });
        }
        Ok(ops_or_nothing(ops))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX3-024",
    name: "スレイヤードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Printed Blue/Green Lv.5 cost 4 = §4-24 colour OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // Special: [Digivolve]3 from [Wingdramon] or [Groundramon] — two BARE brackets, so two
        // §2-3-1-2 EXACT name lines (`name_exact`,), not the contains field.
        DigivolveReq {
            cost: 3,
            name_exact: Some("ウイングドラモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 3,
            name_exact: Some("グラウンドラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When this Digimon becomes suspended, unsuspend it.",
                "【お互いのターン】［ターンに1回］このデジモンがレストしたとき、このデジモンをアクティブにする。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，將此數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Opponent's Main Phase]",
                "【相手のメインフェイズ開始時】",
                "【對方主要階段開始時】",
                "【对方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Opponent's Main Phase] By suspending 1 of your Digimon with [Dramon] or [Examon] in its name, 1 of your opponent's Digimon must attack.",
                "【相手のメインフェイズ開始時】名称に「ドラモン」か「エグザモン」を含む自分のデジモン1体をレストさせることで、相手は、相手のデジモン1体をアタックさせる。",
                "【對方主要階段開始時】使我方1隻名稱包含「龍獸」或「艾克薩獸」的數碼寶貝休息，對方使對方1隻數碼寶貝進行攻擊。",
                "【对方的主要阶段开始时】可将我方1只名称中包含“龙兽”或“艾可萨兽”的数码宝贝转换为休息状态，并使对方用其1只数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Start of Opponent's Main Phase]",
                "【相手のメインフェイズ開始時】",
                "【對方主要階段開始時】",
                "【对方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Opponent's Main Phase] By suspending 1 of your Digimon with [Dramon] or [Examon] in its name,1 of your opponent's Digimon must attack.",
                "【相手のメインフェイズ開始時】名称に「ドラモン」か「エグザモン」を含む自分のデジモン1体をレストさせることで、相手は、相手のデジモン1体をアタックさせる。",
                "【對方主要階段開始時】使我方1隻名稱包含「龍獸」或「艾克薩獸」的數碼寶貝休息，對方使對方1隻數碼寶貝進行攻擊。",
                "【对方的主要阶段开始时】可将我方1只名称中包含“龙兽”或“艾可萨兽”的数码宝贝转换为休息状态，并使对方用其1只数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| unsuspend_self(ctx),
            },
        ),
        Effect::staged(
            When::StartOfOpponentMainPhase,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &OPP_MAIN_FORCE_ATTACK_STAGES,
            },
        ),
        Effect::staged(
            When::StartOfOpponentMainPhase,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &OPP_MAIN_FORCE_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WING: CardDef = CardDef {
        number: "T-WING",
        name: "ウイングドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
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

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // Box coverage: the INHERITED [Start of Opponent's Main Phase] (effect[2]) — the
    // same M2 body, live when Slayerdramon is BURIED under another [Dramon]-named Digimon (the
    // sibling test only ever exercises effect[1], Slayerdramon as the active top).
    #[test]
    fn inherited_m2_start_of_opponent_main_forces_attack() {
        let reg = Registry::new(vec![&CARD, &WING, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Breeding;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["EX3-024", "T-WING"], false)]; // buried → inherited box live
        g.players[1].battle = vec![inst(9, &["T-FOE"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(1);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "the inherited M2 box fired and offered its cost gate"
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "the opponent's chosen Digimon was forced to attack (suspended on declaration)"
        );
    }

    // M2 [Start of Opponent's Main Phase]: on p1's turn, p0's Slayerdramon suspends itself (a
    // [Dramon]) as the cost, then the OPPONENT (p1) chooses one of THEIR Digimon to force-attack.
    // The self-suspend then unsuspends via the [All Turns] box.
    #[test]
    fn m2_start_of_opponent_main_forces_attack() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn → p0 (Slayerdramon owner) is the NON-turn player
        g.phase = Phase::Breeding; // AdvancePhase → Main fires StartOfOpponentMainPhase
        g.turn_count = 5;
        g.memory = -3; // p1-signed: on p1's side so p1's turn is live (the forced attack is legal)
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["EX3-024"], false)];
        g.players[1].battle = vec![inst(9, &["T-FOE"], false)]; // p1's attacker candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // pay the cost
                }
                // The cost pick (p0's [Dramon] to suspend) and the opponent's attacker pick.
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(1);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "the M2 [Start of Opponent's Main Phase] box fired and offered its cost gate"
        );
        let c = e.committed();
        // Slayerdramon suspended itself as the cost, then unsuspended via its [All Turns] box.
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Slayerdramon self-suspended for the cost, then unsuspended itself"
        );
        // The opponent's forced attacker (iid 9) suspended on its forced attack declaration.
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "the opponent's chosen Digimon was forced to attack (suspended on declaration)"
        );
    }
    /// The `[Special Digivolution Condition]` bracket is BARE, so it is a §2-3-1-2 EXACT
    /// name (`name_exact`), never the §2-3-1-3 "in its name" contains field. No shipped card contains [Wingdramon]/[Groundramon] today, so the fixture is synthetic — the
    /// criterion is still the printed one, and the pool is not a rule.
    ///
    /// Both fixtures are off-colour and off-level for the printed line, so the special line is the
    /// only one that can accept them — which is what makes the second assertion mean "the name
    /// criterion rejected it" and not "some other line happened not to match".
    #[test]
    fn special_line_reads_an_exact_name_not_a_contains() {
        static EXACT_SRC: CardDef = CardDef {
            number: "T-EX",
            name: "ウイングドラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static CONTAINS_SRC: CardDef = CardDef {
            number: "T-CT",
            name: "ウイングドラモン Zwart",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EXACT_SRC, &CONTAINS_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-EX"], false));
        g.players[0].battle.push(inst(2, &["T-CT"], false));
        g.players[0].hand = vec!["EX3-024".into()];
        g.players[0].deck = vec!["T-EX".into(), "T-EX".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "an exact [Wingdramon] satisfies the bare bracket"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "[Wingdramon Zwart] only CONTAINS the bracketed name, so no line accepts it"
        );
    }
}
