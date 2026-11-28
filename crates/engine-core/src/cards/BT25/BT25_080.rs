//! BT25-080 Witchmon（ウィッチモン） — Digimon / Purple / Lv.4 / DP 6000 / play 5 / Champion / Data /
//!   [Wizard]/[Titan]/[TS].
//! Digivolve: Purple Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Attacking] [Once Per Turn] By trashing 1 card in your hand, you may return
//!     1 [Titan] trait card from your trash to the hand. After, if played by an effect, delete 1
//!     of your opponent's level 5 or lower Digimon.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When your hand is trashed from, if this Digimon has the [Titan]
//!     trait, delete 1 of your opponent's level 4 or lower Digimon.
//! (ja) 【登場時】【アタック時】[ターン1回]自分の手札1枚を破棄することで、自分のトラッシュから、
//!   特徴「タイタン族」を持つカード1枚を手札に戻せる。さらに、効果で登場していたなら、Lv.5以下の
//!   相手のデジモン1体を消滅させる。
//! Q&A: Q6382 — the "After" rider CANNOT be processed without paying the "by" cost. Q6383 — the
//!   JUST-TRASHED cost card is itself a legal return target (the return list is read on the
//!   post-cost trash, so it is there at its real index), though its own "when trashed from the
//!   hand" effect then can't fire. Q6384 — the cost trash DOES fire "when
//!   your hand is trashed from" reactors (incl. other copies' inherited box). Q6385 — once the
//!   cost is paid and this card was played by an effect, the delete is MANDATORY. Q6715 — a
//!   chosen Digi-Egg card returns to the BOTTOM of the digi-egg deck instead of the hand (D5;
//!   handled by the shared hand-return routing).
//!
//! References: Q6255, §15-14-1, §15-7-4, §15-7-5, §4-27.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_080::COST_GATE;
use crate::decision::prompt::catalog::bt25_080::INH_DELETE_PICK;
use crate::decision::prompt::catalog::bt25_080::RETURN_PICK;
use crate::decision::prompt::catalog::bt25_080::RIDER_DELETE_PICK;
use crate::decision::prompt::catalog::bt25_080::TRASH_PICK;

/// [Titan] trait cards in your trash (ANY card type — JA カード), with their trash indices.
fn titan_trash_slots(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| crate::card_query::catalog::bt25_080::TRAIT_EXACT_1.matches(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// Main box: by trashing 1 hand card, return 1 [Titan] card from the trash; after, if this
/// instance was PLAYED BY AN EFFECT (persisted marker), delete 1 opp Lv.5-or-lower Digimon.
static TRASH_RETURN_THEN_RIDER_CAPTURE: Capture<(), bool> = Capture::new(
    |ctx, _| {
        // The [When Attacking] arm: defensively gate on the attacker being self.
        if let Event::Attacking { iid, .. } = ctx.event.clone()
            && ctx.self_iid.clone() != Some(iid)
        {
            return Ok(None);
        }

        if ctx.game.own_hand().is_empty() {
            return Ok(None); // §15-7-2 fail-closed: the "by" cost needs a hand card
        }
        // "if played by an effect" — the A4 persisted instance marker (holds at attack time too).
        let by_effect = ctx
            .self_iid
            .clone()
            .clone()
            .and_then(|iid| crate::find_instance(ctx.game, iid))
            .and_then(|(pi, ix)| ctx.game.battle(pi).nth(ix))
            .is_some_and(|i| i.entered_by_effect());
        // §15-7-5 (ruling 99): what the paid half could achieve — a [Titan] card to return, a legal
        // rider target — is the benefit's own business and never withholds the offer.
        Ok(Some(by_effect))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let by_effect = *input.captured();
            let p = ctx.controller;
            let mut ops: Vec<Op> = Vec::new();
            // Q6383 / §15-8-3-7: the return list is read on the trash the cost left behind, so
            // the card it just trashed is an ordinary candidate at its real index. 「戻せる」: the
            // return may be declined once the cost is paid (Q6255).
            let titans = titan_trash_slots(ctx);
            if !titans.is_empty() {
                let cards: Vec<CardId> = titans.iter().map(|(_, c)| c.clone()).collect();
                if let Some(&pos) = ctx
                    .pick_from_cards_prompt(cards, 0, 1, &RETURN_PICK)?
                    .first()
                    && let Some((trash_idx, _)) = titans.get(pos)
                {
                    ops.push(Op::MoveToHand {
                        player: p,
                        zone: CardZone::Trash,
                        indices: vec![*trash_idx],
                    });
                }
            }
            if !by_effect {
                return Ok(Outcome::Sequence(ops));
            }
            // 「さらに」stays under the same "by" (Q6382) and is mandatory (Q6385); its target is
            // chosen on the board the return left behind.
            if ops.is_empty() {
                return rider_delete(ctx);
            }
            Ok(Outcome::then_sequence(ops, |ctx, _applied| {
                rider_delete(ctx)
            }))
        }),
    }),
);

