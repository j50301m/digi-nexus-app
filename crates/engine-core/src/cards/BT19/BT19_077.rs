//! BT19-077 Calumon（クルモン） — Digimon / White / (no level) / DP 1000 / play 3 / Unknown form / Unknown
//!   attribute / [Unknown] type.
//! Digivolve: (none — no printed digivolve requirement).
//! [Effect]
//!   [Security] You may play 1 Digimon card with 2000 DP or less from your hand without paying the cost.
//!   [Main] By suspending this Digimon, 1 of your Digimon may digivolve into a Digimon card in the hand
//!     with the digivolution cost reduced by 2.
//!   [All Turns] This Digimon can't attack or block.
//!   [On Deletion] Place this card as the top security card.
//! [Inherited] (none)
//! Q&A: Q6243 — when Calumon is checked from a security stack, its [Security] effect activates, THEN it
//!   battles the attacking Digimon (a [Security] effect resolves before the §13-1-8-3 Security-Digimon
//!   battle). Q3136 — this Main effect cannot activate simultaneously with another digivolution effect.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_077::SECURITY_GATE;

use crate::decision::prompt::catalog::bt19_077::MAIN_GATE;

use crate::decision::prompt::catalog::bt19_077::DIGIVOLVE_CARD;
use crate::decision::prompt::catalog::bt19_077::DIGIVOLVE_SOURCE;

/// A Digimon card with 2000 DP or less (the [Security] free-play candidate).
fn digimon_le2000_dp(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.dp().matches(|v| v <= 2000)
}

/// `[Security]`: optionally play 1 Digimon ≤ 2000 DP from your hand for free.
fn security_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], digimon_le2000_dp, &SECURITY_GATE)
}

// Q3136: the reduction belongs only to this effect's digivolution.
const MAIN_SUSPEND_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-4: "by suspending this Digimon" is optional — the gate is the run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| digivolve_from_hand(ctx)),
    }),
};

/// The hand slots `source` could digivolve into (the card prints no target restriction).
fn hand_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt19_077::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card(),
    )
}

fn digivolve_from_hand(ctx: &Ctx) -> RunResult {
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| !hand_slots(ctx, iid.clone()).is_empty())
        .collect();
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &DIGIVOLVE_SOURCE)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let candidates = hand_slots(ctx, target.clone());
    let options: Vec<CardId> = candidates
        .iter()
        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
        .collect();
    let Some(&pick) = ctx
        .pick_from_cards_prompt(options, 1, 1, &DIGIVOLVE_CARD)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&hand_index) = candidates.get(pick) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target,
        hand_index,
        payment: Payment::PrintedCost { discount: 2 },
        requirements: crate::effect_evolution::catalog::bt19_077::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}
