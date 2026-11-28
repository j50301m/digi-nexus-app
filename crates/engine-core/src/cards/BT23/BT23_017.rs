//! BT23-017 Betamon（ベタモン） — Digimon / Blue·Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Amphibian]/[Hudie]/[CS].
//! Digivolve: Blue/Purple Lv.2: Cost 1 (§4-24 dual colour = TWO single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[CS] trait: Cost 0.
//! [Effect]
//!   [On Play] By trashing 1 card in your hand, you may return 1 non-Digi-Egg card with the [CS]
//!     trait from your trash to the hand.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] You may play 1 play cost 5 or lower Digimon card with the
//!     [Hudie] trait from your hand without paying the cost. The Digimon this effect played can't
//!     digivolve and is deleted at the end of your opponent's turn.
//! [Security] (none)
//!
//! References: Q3663, Q5235, Q5561, Q5562, §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_017::PAY_GATE;
use crate::decision::prompt::catalog::bt23_017::PAY_PICK;
use crate::decision::prompt::catalog::bt23_017::PLAY_GATE;
use crate::decision::prompt::catalog::bt23_017::RETURN_PICK;

/// "1 non-Digi-Egg card with the [CS] trait" — the trash-return candidate.
fn cs_non_egg(d: LiveCard<'_>) -> bool {
    d.printed_card_type() != CardType::DigiEgg
        && crate::card_query::catalog::bt23_017::TRAIT_EXACT_1.matches(&d)
}

/// "1 play cost 5 or lower Digimon card with the [Hudie] trait" — the inherited play candidate.
fn hudie_digimon_cost5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_play_cost_at_most(5)
        && crate::card_query::catalog::bt23_017::TRAIT_EXACT_2.matches(&d)
}

