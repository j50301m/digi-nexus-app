//! BT23-022 Oujamon（オウジャモン） — Digimon / Blue·Red / Lv.5 / DP 9000 / play 9 / Ult./Appmon / Game / [Battle].
//! Digivolve: 青赤 Lv.4から4; 全 超から4 (rainbow circle; no color restriction).
//! [Special Digivolution Condition]
//!   [App Fusion] [Dosukomon] & [Coachmon]: Cost 0
//!   (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   ＜Raid＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] You may link 1 level 4 or lower Digimon
//!     card from your hand or this Digimon's digivolution cards to this Digimon without paying the
//!     cost.
//!   [All Turns] [Once Per Turn] When this Digimon gets linked, it may unsuspend.
//! [Link DP] +4000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3
//! [Link Effect] ＜Security A. +1＞ (This Digimon checks 1 additional security card.)
//!
//! References: Q5243.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_022::LINK_GATE;
use crate::decision::prompt::catalog::bt23_022::LINK_PICK;
use crate::decision::prompt::catalog::bt23_022::UNSUSPEND_GATE;

/// A level-4-or-lower Digimon card (the free-link candidate; Q5243's ＜Link＞ gate is
/// `link_condition_ok`).
fn le4_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
}

/// `[When Digivolving]/[When Attacking][OPT]`: link 1 Lv.4-or-lower Digimon card (hand / own
/// digivolution cards) onto THIS Digimon for free.
fn link_le4_free(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;

    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(le4_digimon) && ctx.link_condition_ok(c, p, &me) {
                cands.push((LinkCandidate::Hand(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&me) {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if ctx.registry.get(c).is_some_and(le4_digimon) && ctx.link_condition_ok(c, p, &me) {
                cands.push((LinkCandidate::OwnStack(si), c.clone()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_GATE, |ctx| {
        let requests: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
        let Some((_, source)) = ctx
            .choose_link_sources_prompt(ctx.self_iid.clone(), &requests, (1, 1), &LINK_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
            host: me,
            source,
            payment: Payment::WithoutPaying, // 「コストを支払わずに」
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns][OPT]` `When::AnyLinked` (gate host == self): "it may unsuspend".
fn self_linked_may_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(host) = ctx
        .self_iid
        .clone()
        .filter(|host| members.iter().any(|m| m.host == *host))
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if host != me {
        return Ok(Outcome::Nothing); // not this Digimon
    }
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-022",
    name: "オウジャモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 超, cost 4. Form is a trait.
        DigivolveReq {
            traits: &["超"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BATTLE],
    attribute: Attribute::Game,
    form: Form::AppUltimate,
    app_fusion: &[
        AppFusionReq {
            link_card: "コーチモン",
            from_name: "ドスコモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ドスコモン",
            from_name: "コーチモン",
            cost: 0,
        },
    ],
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 4000,
    properties: &[Property::Raid],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may link 1 level 4 or lower Digimon card from your hand or this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【進化時】【アタック時】[ターンに1回]自分の手札かこのデジモンの進化元から、Lv.4以下のデジモンカード1枚をこのデジモンにコストを支払わずにリンクできる。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌中或從此數碼寶貝的進化元中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。",
                "【进化时】【攻击时】[每回合1次]可以从我方手牌中或此数码宝贝的进化源中，不支付费用将1张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon gets linked, it may unsuspend.",
                "【お互いのターン】[ターンに1回]このデジモンがリンクしたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］此數碼寶貝連線時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当此数码宝贝进行链接时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| link_le4_free(ctx),
            },
        ),
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| self_linked_may_unsuspend(ctx),
            },
        ),
    ],
    // [Link Effect] ＜Security A. +1＞ — while a link card, the host checks +1.
    persistent: &[Persistent {
        active_at: ActiveAt::Link,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An Appmon link card with an unconditional ＜Link＞ box.
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Link4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.app_fusion.len(), 2);
        let pairs: Vec<(&str, &str)> = CARD
            .app_fusion
            .iter()
            .map(|r| (r.from_name, r.link_card))
            .collect();
        assert!(pairs.contains(&("ドスコモン", "コーチモン")));
        assert!(pairs.contains(&("コーチモン", "ドスコモン")));
        assert!(CARD.properties.contains(&Property::Raid));
        assert_eq!(CARD.link_dp, 4000);
        assert!(
            CARD.link
                .as_ref()
                .is_some_and(|l| l.traits == ["アプモン"] && l.cost == 3)
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
    }

    // [When Digivolving][OPT] (the WhenDigivolvingOrAttacking box): link a Lv.≤4 Digimon card from
    // hand onto itself for free, on digivolve.
    #[test]
    fn when_digivolving_links_le4_from_hand_free() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC4"], false));
        g.players[0].hand = vec!["BT23-022".into(), "T-L4".into()];
        g.players[0].deck = vec!["T-SRC4".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT23-022"),
            "digivolved"
        );
        assert!(
            host.links().iter().any(|l| l == "T-L4"),
            "the Lv.≤4 card linked for free"
        );
    }

    // [All Turns][OPT] AnyLinked: a suspended Oujamon getting linked may unsuspend.
    #[test]
    fn getting_linked_may_unsuspend() {
        let reg = Registry::new(vec![&CARD, &L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-022"], true)); // suspended
        g.players[0].hand = vec!["T-L4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(
            host.links().iter().any(|l| l == "T-L4"),
            "the link card attached"
        );
        assert!(
            !host.suspended,
            "Oujamon chose to unsuspend on getting linked"
        );
    }

    // [Link Effect] ＜Security A. +1＞: while Oujamon is a LINK card, its host has the keyword.
    #[test]
    fn link_effect_grants_security_attack_plus_one_to_host() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        let mut host = inst(1, &["T-HOST"], false);
        *host.links_mut() = vec!["BT23-022".into()];
        g.players[0].battle.push(host);
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "the host gains ＜Security A. +1＞ from the link effect"
        );
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(CARD.form.as_trait(), Form::AppUltimate.as_trait());
        assert_eq!(crate::cards::card_bt21_009::CARD.level, CardNumber::new(3));
        assert_eq!(
            crate::cards::card_bt21_009::CARD
                .link
                .as_ref()
                .map(|req| req.cost),
            Some(1)
        );
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = 10;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["BT23-022"], suspended));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST1-03"], false));
            game.players[0].hand = vec!["BT21-009".into(); 2];
            let mut engine = Engine::new(game, &registry);
            for index in 0..2 {
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Link {
                        player: 0,
                        source: LinkSource::Hand(0),
                        target: 1,
                    }),
                );
                let mut gates = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real card pause").clone();
                    let answer = if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        gates += 1;
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(decision.prompt.source.as_deref(), Some("BT23-022"));
                        assert!(decision.prompt.inherited_from.is_none());
                        assert!(matches!(
                            decision.kind.selection_kind(),
                            DecisionKind::YesNo | DecisionKind::Confirm
                        ));
                        Answer::Bool(index != 0 || accept_first)
                    } else {
                        match decision.kind.selection_kind() {
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }
                            DecisionKind::ChooseCards {
                                options, min, max, ..
                            } => {
                                assert_eq!(index, 1);
                                assert_eq!(
                                    options,
                                    &["BT21-009".to_string(), "BT21-009".to_string()]
                                );
                                assert_eq!((*min, *max), (1, 1));
                                Answer::Indices(vec![0])
                            }
                            other => panic!("unexpected formal card choice: {other:?}"),
                        }
                    };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(
                    gates,
                    if index == 0 || !accept_first { 1 } else { 0 },
                    "declining preserves the OPT; accepting spends it even when already active"
                );
                assert_eq!(engine.game().turn, 0);
                assert_eq!(engine.game().memory, 9 - index as i32);
                assert_eq!(engine.game().players[0].hand.len(), 1 - index);
                assert_eq!(
                    engine.game().players[0]
                        .trash
                        .iter()
                        .filter(|card| card.as_str() == "BT21-009")
                        .count(),
                    index
                );
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("BT23-022"));
                assert_eq!(carrier.links().len(), 1);
                assert!(
                    carrier
                        .links()
                        .iter()
                        .all(|card| card.as_str() == "BT21-009")
                );
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 2 && !instance.suspended)
                );
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed action before idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }
}
