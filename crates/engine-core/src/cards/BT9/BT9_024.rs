//! BT9-024 Garurumon (X Antibody)（ガルルモンX抗体） — Blue Digimon, Lv.4, DP 6000, play cost 5, Champion,
//! [Beast]/[X Antibody], Vaccine.
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Garurumon]
//! Inherited: [All Turns] When this Digimon has [Garurumon] or [Omnimon] in its name and would be
//!         deleted in battle, you may trash 2 cards of the same level in this Digimon's digivolution
//!         cards to prevent that deletion.
//! Security: (none)
//!
//! References: Q1825, Q1826, Q2006, §15-7-2, §15-8-5, §2-3-1-3.

use crate::card_query::catalog::bt9_024 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_024::LEVEL_PICK;
use crate::decision::prompt::catalog::bt9_024::PAIR_PICK;
use crate::decision::prompt::catalog::bt9_024::PREVENT_GATE;

static INHERITED_WOULD_BE_DELETED_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, cause } = ctx.event.clone() else {
            return false;
        };
        if cause != Cause::Battle {
            return false; // "would be deleted IN BATTLE"
        }
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // `When::WouldBeDeleted` is subject-keyed (the deleted instance), so iid == host; guard anyway.
        if iid != host {
            return false;
        }
        // "When THIS Digimon (the carrier) has [Garurumon] or [Omnimon] in its name".
        let name_ok = top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| {
            d.matches_name(&query::NAME_CONTAINS_GARURUMON)
                || d.matches_name(&query::NAME_CONTAINS_OMNIMON)
        });
        if !name_ok {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashSameLevelPair {
            host: CostPlacementHost::This,
            level_prompt: &LEVEL_PICK,
            pair_prompt: &PAIR_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-024",
    name: "ガルルモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Garurumon].
        DigivolveReq {
            cost: 0,
            name_exact: Some("ガルルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns]",
            "【お互いのターン】",
            "【雙方回合】",
            "【双方的回合】",
        )),
        text: PromptText::new(
            "[All Turns] When this Digimon has [Garurumon] or [Omnimon] in its name and would be deleted in battle, you may trash 2 cards of the same level in this Digimon's digivolution cards to prevent that deletion.",
            "【お互いのターン】名称に「ガルルモン」か「オメガモン」を含むこのデジモンがバトルで消滅するとき、このデジモンの進化元から、Lv.の同じカード2枚を破棄することで、消滅しない。",
            "【雙方回合】名稱包含「加魯魯獸」或「奧米加獸」的此數碼寶貝在對戰中即將消滅時，從此數碼寶貝的進化元中，廢除2張相同Lv.的卡片，即不會消滅。",
            "【双方的回合】当名称中包含“加鲁鲁兽”或“奥米加兽”的此数码宝贝通过战斗将要被消灭时，可丢弃此数码宝贝进化源中2张Lv.相同的卡牌，并使此数码宝贝不会被消灭。",
        ),
    }],
    effects: &[Effect::staged(
        When::WouldBeDeleted,
        StagedEffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            stages: &INHERITED_WOULD_BE_DELETED_PREVENT_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier NAMED Garurumon-something (so the inherited name gate passes), with two Lv.4 under-
    // cards available to pay the same-level cost.
    static GARURU_TOP: CardDef = CardDef {
        number: "T-GTOP",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A non-Garurumon/Omnimon top — the name gate fails.
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PTOP",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV4A: CardDef = CardDef {
        number: "T-L4A",
        name: "Lv4amon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // The inherited box prevents a battle deletion by trashing 2 same-level (Lv.4) under-cards.
    #[test]
    fn prevents_battle_deletion_by_trashing_two_same_level() {
        let reg = Registry::new(vec![&CARD, &GARURU_TOP, &LV4A, &LV3, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks p0's WereGarurumon
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        // p0's stack (bottom→top): two Lv.4 (Garurumon X + another Lv.4), a Lv.3, then the Garurumon top.
        // indices: 0=BT9-024(Lv4), 1=LV4A(Lv4), 2=LV3, 3=GARURU_TOP(top).
        g.players[0]
            .battle
            .push(stack_of(1, &["BT9-024", "T-L4A", "T-L3", "T-GTOP"], true));
        g.players[1].battle.push(stack_of(10, &["T-BIG"], false)); // 15000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        for _ in 0..16 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { options, .. } => {
                    assert_eq!(options, ["BT9-024", "T-L4A", "T-L3"]);
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "WereGarurumon survived (the prevent was paid)"
        );
        // 2 of its under-cards were trashed.
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-L4A"),
            "a Lv.4 under-card trashed"
        );
    }

    // Drives the Tactimon board: every yes/no (the prevent gate, Tactimon's redirect gate) is
    // yes; the pair pick takes both Lv.4 under-cards; Tactimon's own "choose up to N of this
    // card's digivolution cards" (Q2005) takes all it offers.
    fn drive_with_tactimon(e: &mut Engine, mut r: StepResult) {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { options, .. } => {
                    assert_eq!(options, ["BT9-024", "T-L4A", "T-L3"]);
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseCards { options, max, .. } => {
                    let n = (max as usize).min(options.len());
                    e.answer_choice(Answer::Indices((0..n).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the engine settled");
    }

    // §15-7-2 / Q2006: p0 also controls a BT10-084 Tactimon ([Opponent's Turn]: it may
    // trash ITS digivolution cards instead). With only ONE digivolution card Tactimon supplies 1 of
    // the 2 the cost asked for ⇒ the "by trashing 2" is unmet ⇒ NO prevention ⇒ the carrier IS
    // deleted in battle. With TWO, the redirect pays in full ⇒ prevented, the carrier's own stack
    // untouched.
    #[test]
    fn tactimon_redirect_short_of_two_leaves_the_cost_unmet_and_the_carrier_deleted() {
        let reg = Registry::new(vec![
            &CARD,
            &GARURU_TOP,
            &LV4A,
            &LV3,
            &BIG,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let board = |tactimon_dv: usize| {
            let mut g = Game::new();
            g.turn = 1; // p1's turn — p0's Tactimon is [Opponent's Turn]-live
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = -3;
            g.next_iid = 50;
            g.players[0]
                .battle
                .push(stack_of(1, &["BT9-024", "T-L4A", "T-L3", "T-GTOP"], true));
            let mut tac: Vec<&str> = vec!["T-L3"; tactimon_dv];
            tac.push("BT10-084");
            g.players[0].battle.push(stack_of(2, &tac, false));
            g.players[1].battle.push(stack_of(10, &["T-BIG"], false));
            g
        };
        // Tactimon holds 1: the redirect trashes 1 of 2 ⇒ unpaid ⇒ deleted (Q2006).
        let mut e = Engine::new(board(1), &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        drive_with_tactimon(&mut e, r);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Q2006: only 1 of 2 could be trashed after the redirect ⇒ the cost is unmet ⇒ deleted"
        );
        let tac = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tactimon stays");
        assert_eq!(tac.stack().len(), 1, "Tactimon gave its 1 card");
        // Tactimon holds 2: the redirect pays both ⇒ prevented; the carrier keeps its stack.
        let mut e = Engine::new(board(2), &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        drive_with_tactimon(&mut e, r);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("cost met after the redirect ⇒ prevented");
        assert_eq!(
            me.stack().len(),
            4,
            "the redirect spared the carrier's stack"
        );
        let tac = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tactimon stays");
        assert_eq!(tac.stack().len(), 1, "Tactimon gave both cards");
    }

    // Name gate: a non-Garurumon/Omnimon carrier doesn't get the prevent → deletion happens.
    #[test]
    fn no_prevent_when_name_does_not_match() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &LV4A, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT9-024", "T-L4A", "T-PTOP"], true));
        g.players[1].battle.push(stack_of(10, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "deleted — name gate failed"
        );
    }

    // No same-level pair (only single cards per level) → no prevent offered → deletion happens.
    #[test]
    fn no_prevent_without_a_same_level_pair() {
        let reg = Registry::new(vec![&CARD, &GARURU_TOP, &LV3, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        // under-cards: BT9-024 (Lv.4) + LV3 (Lv.3) — no two share a level.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT9-024", "T-L3", "T-GTOP"], true));
        g.players[1].battle.push(stack_of(10, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "deleted — no payable pair"
        );
    }
}