/// `(trash index, card)` for each non-Digi-Egg [CS] card in the controller's trash.
fn cs_trash_slots(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(cs_non_egg))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[On Play]`: by trashing 1 hand card, you may return 1 non-Digi-Egg [CS] card from your trash
/// to the hand.
const ON_PLAY_TRASH_TO_RETURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PAY_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &PAY_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-7-2 / Q3663: the return pool is the trash the cost left behind, so the card just
            // paid is simply in it — nothing about its slot has to be predicted.
            let cands = cs_trash_slots(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(trash_idx, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
                .first()
                .and_then(|&pos| cands.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![trash_idx],
            }]))
        }),
    }),
};

/// inherited `[When Attacking][Once Per Turn]`: you may play 1 ≤cost-5 [Hudie] Digimon from your
/// hand for free; it can't digivolve (permanently, Q5561) and is deleted at the end of your
/// opponent's turn (Q5562).
fn inherited_when_attacking_play_hudie(ctx: &ActivationCtx) -> RunResult {
    // Both riders bind to the instance the play REALLY created (`applied.played` on the
    // post-op board). `next_iid` only climbs, so forecasting it before a play a §15-1-3 lock blocks
    // aims the lock and the scheduled delete at whichever card enters next.
    let play = play_one_card_from_zones_gated(ctx, &[Zone::Hand], hudie_digimon_cost5, &PLAY_GATE)?;
    let Outcome::Sequence(ops) = play else {
        return Ok(Outcome::Nothing);
    };
    if ops.is_empty() {
        return Ok(Outcome::Nothing);
    }

    Ok(Outcome::then_sequence(ops, move |ctx, applied| {
        let Some(played_iid) = applied.played().first().cloned() else {
            return Ok(Outcome::Nothing); // the play was blocked — no instance to lock or delete
        };
        Ok(Outcome::Sequence(vec![
            // "can't digivolve" — independent of the delete (Q5561), so Permanent.
            Op::Restrict {
                iid: played_iid.clone(),
                restriction: Restriction::Digivolve,
                duration: Duration::Permanent,
            },
            // Q5561: prevented deletion does not cancel later opponent-end deletions.
            Op::ScheduleFutureLeave {
                repeat: true,
                iid: played_iid,
                when_turn_count: ctx.game.turn_count(),
                kind: FutureLeaveKind::Delete,
                at: FutureLeaveAt::OpponentTurnEnd,
            },
        ]))
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-017",
    name: "ベタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::AMPHIBIAN,
        crate::TypeTrait::HUDIE,
        crate::TypeTrait::CS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By trashing 1 card in your hand, you may return 1 non-Digi-Egg card with the [CS] trait from your trash to the hand.",
                "【登場時】自分の手札1枚を破棄することで、自分のトラッシュから、デジタマカード以外の特徴に「CS」を持つカード1枚を手札に戻せる。",
                "【登場時】廢除我方手牌1張，從我方廢卡區中，可將1張數碼蛋卡以外擁有「CS」特徵的卡片放回手牌。",
                "【登场时】可丢弃我方的1张手牌，并可以从我方的废弃区中，将1张数码蛋卡牌以外的拥有“CS”特征的卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may play 1 play cost 5 or lower Digimon card with the [Hudie] trait from your hand without paying the cost. The Digimon this effect played can't digivolve and is deleted at the end of your opponent's turn.",
                "【アタック時】[ターンに1回]自分の手札から、特徴に「フーディエ」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンは進化できず、相手のターン終了時、消滅する。",
                "【攻擊時】［每回合1次］從我方手牌中，1張擁有「蝴蝶」特徵登場消耗值5以下的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝無法進化，並在對方回合結束時消滅。",
                "【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张拥有“Hudie”特征且登场费用不高于5的数码宝贝卡牌。通过此效果登场的数码宝贝无法进化，且当对方的回合结束时消灭。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_TRASH_TO_RETURN_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking_play_hudie(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS_CARD: CardDef = CardDef {
        number: "T-CS",
        name: "Csmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HUDIE5: CardDef = CardDef {
        number: "T-HUD",
        name: "フーディエモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::HUDIE],
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines_are_or_split() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.cost == 0)
        );
    }

    // [On Play]: trash 1 hand card → return the [CS] card (never the plain one) from trash to hand.
    #[test]
    fn on_play_trashes_hand_and_returns_cs_from_trash() {
        let reg = Registry::new(vec![&CARD, &CS_CARD, &PLAIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT23-017".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-PL".into(), "T-CS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_return = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == RETURN_PICK.en);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } if is_return => {
                    assert_eq!(
                        options,
                        vec!["T-CS".to_string()],
                        "only the [CS] non-egg card offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CS".to_string()),
            "the [CS] card returned to hand"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the paid hand card left the hand"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the paid card is in the trash"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PL".to_string()),
            "the non-CS card stayed in trash"
        );
    }

    // Q3663: with an EMPTY trash, the [CS] card in hand is still reachable — the cost puts it in the
    // trash the return reads, so the gate must be offered and that card is the candidate.
    #[test]
    fn hand_card_paid_as_cost_is_itself_the_return_candidate() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &CS_CARD]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].hand = vec!["BT23-017".into(), "T-CS".into()];
            let mut e = Engine::new(g, &reg);
            let mut saw_benefit = false; // empty trash
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut guard = 0;
            let mut saw_return = false;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let d = e.decision().expect("d");
                let is_return = d
                    .prompt
                    .label
                    .as_ref()
                    .is_some_and(|l| l.en == RETURN_PICK.en);
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { options, .. } if is_return => {
                        saw_return = true;
                        assert_eq!(
                            options,
                            vec!["T-CS".to_string()],
                            "the card just trashed as the cost is the return candidate"
                        );
                        saw_benefit = true;
                        assert!(e.game().players[0].hand.is_empty());
                        assert_eq!(e.game().players[0].trash, vec!["T-CS".to_string()]);
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert!(
                saw_return,
                "the gate was offered and reached the return pick"
            );
            assert_eq!(r, StepResult::Idle);
            assert!(
                saw_benefit,
                "the optional benefit was offered after payment"
            );
            let c = e.committed();

            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. }))
            );
            if accept {
                assert!(
                    c.players[0]
                        .hand
                        .iter()
                        .any(|card| card.number() == &"T-CS".to_string()),
                    "the card trashed as the cost came back to hand"
                );
                assert!(c.players[0].trash.is_empty(), "it left the trash again");
            } else {
                assert!(c.players[0].hand.is_empty());
                assert_eq!(c.players[0].trash, vec!["T-CS".to_string()]);
            }
        }
    }

    // §15-7-5: with an empty trash AND no [CS] card in hand nothing can come back, but the gate is
    // still offered and the hand card is still trashed — filling your own trash is worth doing.
    #[test]
    fn the_pay_gate_is_offered_without_a_return_candidate() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT23-017".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to return");
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-FILL".to_string()],
            "the cost was really paid — the hand card is in the trash"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Inherited [When Attacking][OPT]: the carrier attacks → play a ≤cost-5 [Hudie] Digimon from
    // hand for free; it carries the permanent digivolve lock (Q5561) and the scheduled delete at
    // the end of the opponent's turn (Q5562).
    #[test]
    fn inherited_attack_plays_hudie_with_lock_and_scheduled_delete() {
        let reg = Registry::new(vec![&CARD, &TOP, &HUDIE5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-017", "T-TOP"])); // Betamon buried under the attacker
        g.players[0].hand = vec!["T-HUD".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let hud = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-HUD"))
            .expect("the [Hudie] Digimon was played for free");
        let reg2 = Registry::new(vec![&CARD, &TOP, &HUDIE5, &FILLER]);
        assert!(
            crate::collect_modifiers(c, &reg2, hud.iid)
                .contains(&Modifier::Restrict(Restriction::Digivolve)),
            "the played Digimon can't digivolve (permanent lock, Q5561)"
        );
        assert!(
            c.pending_future_leaves.iter().any(|f| f.iid == hud.iid
                && f.when_turn_count == 5
                && f.repeat
                && matches!(f.kind, FutureLeaveKind::Delete)),
            "deleted at each opponent-end timing after the play (Q5561/Q5562)"
        );
    }

    // The inherited play is BLOCKED (§15-1-3 effect-play lock), so neither the permanent
    // can't-digivolve lock nor the scheduled delete may land — they used to ride a forecast
    // `next_iid` that a blocked play leaves for the next card that really enters.
    #[test]
    fn a_blocked_play_lands_neither_rider() {
        let reg = Registry::new(vec![&CARD, &TOP, &HUDIE5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.cant_play_digimon_by_effect = Some(0);
        g.players[0].battle.push(inst(1, &["BT23-017", "T-TOP"]));
        g.players[0].hand = vec!["T-HUD".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HUD"),
            "the lock blocked the play — the [Hudie] Digimon stayed in hand"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Digivolve)))),
            "no can't-digivolve lock landed on anyone"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "no deletion is scheduled against a card this effect never played: {:?}",
            c.pending_future_leaves
        );
    }
}
