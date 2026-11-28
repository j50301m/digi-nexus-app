//! BT22-011 BlueMeramon（ブルーメラモン） — Digimon / Red·Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Flame]/[CS].
//! Digivolve: Red/Purple Lv.4: Cost 4 (§4-24 two single-colour OR lines, NEVER `colors:&[Red,Purple]`).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Flame]/[CS] trait: Cost 3.
//! [Effect]
//!   ＜Alliance＞
//!   [Main] [Once Per Turn] By paying 3 cost, you may play 1 play cost 5 or lower Digimon card with the
//!     [Flame] or [CS] trait from your trash without paying the cost. Then, this Digimon may attack.
//! [Inherited] [Your Turn] This Digimon with the [Flame] or [CS] trait gains ＜Alliance＞.
//! [Security] (none)
//! Q&A: Q4868 — you can't pay just 1 cost; the "by" condition needs the full 3 cost.
//!   Q4869 — without paying the 3 cost, the part after "then" won't let this Digimon attack.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_011::MAIN_GATE;
use crate::decision::prompt::catalog::bt22_011::PLAY_PICK;

/// "a play cost 5 or lower Digimon card with the [Flame] or [CS] trait".
fn flame_or_cs_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_play_cost_at_most(5)
        && (crate::card_query::catalog::bt22_011::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt22_011::TRAIT_EXACT_2.matches(&d))
}

const MAIN_PAY3_PLAY_THEN_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7-4: paying the 3 cost is the player's choice — the gate is the run's first question.

        // §15-7 cost: "by paying 3 cost" (Q4868 full cost mandatory).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::PayMemory { amount: 3 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let p = ctx.controller;

            let mut ops: Vec<Op> = Vec::new();
            // "you may play 1 ≤cost5 [Flame]/[CS] Digimon from trash without paying the cost" — labeled gate.
            let cands: Vec<usize> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(flame_or_cs_le5))
                .map(|(i, _)| i)
                .collect();
            if !cands.is_empty() {
                let opts: Vec<CardId> = cands
                    .iter()
                    .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                    .collect();
                if let Some(&pos) = ctx
                    .for_play(
                        p,
                        CardZone::Trash,
                        ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                    )?
                    .first()
                    && let Some(&index) = cands.get(pos)
                {
                    ops.push(Op::PlayCardFromZone {
                        payment: Payment::WithoutPaying,
                        player: p,
                        zone: Zone::Trash,
                        index,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    });
                }
            }
            // "Then, this Digimon may attack." (Q4869 — rides the paid cost).
            ops.push(Op::EndOfTurnAttack {
                attacker: me,
                suspend: true,
            });
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// inherited `[Your Turn]`: while the carrier's TOP card has [Flame] or [CS], it gains ＜Alliance＞.
fn inherited_alliance_if_flame_or_cs_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        crate::card_query::catalog::bt22_011::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt22_011::TRAIT_EXACT_2.matches(&d)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT22-011",
    name: "ブルーメラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["火炎型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FLAME, crate::TypeTrait::CS],
    properties: &[Property::Alliance],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Main] [Once Per Turn]",
            "【メイン】[ターンに1回]",
            "【主要】［每回合1次］",
            "【主要】[每回合1次]",
        )),
        text: PromptText::new(
            "[Main] [Once Per Turn] By paying 3 cost, you may play 1 play cost 5 or lower Digimon card with the [Flame] or [CS] trait from your trash without paying the cost. Then, this Digimon may attack.",
            "【メイン】[ターンに1回]3コスト支払うことで、自分のトラッシュから、特徴に「火炎型」/「CS」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場できる。その後、このデジモンでアタックできる。",
            "【主要】［每回合1次］耗費消耗值3，並從我方廢卡區中，1張擁有「火焰型」/「CS」特徵登場消耗值5以下的數碼寶貝卡不需耗費消耗值即可登場。之後，可以使用此數碼寶貝進行攻擊。",
            "【主要】[每回合1次]可支付3费用，并可以从我方的废弃区中，不支付费用登场1张拥有“火炎型”/“CS”特征且登场费用不高于5的数码宝贝卡牌。此后，可以用此数码宝贝进行攻击。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &MAIN_PAY3_PLAY_THEN_ATTACK_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_alliance_if_flame_or_cs_condition,
            grants: &[Modifier::Keyword(Property::Alliance)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FLAME4: CardDef = CardDef {
        number: "T-FL4",
        name: "Flame4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::FLAME],
        ..CardDef::EMPTY
    };
    // A [Flame] carrier top (the inherited ＜Alliance＞ gate is met).
    static FLAME_CAR: CardDef = CardDef {
        number: "T-FCAR",
        name: "FlameCarmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        traits: &[crate::TypeTrait::FLAME],
        ..CardDef::EMPTY
    };
    // A no-trait carrier top (gate unmet).
    static PLAIN_CAR: CardDef = CardDef {
        number: "T-PCAR",
        name: "PlainCarmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static SEC_TAMER: CardDef = CardDef {
        number: "T-SECT",
        name: "SecTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_entered_turn(1)
    }

    // [Main]: pay 3, play a ≤cost5 [Flame] Digimon from trash for free. (Decline the follow-up
    // "then attack" — the attack path is covered by BT22-010; declining avoids BlueMeramon's own
    // ＜Alliance＞ attack step injecting extra prompts once a second Digimon is on the board.)
    #[test]
    fn pays_three_plays_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &FLAME4, &SEC_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-011"]));
        g.players[0].trash = vec!["T-FL4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play from trash
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            4,
            "paid 3 cost (7 → 4); the trash play was free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FL4")),
            "the ≤cost5 [Flame] was played from the trash"
        );
    }

    // §15-7-4: declining the gate pays no memory and plays nothing from the trash.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &FLAME4, &SEC_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-011"]));
        g.players[0].trash = vec!["T-FL4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision: {other:?}"), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), 7, "no cost was paid");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FL4"),
            "nothing was played from the trash"
        );
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "§15-14-1: declining spent no [Once Per Turn] use"
        );
    }

    // Inherited [Your Turn] ＜Alliance＞ only while the carrier has [Flame]/[CS].
    #[test]
    fn inherited_alliance_gated_on_trait() {
        let reg = Registry::new(vec![&CARD, &FLAME_CAR, &PLAIN_CAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-011", "T-FCAR"])); // [Flame] carrier → granted
        g.players[0].battle.push(inst(2, &["BT22-011", "T-PCAR"])); // no-trait carrier → not granted
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Alliance,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "＜Alliance＞ granted to [Flame] carrier"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Alliance),
            "no ＜Alliance＞ for the no-trait carrier"
        );
    }
}
