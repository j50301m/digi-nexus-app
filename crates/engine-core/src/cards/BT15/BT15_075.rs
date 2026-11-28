//! BT15-075 Loogarmon（ルガルモン） — Digimon / Purple,Red / Lv.4 / DP 5000 / play 5 / digivolve Purple,Red 3 from
//!   Lv.3 / Champion / Virus / [Dark Animal]/[X Antibody]/[SoC].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[SoC] trait: Cost 2
//!         [When Digivolving] [When Attacking] By trashing 1 card in your hand, this Digimon gets +2000
//!           DP for the turn. If a Tamer card with the [SoC] trait is in this Digimon's digivolution
//!           cards, ＜Draw 1＞.
//! Inherited: [End of Attack] [Once Per Turn] If your opponent has 1 or more memory, gain 1 memory.
//! Security: (none)
//! Q&A: Q2564 — the "if a [SoC] Tamer is in this Digimon's digivolution cards, ＜Draw 1＞" clause can
//!   activate ONLY if you perform the "by trashing 1 card in your hand, this Digimon gets +2000 DP for
//!   the turn" cost (the §15-7 "by X" rule — no cost, no rest).
//!
//! - digivolve: the printed Purple,Red cost-3 line is a 2-COLOUR requirement = TWO single-colour OR
//!   lines (Purple Lv.3 cost 3 / Red Lv.3 cost 3). PLUS the [Special Digivolution Condition]: any Lv.3
//!   with the [SoC] trait, cost 2 (colour-agnostic).
//!
//! - effect[0]/[1] same body on both timings (`[When Digivolving]` + `[When Attacking]`): §15-7 cost =
//!   trash 1 hand card (fail-closed if hand empty — Q2564). Once paid: +2000 DP to THIS Digimon for the
//!   turn, then if a [SoC]-trait TAMER sits among its digivolution cards, ＜Draw 1＞.
//!
//! - inherited `[End of Attack][OPT]`: if the opponent has ≥1 memory, gain 1 memory (LooDmon line).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_075::COST_GATE;
use crate::decision::prompt::catalog::bt15_075::COST_TRASH;

/// "a Tamer card with the [SoC] trait is in this Digimon's digivolution cards" — scan the carrier's
/// under-cards (every stack position below the top) for a Tamer with the [SoC] rule-trait.
fn has_soc_tamer_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            d.printed_card_type() == CardType::Tamer
                && crate::card_query::catalog::bt15_075::TRAIT_EXACT_1.matches(&d)
        })
    })
}

static BUFF_AND_MAYBE_DRAW_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &COST_TRASH,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::then_sequence(
                    vec![Op::ModifyDp {
                        iid: me.clone(),
                        delta: 2000,
                        duration: Duration::ThisTurn,
                    }],
                    move |ctx, _| {
                        Ok(if has_soc_tamer_under(ctx, me) {
                            Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }])
                        } else {
                            Outcome::Nothing
                        })
                    },
                ))
            }
        }),
    }),
};