/// Q6385: once the cost is paid, the by-effect delete is MANDATORY.
fn rider_delete(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(
        ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(5),
            false,
            &RIDER_DELETE_PICK,
        )?
        .map(|t| vec![Op::Delete { iid: t }])
        .unwrap_or_default(),
    ))
}

/// Inherited `[All Turns][OPT]`: when YOUR hand is trashed from, if the HOST has the [Titan]
/// trait (live top read), delete 1 opp Lv.4-or-lower Digimon (mandatory).
fn inherited_hand_trashed_delete(ctx: &Ctx) -> RunResult {
    let Event::HandTrashedByEffect { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player != ctx.controller {
        return Ok(Outcome::Nothing); // "YOUR hand"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "if this Digimon has the [Titan] trait" — the CARRIER's current top, live.
    if !top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| crate::card_query::catalog::bt25_080::TRAIT_EXACT_1.matches(&d))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(4),
            false,
            &INH_DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing, // no candidate — silent no-op, the OPT key survives
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT25-080",
    name: "ウィッチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::WIZARD,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking] [Once Per Turn]",
                "【登場時】【アタック時】[ターン1回]",
                "【登場時】【攻擊時】［每回合1次］",
                "【登场时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] [Once Per Turn] By trashing 1 card in your hand, you may return 1 [Titan] trait card from your trash to the hand. After, if played by an effect, delete 1 of your opponent's level 5 or lower Digimon.",
                "【登場時】【アタック時】[ターン1回]自分の手札1枚を破棄することで、自分のトラッシュから、特徴「タイタン族」を持つカード1枚を手札に戻せる。さらに、効果で登場していたなら、Lv.5以下の相手のデジモン1体を消滅させる。",
                "【登場時】【攻擊時】［每回合1次］廢除我方手牌1張，從我方廢卡區中，可將1張擁有「泰坦族」特徵的卡片放回手牌。而且，若因效果登場，消滅對方1隻Lv.5以下的數碼寶貝。",
                "【登场时】【攻击时】[每回合1次]可丢弃我方的1张手牌，并可以从我方的废弃区中，将1张拥有“泰坦族”特征的卡牌放回到手牌中。接着，若是通过效果登场，则消灭对方1只等级不高于Lv.5的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your hand is trashed from, if this Digimon has the [Titan] trait, delete 1 of your opponent's level 4 or lower Digimon.",
                "【お互いのターン】[ターン1回]自分の手札が破棄されたとき、このデジモンが特徴「タイタン族」を持つなら、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］我方手牌被廢除時，若此數碼寶貝擁有「泰坦族」特徵，消滅對方1隻Lv.4以下的數碼寶貝。",
                "【双方的回合】[每回合1次]当我方的手牌被丢弃时，若此数码宝贝拥有“泰坦族”特征，则消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        // [On Play][When Attacking][Once Per Turn] — the M5 combined box (single OPT key).
        Effect::staged(
            When::WhenPlayedOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TRASH_RETURN_THEN_RIDER_CAPTURE.stage(),
            },
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_hand_trashed_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TITAN_CARD: CardDef = CardDef {
        number: "T-TITAN",
        name: "Titancardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TITAN],
        ..CardDef::EMPTY
    };
    // A [Titan] trait DIGI-EGG (the Q6715 case).
    static TITAN_EGG: CardDef = CardDef {
        number: "T-TEGG",
        name: "Titaneggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple],
        form: Form::InTraining,
        level: CardNumber::new(2),
        traits: &[crate::TypeTrait::TITAN],
        ..CardDef::EMPTY
    };
    // A [Titan]-trait Lv.6 top to bury Witchmon under (the inherited gate).
    static TITAN_TOP: CardDef = CardDef {
        number: "T-TTOP",
        name: "Titantopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::TITAN],
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A driver: `[Main]` trash 1 card from your own hand (feeds the inherited box).
    static DRIVER: CardDef = CardDef {
        number: "T-DRV",
        name: "Drivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashFromHand {
                            player: ctx.controller,
                            indices: vec![0],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &TITAN_CARD,
            &TITAN_EGG,
            &TITAN_TOP,
            &OPP5,
            &OPP6,
            &OPP4,
            &PLAIN,
            &DRIVER,
        ])
    }

    fn drive(e: &mut Engine, mut r: StepResult) -> StepResult {
        // Answer by decision kind: yes to gates, first option to picks.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().expect("opt")]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        r
    }

    // [On Play] (normal play): cost trash → return the [Titan] from the trash; NO rider delete
    // (not played by an effect).
    #[test]
    fn on_play_returns_titan_no_rider_on_normal_play() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-080".into(), "T-PLAIN".into()];
        g.players[0].trash = vec!["T-TITAN".into()];
        g.players[1].battle.push(inst(20, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(drive(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-TITAN"),
            "returned to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-PLAIN"),
            "the cost card trashed"
        );
        assert_eq!(
            c.players[1].battle.len(),
            1,
            "no rider delete on a normal play"
        );
    }

    // The rider persists to [When Attacking]: an instance PLAYED BY AN EFFECT earlier deletes an
    // opp Lv.5-or-lower when its combined box fires on the attack (A4 marker read).
    #[test]
    fn attack_rider_reads_the_persisted_by_effect_marker() {
        let reg = registry();
        let mut g = base();
        let mut w = inst(1, &["BT25-080"]);
        w.entered_by_effect = true; // played by an effect on an earlier turn
        g.players[0].battle.push(w);
        g.players[0].hand = vec!["T-PLAIN".into()];
        g.players[0].trash = vec!["T-TITAN".into()];
        g.players[1].battle.push(inst(20, &["T-OPP5"]));
        g.players[1].battle.push(inst(21, &["T-OPP6"])); // Lv.6 — NOT a legal rider target
        g.players[1].security = vec!["T-PLAIN".into()];
        g.players[1].deck = vec!["T-PLAIN".into(); 3];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(drive(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the Lv.5 was deleted by the rider (mandatory, Q6385)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the Lv.6 was not a target"
        );
        // Cost paid (T-PLAIN trashed) and the [Titan] returned to the hand.
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-PLAIN"),
            "the cost card trashed"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-TITAN"),
            "the [Titan] returned"
        );
    }

    // §15-7-4/-5 (ruling 99): a payable hand card but NOTHING to return (no [Titan] anywhere) and
    // no rider (a normal play) — the gate is still offered, and answering yes really trashes the
    // hand card.
    #[test]
    fn the_cost_gate_is_offered_with_nothing_to_return() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-080".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&COST_GATE)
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
                        == Some(&COST_GATE)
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
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to return");
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLAIN".to_string()],
            "the cost really was paid"
        );
        assert!(c.players[0].hand.is_empty(), "nothing came back");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Q6715 (D5): a chosen [Titan] DIGI-EGG goes to the BOTTOM of the digi-egg deck, not the hand.
    #[test]
    fn digi_egg_return_redirects_to_egg_deck_bottom() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-080".into(), "T-PLAIN".into()];
        g.players[0].trash = vec!["T-TEGG".into()];
        g.players[0].egg_deck = vec!["T-OPP4".into()]; // a marker card above the returned egg
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(drive(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|h| h == "T-TEGG"),
            "never reaches the hand"
        );
        assert_eq!(
            c.players[0].egg_deck.len(),
            2,
            "returned to the digi-egg deck"
        );
        assert_eq!(
            c.players[0].egg_deck.first().map(|card| card.as_str()),
            Some("T-TEGG"),
            "at the BOTTOM (index 0; the marker stays on top)"
        );
        assert!(
            c.players[0].trash.iter().all(|t| t != "T-TEGG"),
            "left the trash"
        );
    }

    // Inherited: your hand trashed by an effect + a [Titan] HOST top → delete 1 opp Lv.4-or-lower.
    #[test]
    fn inherited_fires_under_titan_top_only() {
        let reg = registry();
        // (a) Under a [Titan] top → the delete fires.
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-080", "T-TTOP"]));
        g.players[0].battle.push(inst(2, &["T-DRV"]));
        g.players[0].hand = vec!["T-PLAIN".into()];
        g.players[1].battle.push(inst(20, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(drive(&mut e, r), StepResult::Idle);
        assert!(
            e.committed().players[1].battle.is_empty(),
            "opp Lv.4 deleted (the cost trash of ANOTHER effect feeds this box, Q6384)"
        );
        // (b) Under a NON-[Titan] top → gated off, no delete.
        let mut g2 = base();
        g2.players[0].battle.push(inst(1, &["BT25-080", "T-OPP6"]));
        g2.players[0].battle.push(inst(2, &["T-DRV"]));
        g2.players[0].hand = vec!["T-PLAIN".into()];
        g2.players[1].battle.push(inst(20, &["T-OPP4"]));
        let mut e2 = Engine::new(g2, &reg);
        let r2 = e2.act(Action::ActivateMain { iid: 2 });
        assert_eq!(drive(&mut e2, r2), StepResult::Idle);
        assert_eq!(
            e2.committed().players[1].battle.len(),
            1,
            "no delete without the trait"
        );
    }

    // 「戻せる」: the return may be declined once the hand card is trashed; the mandatory rider
    // (Q6385) still fires, chosen on the board after the return step.
    #[test]
    fn paying_then_declining_the_return_still_runs_the_rider() {
        let reg = registry();
        let mut g = base();
        let mut w = inst(1, &["BT25-080"]);
        w.entered_by_effect = true;
        g.players[0].battle.push(w);
        g.players[0].hand = vec!["T-PLAIN".into()];
        g.players[0].trash = vec!["T-TITAN".into()];
        g.players[1].battle.push(inst(20, &["T-OPP5"]));
        g.players[1].security = vec!["T-PLAIN".into()];
        g.players[1].deck = vec!["T-PLAIN".into(); 3];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut declined = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let label = e.decision().and_then(|d| d.prompt.label.clone());
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } if label.as_ref() == Some(&RETURN_PICK) => {
                    assert_eq!(min, 0, "the return is optional after the cost");
                    declined = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(declined, "the return pick was offered");
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-PLAIN"),
            "the cost card trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-TITAN"),
            "the [Titan] stayed in the trash"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the rider delete still fired (Q6385)"
        );
    }
}
