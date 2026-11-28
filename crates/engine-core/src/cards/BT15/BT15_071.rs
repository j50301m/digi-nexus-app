//! BT15-071 Loogamon（ルガモン） — digimon / purple·red / Lv.3 / DP 2000 / play 3 / Rookie / Virus / [Dark Animal]·[X Antibody]·[SoC].
//! Digivolve: colors purple·red; cost 1; level 2.
//! Effect: [特殊進化] 〔進化〕特徴に「SoC」を持つLv.2:コスト0
//! 【アタック時】自分の手札を1枚破棄することで、DP3000以下の相手のデジモン1体を消滅させる。このデジモンの進化元に特徴に「SoC」を持つテイマーカードがあるなら、≪1ドロー≫。
//! Inherited: 【アタック終了時】［ターンに1回］メモリーが相手側の1以上なら、メモリー+1。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_071::COST_GATE;
use crate::decision::prompt::catalog::bt15_071::COST_TRASH;
use crate::decision::prompt::catalog::bt15_071::DELETE_PICK;

/// "a Tamer card with the [SoC] trait is in this Digimon's digivolution cards" — scan the carrier's
/// under-cards (every stack position below the top) for a Tamer with the [SoC] rule-trait.
fn has_soc_tamer_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            d.printed_card_type() == CardType::Tamer
                && crate::card_query::catalog::bt15_071::TRAIT_EXACT_1.matches(&d)
        })
    })
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &COST_TRASH,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            let mut ops: Vec<Op> = Vec::new();
            // "delete 1 of your opponent's Digimon with 3000 DP or less" (≤3000 EFFECTIVE DP; may find none —
            // Q2559: the Draw is unaffected). The "may" belongs to the §15-7-2 "by trashing 1 card" cost,
            // gated above; once paid the delete itself is mandatory (§15-1-5), so the pick is forced.
            if let Some(target) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon()
                    .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
                false,
                &DELETE_PICK,
            )? {
                ops.push(Op::Delete { iid: target });
            }
            if ops.is_empty() {
                return draw_with_soc_tamer(ctx);
            }
            Ok(Outcome::then_sequence(ops, |ctx, _| {
                draw_with_soc_tamer(ctx)
            }))
        }
    }),
});