/// `[On Deletion]`: place THIS card as the controller's TOP security card.
fn on_deletion_place_top_security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Use the original source; another same-number copy cannot replace it.
    let Some(index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
        player: p,
        index,
        top: true,
        face_up: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-077",
    name: "クルモン",
    card_type: CardType::Digimon,
    form: Form::Unknown,
    attribute: Attribute::Unknown,
    traits: &[crate::TypeTrait::UNKNOWN],
    colors: &[Color::White],
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Place this card as the top security card.",
                "【消滅時】このカードをセキュリティの上に置く。",
                "【消滅時】將這張卡片放置在安全區上面。",
                "【消灭时】将此卡牌置于安防区的最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By suspending this Digimon, 1 of your Digimon may digivolve into a Digimon card in the hand with the digivolution cost reduced by 2.",
                "【メイン】このデジモンをレストさせることで、自分のデジモン1体を手札のデジモンカードに支払う進化コスト-2で進化できる。",
                "【主要】使此數碼寶貝休息，我方1隻數碼寶貝可以耗費進化消耗值-2進化成手牌中的數碼寶貝卡。",
                "【主要】可将此数码宝贝转换为休息状态，并可以将我方1只数码宝贝以需支付的进化费用-2进化成手牌中的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 Digimon card with 2000 DP or less from your hand without paying the cost.",
                "【セキュリティ】自分の手札から、DP2000以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌中，1張DP值2000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌中，不支付费用登场1张DP不高于2000的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
                // performed — an already-suspended or suspend-locked source cannot pay.
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid.clone().is_some_and(|me| {
                        !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                    })
                })),
                stages: &MAIN_SUSPEND_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_place_top_security(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Restrict(Restriction::Attack),
                Modifier::Restrict(Restriction::Block),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ≤2000 DP Digimon (the [Security] free-play target) and a >2000 one (not a candidate).
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.3 to digivolve into, cost 3 from a Lv.2 white source — to verify the [Main] discount.
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(2),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static LV2: CardDef = CardDef {
        number: "T-L2",
        name: "Lv2mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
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

    // [All Turns]: Calumon can't attack or block (both restrictions live).
    #[test]
    fn cant_attack_or_block_persistent() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT19-077"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can't attack"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "can't block"
        );
    }

    #[test]
    fn main_paid_suspend_then_immediate_digivolution_or_decline() {
        for accept in [false, true] {
            let reg = Registry::new(vec![&CARD, &LV3, &LV2, &FOE]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 10;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &["BT19-077"]));
            g.players[0].battle.push(inst(2, &["T-L2"]));
            g.players[0].hand = vec!["T-L3".into()];
            g.players[0].deck = vec!["T-FOE".into(); 3];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.answer_choice(Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().expect("benefit gate").prompt.label.as_ref(),
                Some(DIGIVOLVE_SOURCE.text())
            );
            assert!(
                e.game().players[0].battle[0].suspended,
                "cost completed before benefit choice"
            );
            assert_eq!(e.game().next_digivolve_discount, 0);
            e = Engine::restore(e.snapshot(), &reg);
            let mut result = e.answer_choice(Answer::Iids(if accept { vec![2] } else { vec![] }));
            for _ in 0..20 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                result = match e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone()
                {
                    DecisionKind::ChooseDigimon { options, min, .. } => {
                        assert_eq!(options, vec![2]);
                        assert_eq!(min, 1);
                        e.answer_choice(Answer::Iids(vec![2]))
                    }
                    DecisionKind::ChooseCards { options, min, .. } => {
                        assert_eq!(options, vec!["T-L3".to_string()]);
                        assert_eq!(min, 1);
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(e.committed().memory, if accept { 9 } else { 10 });
            assert_eq!(e.committed().next_digivolve_discount, 0);
            if !accept {
                assert_eq!(e.committed().players[0].hand, vec!["T-L3".to_string()]);
                assert_eq!(
                    e.act(Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 2
                    }),
                    StepResult::Idle
                );
                assert_eq!(
                    e.committed().memory,
                    7,
                    "declined benefit leaves no later discount"
                );
            }
            assert_eq!(
                e.committed().players[0].battle[1].stack(),
                vec!["T-L2".to_string(), "T-L3".to_string()]
            );
            assert_eq!(
                e.committed().players[0].hand,
                vec!["T-FOE".to_string()],
                "one digivolution draw"
            );
            assert_eq!(e.committed().players[0].deck.len(), 2);
        }
    }

    #[test]
    fn main_can_pay_suspend_without_a_digivolution_candidate() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["BT19-077"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert!(e.committed().players[0].battle[0].suspended);
        assert_eq!(e.committed().next_digivolve_discount, 0);
    }

    // [Main] no-op when Calumon is already suspended (the cost can't be paid).
    #[test]
    fn main_noop_when_already_suspended() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        let mut cal = inst(1, &["BT19-077"]);
        cal.suspended = true;
        g.players[0].battle.push(cal);
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::ActivateMain { iid: 1 });
        assert_eq!(
            e.committed().next_digivolve_discount,
            0,
            "no discount set (cost unpayable)"
        );
    }

    // [Security]: a checked Calumon plays a ≤2000 DP Digimon from hand for free (the >2000 one is not a
    // candidate).
    #[test]
    fn security_plays_le2000_digimon_free() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks p0's player, p0's security = Calumon
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[0].security = vec![SecCard::down("BT19-077".into())];
        g.players[0].hand = vec!["T-SM".into(), "T-BG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-SM".to_string()],
                        "only the ≤2000 DP Digimon is a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SM")),
            "the ≤2000 Digimon was played free"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BG"),
            "the >2000 Digimon stayed in hand"
        );
    }

    // [On Deletion]: Calumon is placed as the TOP security card.
    #[test]
    fn on_deletion_places_self_as_top_security() {
        // A p1 [Main] Digimon whose effect deletes p0's Calumon.
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KILLER, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-077"])); // Calumon (deletion target)
        g.players[0].security = vec![SecCard::down("T-FOE".into())]; // a prior security card
        g.players[1].battle.push(inst(2, &["T-KILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Calumon was deleted"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "Calumon was placed on security (1 → 2)"
        );
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("BT19-077"),
            "placed as the TOP security card (the stack top = Vec tail)"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: a suspend LOCK bars the cost just as being suspended does.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["BT19-077"])));
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked Calumon cannot declare the [Main]: {legal:?}"
        );
    }

    // §15-7-4: declining the gate suspends nothing and sets no discount.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV2, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-077"]));
        g.players[0].battle.push(inst(2, &["T-L2"]));
        g.players[0].hand = vec!["T-L3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("クルモン")
                .suspended,
            "Calumon stayed unsuspended"
        );
        assert_eq!(c.next_digivolve_discount, 0, "no discount was set");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Main] is still declarable"
        );
    }
}