/// inherited `[End of Attack][OPT]`: if the opponent has ≥1 memory, gain 1 memory.
fn inherited_end_of_attack(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if ctx.memory_for(opp) < 1 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-075",
    name: "ルガルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // 2-colour requirement = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[SoC] trait: Cost 2 (colour-agnostic).
        DigivolveReq {
            level: Some(3),
            cost: 2,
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
            registrations: &[2],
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
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] By trashing 1 card in your hand, this Digimon gets +2000 DP for the turn. If a Tamer card with the [SoC] trait is in this Digimon's digivolution cards, ＜Draw 1＞.",
                "【進化時】【アタック時】自分の手札を1枚破棄することで、ターン終了まで、このデジモンをDP+2000。このデジモンの進化元に特徴に「SoC」を持つテイマーカードがあるなら、≪1ドロー≫。",
                "【進化時】【攻擊時】廢除我方手牌1張，並在回合結束前，此數碼寶貝的DP值+2000。若此數碼寶貝的進化元中有擁有「SoC」特徵的馴獸師卡，《1抽》。",
                "【进化时】【攻击时】可丢弃我方的1张手牌，直到回合结束为止，此数码宝贝的DP+2000。若此数码宝贝的进化源中存在拥有“SoC”特征的驯兽师卡牌，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &BUFF_AND_MAYBE_DRAW_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &BUFF_AND_MAYBE_DRAW_STAGES,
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
    static SOC3: CardDef = CardDef {
        number: "T-SOC3",
        name: "Soc3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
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
                .any(|r| r.traits.contains(&"SoC") && r.cost == 2),
            "the [SoC] special line is cost 2"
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

    // [When Digivolving]: trash 1 → +2000 DP; with a [SoC] Tamer under, ＜Draw 1＞ too.
    #[test]
    fn when_digivolving_buffs_and_draws_with_soc_tamer() {
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &SOC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // Source = a [SoC] Lv.3 with a [SoC] Tamer already in its stack (so after digivolve the Tamer
        // is one of Loogarmon's digivolution cards).
        g.players[0].battle.push(inst(1, &["T-ST", "T-SOC3"]));
        g.players[0].hand = vec!["BT15-075".into(), "T-SOC3".into()];
        g.players[0].deck = vec!["T-ST".into(), "T-ST".into()];
        let deck_before = 2usize;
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash the pitch
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000 + 2000,
            "+2000 DP for the turn"
        );
        // §8-1-3 draw (1) + the [SoC] Tamer ＜Draw 1＞ (1) = 2 drawn → deck shrinks by 2.
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 2,
            "digivolve draw + ＜Draw 1＞ from the [SoC] Tamer"
        );
    }

    // Q2564: empty hand → cost unpayable → no +2000 DP, no Draw.
    #[test]
    fn empty_hand_skips_buff_and_draw() {
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &SOC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-ST", "BT15-075"])); // Loogarmon already in play
        g.players[0].hand = vec![]; // empty hand
        g.players[0].deck = vec!["T-ST".into(); 2];
        g.players[1].security = vec!["T-SOC3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000,
            "no +2000 DP (cost unpayable, Q2564)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "no ＜Draw 1＞ (cost unpayable, Q2564)"
        );
    }

    // No [SoC] Tamer under → buff applies but NO Draw.
    #[test]
    fn buff_without_soc_tamer_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &SOC3, &SOC_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SOC3", "BT15-075"])); // no Tamer under
        g.players[0].hand = vec!["T-SOC3".into()];
        g.players[0].deck = vec!["T-ST".into(); 2];
        g.players[1].security = vec!["T-SOC3".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the optional "by trashing" cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000 + 2000,
            "+2000 DP applied"
        );
        assert_eq!(c.players[0].deck.len(), 2, "no Draw (no [SoC] Tamer under)");
    }

    // A host whose OWN `[When Attacking]` (self-trigger, on the SAME attacking instance) hands the
    // opponent memory DURING the attack — declaring the attack only needs memory on the attacker's
    // OWN side (§16-16), so the shift must happen mid-resolution, not at setup, to leave memory on
    // the opponent's side by the time `[End of Attack]` reads it.
    static HOST75: CardDef = CardDef {
        number: "T-HOST75",
        name: "Hostmon75",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: 1 - ctx.controller,
                            delta: 6,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP75: CardDef = CardDef {
        number: "T-OPP75",
        name: "Oppmon75",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Inherited [End of Attack][OPT]: if the opponent has ≥1 memory, gain 1 memory. Loogarmon must be
    // BURIED under a top card for the inherited box to be live.
    #[test]
    fn inherited_end_of_attack_gains_memory_when_opp_has_memory() {
        let reg = Registry::new(vec![&CARD, &HOST75, &OPP75]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5; // on the attacker's OWN side (p0) — legal to declare (§16-16)
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT15-075", "T-HOST75"]));
        g.players[1].battle.push(inst(10, &["T-OPP75"]));
        // A non-empty security stack avoids the §11-5-1-2 zero-security instant-win short circuit,
        // so the attack runs its normal end-of-attack tail.
        g.players[1].security = vec![SecCard::down("T-OPP75".into())];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // 5 (start) − 6 (the host's mid-attack memory hand-off) + 1 (the inherited gain, since the
        // opponent now has ≥1) = 0.
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 6 + 1,
            "the inherited [End of Attack] box gained 1 memory once the opponent had ≥1"
        );
    }

    // §15-7-4: the "by trashing" cost is OPTIONAL — declining the gate does NOTHING (no trash, no
    // +2000). Revert-proof for the optional gate (without it the trash would be forced).
    #[test]
    fn may_decline_the_trash_cost() {
        let reg = Registry::new(vec![&CARD, &SOC3, &SOC_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SOC3", "BT15-075"]));
        g.players[0].hand = vec!["T-SOC3".into()]; // a payable cost — but we decline
        g.players[1].security = vec!["T-SOC3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the optional cost
                // Only reachable if the gate is gone (revert): the forced trash would then fire and the
                // assertions below fail — making this test revert-proof for the optional gate.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000,
            "declined → no +2000 DP"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SOC3"),
            "declined → the hand card stays"
        );
    }
}
