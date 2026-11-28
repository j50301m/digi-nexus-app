//! BT16-071 MadLeomon（マッドレオモン） — Digimon / Purple,Green / Lv.4 / DP 4000 / play 5 / digivolve Purple,Green 3
//!   from Lv.3 / Champion / Virus / [Undead]·[Bagra Army].
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Liollmon]/[Elecmon]: Cost 2
//!   [When Attacking] This Digimon may digivolve into a Digimon card with [Leomon] in its name in the
//!     hand or trash.
//! [Inherited] [End of Attack] By deleting this Digimon, you may play 1 level 4 or lower Digimon card
//!   from your trash without paying the cost.
//! [Security] (none)
//! Q&A: Q2658 — the [When Attacking] digivolve does NOT ignore digivolution requirements; only a
//!   [Leomon]-name card whose printed digivolve line ACCEPTS this Digimon's current top is a legal
//!   target, and you pay that card's digivolve cost.
//!
//! - digivolve: printed Purple,Green cost-3 line = TWO single-colour OR lines (§4-22) PLUS the
//!   [Special Digivolution Condition] [Liollmon]/[Elecmon] name lines, cost 2 (two name lines).
//!
//! References: §15-7, §15-7-5.

use crate::card_query::catalog::bt16_071 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_071::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt16_071::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt16_071::EOA_GATE;
use crate::decision::prompt::catalog::bt16_071::EOA_PICK;

/// "a Digimon card with [Leomon] in its name" (alias-aware name-contains).
fn leomon_name(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_LEOMON.matches(&d)
}

enum Source {
    Hand(usize),
    Trash(usize),
}