fn draw_with_soc_tamer(ctx: &Ctx) -> RunResult {
    if ctx
        .self_iid
        .clone()
        .clone()
        .is_some_and(|me| has_soc_tamer_under(ctx, me))
    {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

/// inherited `[End of Attack][OPT]`: if the opponent has ≥1 memory, gain 1 memory.
fn inherited_end_of_attack(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if ctx.memory_for(opp) < 1 {
        return Ok(Outcome::Nothing); // "if your opponent has 1 or more memory"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-071",
    name: "ルガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // 2-colour requirement = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[SoC] trait: Cost 0 (colour-agnostic).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["SoC"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】［ターンに1回］",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] If your opponent has 1 or more memory, gain 1 memory.",
                "【アタック終了時】［ターンに1回］メモリーが相手側の1以上なら、メモリー+1。",
                "【攻擊結束時】［每回合1次］若記憶體在對方的1以上，記憶體+1。",
                "【攻击结束时】[每回合1次]若内存值为对方的1或更多，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By trashing 1 card in your hand, delete 1 of your opponent's Digimon with 3000 DP or less. If a Tamer card with the [SoC] trait is in this Digimon's digivolution cards, ＜Draw 1＞.",
                "【アタック時】自分の手札を1枚破棄することで、DP3000以下の相手のデジモン1体を消滅させる。このデジモンの進化元に特徴に「SoC」を持つテイマーカードがあるなら、≪1ドロー≫。",
                "【攻擊時】廢除我方手牌1張，並消滅對方1隻DP值3000以下的數碼寶貝。若此數碼寶貝的進化元中有擁有「SoC」特徵的馴獸師卡，《1抽》。",
                "【攻击时】可丢弃我方的1张手牌，并消灭对方1只DP不高于3000的数码宝贝。若此数码宝贝的进化源中存在拥有“SoC”特征的驯兽师卡牌，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_end_of_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOC_TAMER: CardDef = CardDef {
        number: "T-ST",
        name: "SocTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OSM",
        name: "OppSmallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000), // ≤3000 → deletable
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OBG",
        name: "OppBigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000), // > 3000 → not deletable
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SEC_TAMER: CardDef = CardDef {
        number: "T-SEC",
        name: "SecTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    };
    // A ＜Blitz＞ carrier: the only attacker allowed to swing once memory has crossed to the opponent's
    // side (§16-16), so the [End of Attack] "opponent has ≥1 memory" condition can be exercised.

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn digivolve_lines_two_colour_plus_soc() {
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "two colour OR lines + the [SoC] special line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits.contains(&"SoC") && r.cost == 0),
            "the [SoC] special line is cost 0"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "[X Antibody] canonical trait is hyphenated"
        );
    }

    // [When Attacking]: trash 1 → delete a ≤3000 opponent; with a [SoC] Tamer under, ＜Draw 1＞ too.
    #[test]
    fn when_attacking_deletes_and_draws_with_soc_tamer() {
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        // Loogamon attacker WITH a [SoC] Tamer in its digivolution cards.
        g.players[0]
            .battle
            .push(inst(1, &["T-ST", "BT15-071"], false));
        g.players[0].hand = vec!["BT15-071".into()];
        g.players[0].deck = vec!["BT15-071".into(); 2];
        let mut small = inst(2, &["T-OSM"], true); // a suspended ≤3000 target so an attack is legal
        small.suspended = true;
        g.players[1].battle.push(small);
        g.players[1].battle.push(inst(3, &["T-OBG"], false));
        let hand_before = 1usize; // after trashing the pitch, before the draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        let mut delete_offered = Vec::new();
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the optional "by trashing" cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash cost
                DecisionKind::ChooseDigimon { options, .. } => {
                    delete_offered = options.clone();
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let _ = hand_before;
        let c = e.committed();
        assert!(
            delete_offered.contains(&2) && !delete_offered.contains(&3),
            "only ≤3000 offered"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the ≤3000 opponent was deleted"
        );
        // ＜Draw 1＞ from the [SoC] Tamer clause: hand had only the pitch (trashed) then drew 1.
        assert!(
            !c.players[0].hand.is_empty(),
            "drew 1 from the [SoC] Tamer clause"
        );
    }

    // Q2559: ＜Draw 1＞ fires even when no ≤3000 opponent Digimon exists (delete finds no target).
    #[test]
    fn draw_fires_without_a_deletable_target() {
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-ST", "BT15-071"], false));
        g.players[0].hand = vec!["BT15-071".into()];
        g.players[0].deck = vec!["BT15-071".into(); 2];
        g.players[1].battle.push(inst(3, &["T-OBG"], false)); // only a >3000 target (not deletable)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|c| c == "BT15-071"));
        assert!(c.players[0].hand.iter().any(|c| c == "BT15-071"));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the >3000 opponent survives"
        );
        assert!(
            !c.players[0].hand.is_empty(),
            "Q2559: ＜Draw 1＞ still fired (no deletable target)"
        );
    }

    // Q2558: empty hand → the cost can't be paid, so NOTHING happens (no delete, no Draw).
    #[test]
    fn empty_hand_skips_whole_effect() {
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-ST", "BT15-071"], false));
        g.players[0].hand = vec![]; // empty hand → no cost
        g.players[0].deck = vec!["BT15-071".into(); 2];
        let mut small = inst(2, &["T-OSM"], true);
        small.suspended = true;
        g.players[1].battle.push(small);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "no delete (cost unpayable, Q2558)"
        );
        assert!(
            c.players[0].deck.len() == 2,
            "no Draw (cost unpayable, Q2558)"
        );
    }

    // §15-7-4: the "by trashing" cost is OPTIONAL — declining the gate (with a non-empty hand) does
    // NOTHING (no trash, no delete, no Draw). Revert-proof for the optional gate: without the gate the
    // trash would be forced and the hand card would leave.
    #[test]
    fn may_decline_the_trash_cost() {
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-ST", "BT15-071"], false));
        g.players[0].hand = vec!["BT15-071".into()]; // a payable cost card — but we decline
        g.players[0].deck = vec!["BT15-071".into(); 2];
        let mut small = inst(2, &["T-OSM"], true);
        small.suspended = true;
        g.players[1].battle.push(small);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the optional cost
                // Only reachable if the gate is gone (revert): then the forced trash WOULD fire and the
                // assertions below fail — making this test revert-proof for the optional gate.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT15-071"),
            "declined → the hand card stays"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "declined → no delete"
        );
        assert_eq!(c.players[0].deck.len(), 2, "declined → no Draw");
    }

    // inherited [End of Attack]: opponent ≥1 memory → gain 1 memory.
    #[test]
    fn inherited_end_of_attack_gains_memory() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt5_017::CARD,
            &crate::cards::card_bt5_019::CARD,
            &SEC_TAMER,
        ]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["BT15-071", "BT5-017"], false));
        g.players[0].hand = vec!["BT5-019".into()];
        g.players[0].deck = vec!["T-SEC".into(); 2];
        g.players[1].deck = vec!["T-SEC".into(); 2];
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        e.answer_choice(Answer::Number(2));
        let d = e.decision().expect("Blitz target choice");
        let DecisionKind::ChooseMode { labels, .. } = &d.kind else {
            panic!("{d:?}")
        };
        let player = labels.iter().position(|l| l.en == "player").unwrap();
        e.answer_choice(Answer::Number(player as i32));
        assert!(e.decision().is_none());
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 0);
        assert_eq!(c.memory, 0);
        assert_eq!(c.turn, 0);
    }

    // Once the §15-7-2 "by trashing 1 card in your hand" cost is paid, "delete 1 of your
    // opponent's Digimon with 3000 DP or less" is mandatory (§15-1-5): the window is forced.
    #[test]
    fn the_delete_window_is_forced_once_the_cost_is_paid() {
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-ST", "BT15-071"], false));
        g.players[0].hand = vec!["BT15-071".into()];
        g.players[0].deck = vec!["BT15-071".into(); 2];
        g.players[1].battle.push(inst(2, &["T-OSM"], true));
        g.players[1].battle.push(inst(3, &["T-OSM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut window = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    if window.is_none() {
                        window = Some((min, max));
                        assert_eq!(
                            e.answer_choice(Answer::Iids(vec![])),
                            StepResult::AwaitDecision,
                            "refusing the mandatory delete must re-ask, not resolve"
                        );
                    }
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(window, Some((1, 1)), "min 1: the delete can't be declined");
    }
}
