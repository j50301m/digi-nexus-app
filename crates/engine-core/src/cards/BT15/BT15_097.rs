//! BT15-097 Ultimate Slicer（アルティメットスライサー） — Option / Black / play 5
//! [Effect]
//!   [Main] By trashing 1 Digimon card with the [Machine], [Cyborg] or [SoC] trait in your hand,
//!     delete 1 of your opponent's Digimon or Tamers with the lowest play cost.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect.
//! Q&A: Q2594 — "lowest play cost" is taken across ALL the opponent's Digimon AND Tamers together
//!   (a Tamer is only deletable if it is the overall minimum; a cheaper Digimon would be chosen first).
//!
//! Whole-card ownership: `[Main]` (`ActiveAt::Hand`) and `[Security]` share one body.
//! - The §15-7 cost: trash 1 [Machine]/[Cyborg]/[SoC] Digimon from hand ("[Machine] trait" etc. =
//!   `base_traits`/`digi_types`, NOT an attribute). A labeled yes/no gate (offered only when such
//!   a hand card exists), then a mandatory labeled hand pick → `Op::TrashFromHand`. Decline / no card
//!   ⇒ the delete (the "then") does not happen.
//! - Once paid: delete 1 opponent Digimon-or-Tamer with the LOWEST play cost (Q2594) — the AND-only
//!   `Filter` can't express "Digimon OR Tamer", so a hand-built iid list (BT12-057 idiom), filtered to
//!   the minimum CURRENT play cost among the opponent's field Digimon + Tamers.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_097::COST_GATE;
use crate::decision::prompt::catalog::bt15_097::DELETE_PICK;
use crate::decision::prompt::catalog::bt15_097::TRASH_PICK;

/// A Digimon card with [Machine]/[Cyborg]/[SoC] in its traits (the §15-7 hand-trash candidate).
fn machine_cyborg_soc_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt15_097::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt15_097::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt15_097::TRAIT_EXACT_3.matches(&d))
}

/// Whether `def`'s top is a field Digimon (incl. DigiEgg) OR a Tamer.
fn is_digimon_or_tamer(def: &FieldCard<'_>) -> bool {
    def.is_digimon() || def.is_tamer()
}