/// The slots of `zone` that `source` may digivolve into — the engine's own enumeration, narrowed to
/// the [Leomon] name this effect prints.
fn eligible_slots(ctx: &Ctx, source: Iid, zone: CardZone) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        zone,
        &crate::effect_evolution::catalog::bt16_071::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| leomon_name(d),
    )
}

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // The hand and trash slots this Digimon may reach (Q2658: the requirements are not ignored) —
    // the engine's own enumeration, narrowed to the [Leomon] name this effect prints.
    // Order: hand first, then trash.
    let mut srcs: Vec<Source> = Vec::new();
    let mut opt_cards: Vec<CardId> = Vec::new();
    {
        for i in eligible_slots(ctx, me.clone(), CardZone::Hand) {
            if let Some(c) = ctx.game.own_hand().get(i) {
                srcs.push(Source::Hand(i));
                opt_cards.push(c.clone());
            }
        }
        for i in eligible_slots(ctx, me.clone(), CardZone::Trash) {
            if let Some(c) = ctx.game.trash(p).get(i) {
                srcs.push(Source::Trash(i));
                opt_cards.push(c.clone());
            }
        }
    }
    if srcs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let zones: Vec<CardZone> = srcs
            .iter()
            .map(|s| match s {
                Source::Hand(_) => CardZone::Hand,
                Source::Trash(_) => CardZone::Trash,
            })
            .collect();
        let Some(&j) = ctx
            .pick_from_cards_zoned_prompt(opt_cards, zones, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(src) = srcs.get(j) else {
            return Ok(Outcome::Nothing);
        };
        let op = match src {
            Source::Hand(hand_index) => Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: me,
                hand_index: *hand_index,
                payment: Payment::PrintedCost { discount: 0 },
                requirements: crate::effect_evolution::catalog::bt16_071::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            Source::Trash(trash_index) => Op::EffectDigivolveFromTrash {
                controller: ctx.controller,
                target: me,
                trash_index: *trash_index,
                payment: Payment::PrintedCost { discount: 0 },
                requirements: crate::effect_evolution::catalog::bt16_071::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[End of Attack]`: by deleting this Digimon (the carrier), you may play 1 level-4-or-lower
/// Digimon from your trash for free.
static INHERITED_END_OF_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&EOA_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            let cands = trash_le4_digimon(ctx, p);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(index, _)) = ctx
                .for_play(
                    p,
                    CardZone::Trash,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &EOA_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone: Zone::Trash,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

/// `(trash index, card)` for every level-4-or-lower Digimon card in `p`'s trash.
fn trash_le4_digimon(ctx: &Ctx, p: usize) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon && d.is_level_at_most(4)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

pub static CARD: CardDef = CardDef {
    number: "BT16-071",
    name: "マッドレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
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
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Liollmon]/[Elecmon]: Cost 2 (two name lines).
        DigivolveReq {
            cost: 2,
            name_exact: Some("レオルモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 2,
            name_exact: Some("エレキモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::BAGRA_ARMY],
    effect_texts: &[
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
                "[When Attacking] This Digimon may digivolve into a Digimon card with [Leomon] in its name in the hand or trash.",
                "【アタック時】このデジモンを手札/トラッシュの名称に「レオモン」を含むデジモンカードに進化できる。",
                "【攻擊時】此數碼寶貝可進化成手牌/廢卡區中名稱包含「獅子獸」的數碼寶貝卡。",
                "【攻击时】可以将此数码宝贝进化成手牌/废弃区中的名称中包含“狮子兽”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] By deleting this Digimon, you may play 1 level 4 or lower Digimon card from your trash without paying the cost.",
                "【アタック終了時】このデジモンを消滅させることで、自分のトラッシュから、Lv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊結束時】消滅此數碼寶貝，並從我方廢卡區中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击结束时】可消灭此数码宝贝，并可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &INHERITED_END_OF_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Leomon]-name Lv.5 that accepts a Lv.4 Purple source (cost 3).
    static LEOMON5: CardDef = CardDef {
        number: "T-LEO5",
        name: "Grappレオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A trash play candidate: a Lv.4 Digimon.
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A carrier so MadLeomon can sit as an inherited card.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn digivolve_lines_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name_exact == Some("レオルモン") && d.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name_exact == Some("エレキモン") && d.cost == 2)
        );
    }

    // [When Attacking]: digivolve MadLeomon (Lv.4) into a [Leomon]-name Lv.5 in hand for its cost (3).
    #[test]
    fn when_attacking_digivolves_into_leomon_in_hand() {
        let reg = Registry::new(vec![&CARD, &LEOMON5, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        // MadLeomon (Lv.4, not played this turn → may attack).
        g.players[0].battle.push(inst(1, &["BT16-071"], false));
        g.players[0].hand = vec!["T-LEO5".into()];
        g.players[0].deck = vec!["T-LV4".into(); 3]; // §8-1-3 digivolve draw fodder
        g.players[1].security = vec!["T-LV4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&EOA_GATE))
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                // Once MadLeomon is buried its inherited [End of Attack] box goes live and is offered
                // (§15-7-5); decline it so this test observes the digivolve alone.
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&EOA_GATE) =>
                {
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-LEO5"),
            "MadLeomon digivolved into the [Leomon]-name card"
        );
    }

    /// A [Leomon]-name Lv.6 that only accepts a Lv.5 source — the Lv.4 carrier never meets it.
    static LEOMON6: CardDef = CardDef {
        number: "T-LEO6",
        name: "サーベルレオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    /// The unchanged 4000 DP carrier must survive the security battle these tests drive.
    static SAFE_SECURITY: CardDef = CardDef {
        number: "T-SAFE",
        name: "Safe security filler",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [When Attacking] Q2658: the requirements are not ignored — with only a [Leomon]-name card the
    // printed line refuses, no gate is asked, from the HAND or from the TRASH.
    #[test]
    fn when_attacking_respects_requirements() {
        // Both sites of the one effect: the card sits in the hand, then in the trash.
        for from_trash in [false, true] {
            let reg = Registry::new(vec![&CARD, &LEOMON6, &SAFE_SECURITY]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 6;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &["BT16-071"], false)); // Lv.4 carrier
            if from_trash {
                g.players[0].trash = vec!["T-LEO6".into()]; // needs Lv.5 → the line refuses it
            } else {
                g.players[0].hand = vec!["T-LEO6".into()];
            }
            g.players[0].deck = vec!["T-SAFE".into(); 3];
            g.players[1].security = vec!["T-SAFE".into()];
            let mut e = Engine::new(g, &reg);
            let mut saw_gate = false;
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                let d = e.decision().expect("d");
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DIGIVOLVE_GATE)
                {
                    saw_gate = true;
                }
                let kind = d.kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(
                !saw_gate,
                "from_trash={from_trash}: no req-meeting target → no gate"
            );
            let c = e.committed();
            assert_eq!(c.memory, 6, "from_trash={from_trash}: nothing was paid");
            let still_there = if from_trash {
                c.players[0].trash.iter().any(|x| x == "T-LEO6")
            } else {
                c.players[0].hand.iter().any(|x| x == "T-LEO6")
            };
            assert!(still_there, "from_trash={from_trash}: the card stayed put");
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .and_then(|i| i.stack_top())
                    .map(String::as_str),
                Some("BT16-071"),
                "from_trash={from_trash}: did not digivolve (requirements not met)"
            );
        }
    }

    // With a meetable [Leomon] beside an unmeetable one in the SAME zone, only the meetable one is
    // offered — from the hand and from the trash alike.
    #[test]
    fn the_pick_offers_only_the_leomon_the_line_accepts() {
        for from_trash in [false, true] {
            let reg = Registry::new(vec![&CARD, &LEOMON5, &LEOMON6, &SAFE_SECURITY]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 6;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &["BT16-071"], false)); // Lv.4 carrier
            if from_trash {
                g.players[0].trash = vec!["T-LEO6".into(), "T-LEO5".into()];
            } else {
                g.players[0].hand = vec!["T-LEO6".into(), "T-LEO5".into()];
            }
            g.players[0].deck = vec!["T-SAFE".into(); 3];
            g.players[1].security = vec!["T-SAFE".into()];
            let mut e = Engine::new(g, &reg);
            let mut offered: Option<Vec<CardId>> = None;
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                let d = e.decision().expect("d").clone();
                let is_pick = d.prompt.label.as_ref() == Some(&DIGIVOLVE_PICK);
                if e.decision()
                    .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                    && (d
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&EOA_GATE))
                {
                    r = e.resume(Answer::Optional(None));
                    continue;
                }
                r = match d.kind.selection_kind().clone() {
                    // Once MadLeomon is buried its inherited [End of Attack] goes live; decline it
                    // so this test observes the digivolve alone.
                    DecisionKind::YesNo | DecisionKind::Confirm
                        if d.prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(&EOA_GATE) =>
                    {
                        e.answer_choice(Answer::Bool(false))
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(
                        Answer::Iids(options.into_iter().take(usize::from(min)).collect()),
                    ),
                    kind @ (DecisionKind::ChooseGrouped { .. }
                    | DecisionKind::ChooseMaterials { .. }) => {
                        e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                    }
                    DecisionKind::ChooseCards { ref options, .. } => {
                        if is_pick {
                            offered = Some(options.clone());
                        }
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert_eq!(
                offered,
                Some(vec!["T-LEO5".to_string()]),
                "from_trash={from_trash}: the Lv.5-only line is not offered"
            );
            assert_eq!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .and_then(|i| i.stack_top())
                    .map(String::as_str),
                Some("T-LEO5"),
                "from_trash={from_trash}: it digivolved into the meetable one"
            );
        }
    }

    // inherited [End of Attack]: a buried MadLeomon — by deleting the carrier, play a Lv.4 Digimon from
    // trash for free; a Lv.5 in trash is not a candidate.
    // §15-7-2: the carrier can't be deleted by effects ⇒ the "by deleting this Digimon"
    // cost was not executed ⇒ NOTHING is played from the trash.
    #[test]
    fn an_undeletable_self_withholds_the_free_play() {
        let reg = Registry::new(vec![&CARD, &HOST, &LV4, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        let mut me = inst(1, &["BT16-071", "T-HOST"], false);
        me.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(me);
        g.players[0].trash = vec!["T-LV4".into(), "T-LV5".into()];
        g.players[1].security = vec!["T-LV4".into()];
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
                DecisionKind::ChooseCards { .. } => {
                    panic!("no play pick may be asked when the cost went unpaid")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 30, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the self-delete cost was blocked"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-LV4"),
            "§15-7-2: the cost was not executed ⇒ the Lv.4 stays in the trash"
        );
    }

    // §15-7-5: deleting the carrier is always payable, so the gate is offered even though the trash
    // holds nothing level 4 or lower when it is asked. §15-8-3-7 / Q3663 then makes the point: the
    // cost's own stack lands in the trash, so the buried Lv.4 MadLeomon is itself the play candidate
    // — reading the PRE-cost trash withheld an offer that had a benefit all along.
    #[test]
    fn the_eoa_gate_is_offered_with_no_le4_in_trash() {
        for play in [false, true] {
            let reg = Registry::new(vec![&CARD, &HOST, &LV4, &LV5]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 3;
            g.next_iid = 50;
            g.players[0]
                .battle
                .push(inst(1, &["BT16-071", "T-HOST"], false));
            g.players[0].trash = vec!["T-LV5".into()]; // nothing at level 4 or lower
            g.players[1].security = vec!["T-LV4".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut saw_gate = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                let d = e.decision().expect("decision").clone();
                if crate::card_test_choices::has_offered_selection(&e)
                    && (d
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&EOA_GATE))
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                }
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm
                        if d.prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(&EOA_GATE) =>
                    {
                        saw_gate = true;
                        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                        e.answer_choice(Answer::Bool(true))
                    }
                    // The only play candidate is the MadLeomon the cost just put into the trash.
                    DecisionKind::ChooseCards {
                        options, min, max, ..
                    } => {
                        assert_eq!((min, max), (0, 1));
                        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                        assert_eq!(options, vec!["BT16-071".to_string()]);
                        e.answer_choice(Answer::Indices(if play { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(saw_gate, "the gate is offered — the self-delete is payable");
            let c = e.committed();
            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 1),
                "the cost really was paid — the carrier was deleted"
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("BT16-071")),
                play
            );
            assert_eq!(
                c.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == "BT16-071"),
                !play
            );
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
                "the cost was executed — no §15-7-2 line"
            );
        }
    }

    #[test]
    fn inherited_eoa_self_delete_plays_le4_from_trash() {
        let reg = Registry::new(vec![&CARD, &HOST, &LV4, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        // Carrier (Lv.5 host) over a buried MadLeomon (inherited EoA box live); attacks the player.
        g.players[0]
            .battle
            .push(inst(1, &["BT16-071", "T-HOST"], false));
        g.players[0].trash = vec!["T-LV4".into(), "T-LV5".into()]; // only T-LV4 is ≤ Lv.4
        g.players[1].security = vec!["T-LV4".into()];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play T-LV4
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier was deleted (the cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LV4")),
            "a Lv.4 Digimon was played from trash for free"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-LV5"),
            "the Lv.5 stays in trash (not eligible)"
        );
    }
}