static MAIN_BODY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| machine_cyborg_soc_digimon(d),
        count: CostCardCount::Exact(1),
        auto_single: true,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;
        {
            let mut ops: Vec<Op> = Vec::new();
            // "delete 1 of your opponent's Digimon or Tamers with the LOWEST play cost." (Q2594: across both.)
            let opp = 1 - p;
            let field: Vec<(Iid, CardNumber<i32>)> = ctx
                .game
                .battle(opp)
                .filter_map(|i| {
                    let def = top_card_def(ctx.game, ctx.registry, i.iid())?;
                    // Ruling 56 / Q843: only a card that HAS a play cost is in the comparison —
                    // a cost-less one is never "the lowest play cost" and never drags it to 0.
                    let cost = def.play_cost();
                    is_digimon_or_tamer(&def).then_some((i.iid(), cost))
                })
                .collect();
            let min_cost = CardNumber::lowest(field.iter().map(|(_, cost)| *cost));
            if min_cost.exists() {
                let lowest: Vec<Iid> = field
                    .into_iter()
                    .filter(|(_, cost)| *cost == min_cost)
                    .map(|(iid, _)| iid)
                    .collect();
                if let Some(target) = ctx
                    .pick_from_iids_prompt(lowest, 1, 1, &DELETE_PICK)?
                    .into_iter()
                    .next()
                {
                    ops.push(Op::Delete { iid: target });
                }
            }
            Ok(ops_or_nothing(ops))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT15-097",
    name: "アルティメットスライサー",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(5),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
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
                "[Main] By trashing 1 Digimon card with the [Machine], [Cyborg] or [SoC] trait in your hand, delete 1 of your opponent's Digimon or Tamers with the lowest play cost.",
                "【メイン】自分の手札から、特徴に「マシーン型」/「サイボーグ型」/「SoC」を持つデジモンカード1枚を破棄することで、最も登場コストの低い相手のデジモン/テイマー1体を消滅させる。",
                "【主要】從我方手牌中，廢除1張擁有「機械型」/「生化型」/「SoC」特徴的數碼寶貝卡，並消滅對方1隻登場消耗值最低的數碼寶貝/馴獸師。",
                "【主要】可从我方的手牌中，丢弃1张拥有“机械型”/“改造型”/“SoC”特征的数码宝贝卡牌，并消灭对方1只登场费用最低的数码宝贝/驯兽师。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_BODY_STAGES,
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN_BODY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MACHINE_HAND: CardDef = CardDef {
        number: "T-MACH",
        name: "マッハモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static BLACK3: CardDef = CardDef {
        number: "T-B3",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent: a cost-3 Digimon and a cost-4 Tamer — Q2594: only the cost-3 Digimon is deletable.
    static FOE_DIGI_C3: CardDef = CardDef {
        number: "T-FD3",
        name: "Foedigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_TAMER_C4: CardDef = CardDef {
        number: "T-FT4",
        name: "Foetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: trash a Machine Digimon → delete the opponent's lowest-cost card. Q2594: the cost-4
    // Tamer is NOT a legal target while a cost-3 Digimon exists.
    #[test]
    fn trashes_machine_and_deletes_lowest_cost() {
        let reg = Registry::new(vec![&CARD, &MACHINE_HAND, &FOE_DIGI_C3, &FOE_TAMER_C4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-MACH")); // black §4-22 (also a hand copy below)
        g.players[0].hand = vec!["BT15-097".into(), "T-MACH".into()];
        g.players[1].battle.push(inst(10, "T-FD3")); // cost-3 Digimon (the minimum)
        g.players[1].battle.push(inst(11, "T-FT4")); // cost-4 Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min.max(1))).collect()))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the cost-3 Digimon (Q2594)"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MACH"),
            "the Machine Digimon was trashed (cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-3 Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-4 Tamer survives"
        );
    }

    // [Security]: activate this card's [Main] effect (shares the same handler as [Main]).
    #[test]
    fn security_activates_main_delete() {
        let reg = Registry::new(vec![&CARD, &MACHINE_HAND, &FOE_DIGI_C3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FD3")); // attacker, cost-3 — the (only) minimum
        g.players[0].hand = vec!["T-MACH".into()]; // pays the §15-7 cost
        g.players[0].security = vec!["BT15-097".into()];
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
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min.max(1))).collect()))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MACH"),
            "the Machine Digimon was trashed (cost) via the [Security] activation"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker (lowest cost) deleted"
        );
    }

    // [Main]: no [Machine]/[Cyborg]/[SoC] in hand → the cost can't be paid → nothing happens (no gate).
    #[test]
    fn no_machine_in_hand_no_effect() {
        let reg = Registry::new(vec![&CARD, &BLACK3, &FOE_DIGI_C3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-B3"));
        g.players[0].hand = vec!["BT15-097".into(), "T-B3".into()]; // no Machine/Cyborg/SoC
        g.players[1].battle.push(inst(10, "T-FD3"));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::Idle, "no decision: the cost is unpayable");
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no deletion (cost unpaid)"
        );
    }

    // A Tamer IS deletable when it is the overall minimum (no cheaper Digimon present).
    #[test]
    fn tamer_deletable_when_it_is_the_minimum() {
        let reg = Registry::new(vec![&CARD, &MACHINE_HAND, &FOE_TAMER_C4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-MACH"));
        g.players[0].hand = vec!["BT15-097".into(), "T-MACH".into()];
        g.players[1].battle.push(inst(11, "T-FT4")); // the ONLY opponent field card → the minimum
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min.max(1))).collect()))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&11),
                        "the Tamer is the minimum → deletable"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the lowest-cost Tamer deleted"
        );
    }

    // Regression: "the lowest play cost" compares CURRENT play costs (N2, Q2647 — a
    // `Modifier::PlayCost` on the instance folds in). The printed-4 Tamer under a −2 buff costs 2
    // NOW, below the printed-3 Digimon — it alone is the candidate. (The printed read offered the
    // Digimon.)
    #[test]
    fn delete_candidate_is_the_lowest_current_cost() {
        let reg = Registry::new(vec![&CARD, &MACHINE_HAND, &FOE_DIGI_C3, &FOE_TAMER_C4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-MACH"));
        g.players[0].hand = vec!["BT15-097".into(), "T-MACH".into()];
        g.players[1].battle.push(inst(10, "T-FD3")); // printed 3
        let mut tamer = inst(11, "T-FT4"); // printed 4
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-2),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(tamer);
        let mut e = Engine::new(g, &reg);
        let mut asked = false;
        act_scripted_with(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0]),
                Answer::Iids(vec![11]),
            ],
            |d| {
                if let DecisionKind::ChooseDigimon { options, .. } = &d.kind {
                    asked = true;
                    assert_eq!(options, &vec![11], "cost 4 − 2 = 2 NOW is the sole lowest");
                }
            },
        );
        assert!(asked, "the delete pick was offered");
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "the current-lowest was deleted"
        );
    }
}
