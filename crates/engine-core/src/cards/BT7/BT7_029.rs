//! BT7-029 MagnaGarurumon（マグナガルルモン） — Blue Digimon, Lv.6, DP 12000, play cost 12, Hybrid, [Cyborg], Variable.
//! Digivolve: Blue Lv.5: Cost 4.
//! Effect: [When Digivolving][When Attacking][Once Per Turn] You may return 1 card with [Hybrid] in
//!         its traits from this Digimon's digivolution cards to your hand to return 1 of your
//!         opponent's Digimon with the same level as the returned card to its owner's hand. Trash
//!         all of the digivolution cards of that Digimon.
//!         [Your Turn][Once Per Turn] When an effect adds a card to your hand, you may unsuspend 1
//!         of your Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1549, Q1550, Q1658, §15-14-1, §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_029::RETURN_CARD_PICK;
use crate::decision::prompt::catalog::bt7_029::RETURN_GATE;
use crate::decision::prompt::catalog::bt7_029::TARGET_PICK;

static RETURN_HYBRID_FOR_LEVEL_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnDigivolution {
        host: CostPlacementHost::This,
        accept: |d| crate::card_query::catalog::bt7_029::TRAIT_EXACT_1.matches(&d),
        prompt: &RETURN_CARD_PICK,
        to_deck_bottom: false,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let returned_level = paid
            .applied()
            .moved_card(0)
            .and_then(|card| ctx.registry.get(card))
            .map_or(CardNumber::ABSENT, |d| d.printed_level());

        // Ruling 57 invariant A: no printed level on the returned card ⇒ no bound to match.

        if !returned_level.exists() {
            return Ok(Outcome::Nothing);
        };
        let targets: Vec<Iid> = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
                    == returned_level
            })
            .collect();
        if targets.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(target) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &TARGET_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        // §4-7-8: the return ALSO trashes its digivolution + link cards — that IS the printed
        // "Trash all of the digivolution cards of that Digimon".
        Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
    }),
});

use crate::decision::prompt::catalog::bt7_029::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt7_029::UNSUSPEND_PICK;

/// box 2 (M10 `When::CardAddedToHand`): "[Your Turn][Once Per Turn] when an effect adds a card to
/// your hand, you may unsuspend 1 of your Digimon."
fn card_added_unsuspend(ctx: &ActivationCtx) -> RunResult {
    // `[Your Turn]`: the event fires for whoever's hand grew, but this box only applies on the
    // controller's own turn (an opponent-turn counter that adds to your hand must NOT open it).
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.all_digimons(Filter::your_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNSUSPEND_GATE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &UNSUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-029",
    name: "マグナガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Hybrid,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][When Attacking][Once Per Turn]",
                "【進化時】【アタック時】［ターンに1回］",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving][When Attacking][Once Per Turn] You may return 1 card with [Hybrid] in its traits from this Digimon's digivolution cards to your hand to return 1 of your opponent's Digimon with the same level as the returned card to its owner's hand. Trash all of the digivolution cards of that Digimon.",
                "【進化時】【アタック時】［ターンに1回］このデジモンの進化元から、特徴に「ハイブリッド体」を持つカード1枚を手札に戻すことで、戻したカードと同じLv.の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
                "【進化時】【攻擊時】［每回合1次］從此數碼寶貝的進化元中，將1張擁有「混合體」特徵的卡片放回手牌，並將對方1隻和放回手牌的卡片相同Lv.的數碼寶貝放回手牌。廢除該數碼寶貝持有的進化元卡。",
                "【进化时】【攻击时】[每回合1次]可从此数码宝贝的进化源中，将1张拥有“混合体”特征的卡牌放回到手牌中，并将对方1只与放回的卡牌等级相同的数码宝贝放回到其手牌中。丢弃该数码宝贝的所有进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an effect adds a card to your hand, you may unsuspend 1 of your Digimon.",
                "【自分のターン】［ターンに1回］効果で自分の手札が増えたとき、自分のデジモン1体をアクティブにできる。",
                "【我方回合】［每回合1次］以效果增加我方的手牌時，我方1隻數碼寶貝可置為活動狀態。",
                "【我方的回合】[每回合1次]当我方的手牌因效果增加时，可以将我方的1只数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &RETURN_HYBRID_FOR_LEVEL_STAGES,
            },
        ),
        // box 2 (M10): [Your Turn][Once Per Turn] when an effect adds a card to your hand, you may
        // unsuspend 1 of your Digimon. `[Your Turn]` scoped via the broadcast event's `player` (it
        // only fires on the controller's hand-add) + the turn gate in the run is implicit (the event
        // is enqueued for the hand-growing player; on the opponent's turn the OPP's effects grow the
        // OPP's hand, never reaching this card). The §15-14-1 OPT key is `once_per_turn: true`.
        Effect::new(
            When::CardAddedToHand,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| card_added_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A [Hybrid]-trait Lv.5 digivolution card under MagnaGarurumon (the returnable cost card).
    static HYBRID5: CardDef = CardDef {
        number: "T-HYB5",
        name: "ガルムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    // Opponent Lv.5 (matches the returned card's level) and Lv.6 (does NOT).
    static FOE5: CardDef = CardDef {
        number: "T-FOE5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-FOE6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digimon whose `[Main]` does an EFFECT draw — the M10 producer that grows the controller's
    // hand by an effect (so `When::CardAddedToHand` fires).
    static DRAWER: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // box 1 via [When Digivolving]: opt in, return the [Hybrid] Lv.5 under-card to hand, then return
    // the SAME-level (Lv.5) opponent Digimon to its owner's hand (its digivolution cards trashed).
    #[test]
    fn digivolving_returns_hybrid_and_same_level_foe() {
        let reg = Registry::new(vec![&CARD, &SRC5, &HYBRID5, &FOE5, &FOE6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        // Source stack bottom→top: HYBRID5, SRC5 (top). After digivolve: HYBRID5, SRC5, MagnaGarurumon.
        g.players[0]
            .battle
            .push(inst(1, &["T-HYB5", "T-SRC5"], false));
        g.players[0].hand = vec!["BT7-029".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        // Opp Lv.5 (matches) with a digivolution card to verify §4-7-8 trash; opp Lv.6 (no match).
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FOE5"], false)); // Lv.5, 1 digi-card
        g.players[1].battle.push(inst(11, &["T-FOE6"], false)); // Lv.6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt in
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the [Hybrid] under-card
                DecisionKind::ChooseDigimon { options, .. } => {
                    if e.decision()
                        .is_some_and(|d| d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()))
                    {
                        assert_eq!(
                            options,
                            vec![1u32],
                            "the active source remains a legal unsuspend target"
                        );
                        e.answer_choice(Answer::Iids(vec![1]))
                    } else {
                        assert_eq!(
                            options,
                            vec![10u32],
                            "only the Lv.5 foe matches the returned card's level"
                        );
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The [Hybrid] under-card returned to hand.
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HYB5"),
            "[Hybrid] card returned to hand"
        );
        let magna = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            magna.stack(),
            vec!["T-SRC5".to_string(), "BT7-029".to_string()],
            "under-card gone"
        );
        // The Lv.5 foe returned to its owner's hand; its digivolution card trashed (§4-7-8).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.5 foe left the field"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-FOE5"),
            "foe top returned to owner's hand"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-FILL"),
            "its digivolution card trashed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 foe is untouched"
        );
    }

    // Declining the gate does nothing (and the [Hybrid] under-card stays).
    #[test]
    fn declining_the_gate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &SRC5, &HYBRID5, &FOE5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-HYB5", "T-SRC5"], false));
        g.players[0].hand = vec!["BT7-029".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "foe untouched"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack(),
            vec![
                "T-HYB5".to_string(),
                "T-SRC5".to_string(),
                "BT7-029".to_string()
            ],
            "the [Hybrid] under-card stays on decline"
        );
    }

    // The same single [Once Per Turn] key spans both timings (Q1550): after firing at [When
    // Digivolving] this turn, an attack the SAME turn offers NO second activation.
    #[test]
    fn one_per_turn_key_shared_across_digivolve_and_attack() {
        let reg = Registry::new(vec![&CARD, &SRC5, &HYBRID5, &FOE5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-HYB5", "T-SRC5"], false));
        g.players[0].hand = vec!["BT7-029".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE5"], true)); // suspended → attackable later
        let mut e = Engine::new(g, &reg);
        // Digivolve and DECLINE the box (declining does NOT spend the OPT key — Outcome::Nothing).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // Now ATTACK the suspended foe — the box is offered again (a decline never spent the key).
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                saw_gate = true;
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert!(
            saw_gate,
            "the box is offered on attack since the digivolve decline didn't spend the key"
        );
    }

    // box 2 (M10 `When::CardAddedToHand`): an EFFECT draw (Drawmon's `[Main]`) grows your hand →
    // the box offers to unsuspend 1 of your suspended Digimon; opting in unsuspends the chosen one.
    #[test]
    fn box2_unsuspends_on_effect_hand_add() {
        let reg = Registry::new(vec![&CARD, &DRAWER, &SRC5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT7-029"], false)); // MagnaGarurumon (box 2 reactor)
        // A SUSPENDED Digimon of mine WITH DP (T-SRC5 = 9000) — a 0-DP card would be rule-deleted.
        g.players[0].battle.push(inst(2, &["T-SRC5"], true));
        g.players[0].battle.push(inst(3, &["T-DRAW"], false)); // Drawmon (the effect-draw producer)
        g.players[0].deck = vec!["T-FILL".into()]; // a card to draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut saw_unsuspend_pick = false;
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt in to the box-2 gate
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![1u32, 2, 3],
                        "active and suspended Digimon are candidates"
                    );
                    saw_unsuspend_pick = true;
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_unsuspend_pick,
            "box 2 offered the unsuspend pick after the effect draw"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the effect drew a card"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the chosen Digimon was unsuspended by box 2"
        );
    }

    // BUG 2 (M10): box 1's `Op::ReturnDigivolutionCardToHand` (returning the [Hybrid] under-card to
    // MY hand) is itself "an effect adds a card to your hand" — so box 2 MUST fire off it and offer
    // to unsuspend 1 of my Digimon. Isolated to the `Op::ReturnDigivolutionCardToHand` choke: there
    // is NO matching opponent target (the only foe is Lv.6, the returned card is Lv.5), so box 1
    // emits ONLY the under-card return (no `Op::ReturnToHand` add to the opponent's hand), making
    // that return the SOLE hand-add to me. Revert the enqueue in `return_digivolution_card_to_hand`
    // and box 2 is never offered (the unsuspend pick is never reached) → this fails.
    #[test]
    fn box2_fires_on_return_digivolution_card_to_hand() {
        let reg = Registry::new(vec![&CARD, &SRC5, &HYBRID5, &FOE6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        // MagnaGarurumon digivolves from this stack: HYBRID5 (Lv.5 [Hybrid] under-card), SRC5 (top).
        g.players[0]
            .battle
            .push(inst(1, &["T-HYB5", "T-SRC5"], false));
        // A SUSPENDED own Digimon WITH DP (9000) — the box-2 unsuspend candidate.
        g.players[0].battle.push(inst(2, &["T-SRC5"], true));
        g.players[0].hand = vec!["BT7-029".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 digivolve draw
        // ONLY a Lv.6 opponent Digimon — does NOT match the returned Lv.5 card, so box 1 returns the
        // [Hybrid] card but adds nothing to the opponent's hand (no `Op::ReturnToHand`).
        g.players[1].battle.push(inst(10, &["T-FOE6"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_unsuspend_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // Both box-1 and box-2 gates: opt in.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // box 1's cost pick: the [Hybrid] under-card (Indices).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // box 2's unsuspend pick (Iids): only the suspended own Digimon (iid 2) is a candidate.
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![1u32, 2],
                        "active and suspended own Digimon are box-2 candidates"
                    );
                    saw_unsuspend_pick = true;
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_unsuspend_pick,
            "box 2 fired off the Op::ReturnDigivolutionCardToHand hand-add and offered the unsuspend pick"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HYB5"),
            "the [Hybrid] under-card was returned to my hand (the box-2 trigger source)"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "box 2 unsuspended the chosen Digimon"
        );
        // The Lv.6 foe is untouched (it never matched the returned Lv.5 card).
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 foe is untouched"
        );
    }

    // box 2 does NOT fire on the RULE turn-draw (only an EFFECT-driven hand-add counts, Q1658):
    // advancing into the Draw phase draws 1 by rule, which must not open the box. iid 2 carries a
    // `SkipUnsuspend` marker so it STAYS suspended through the unsuspend phase — i.e. a live box-2
    // candidate AT the moment of the rule draw — so if the rule draw (wrongly) fired box 2, a
    // YesNo would appear. It must not. Revert the `source.is_some()` gate on `Op::Draw` and this
    // fails (the rule draw would open the box).
    #[test]
    fn box2_not_offered_on_rule_turn_draw() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Draw; // advancing FROM Draw fires the §6-3 rule draw, then → Breeding
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT7-029"], false));
        // A suspended candidate WITH DP (T-SRC5 = 9000); starting at Draw, the unsuspend phase has
        // already passed, so it simply stays suspended — a live box-2 candidate at the rule draw.
        g.players[0].battle.push(inst(2, &["T-SRC5"], true));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            assert!(
                !matches!(kind, DecisionKind::YesNo),
                "box 2 must NOT be offered on the rule turn-draw"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        // The rule draw happened (deck shrank) but box 2 never fired (the candidate stayed suspended).
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 2, "the rule turn-draw drew 1 card");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the candidate is still suspended — box 2 did not fire on the rule draw"
        );
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    fn selection_b_pick(chosen: Option<crate::Iid>) -> Answer {
        Answer::Iids(chosen.into_iter().collect())
    }

    #[test]
    fn selection_b_hand_add_keeps_active_targets_and_opt_choice() {
        let plain = &crate::cards::card_st1_03::CARD;
        // DRAWER is an explicit repeatable effect-draw fixture.
        let registry = Registry::new(vec![&CARD, plain, &DRAWER]);
        for chosen in [Some(2), Some(3), None] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[CARD.number], false),
                selection_b_instance(2, &[plain.number], false),
                selection_b_instance(3, &[plain.number], true),
                selection_b_instance(4, &[DRAWER.number], false),
            ];
            game.players[0].deck = vec![plain.number.into(); 3];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::ActivateMain { iid: 4 },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        saw = true;
                        selection_b_options(d, &[1, 2, 3, 4]);
                        selection_b_pick(chosen)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(saw);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != Some(3)))
            );
            let mut second = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::ActivateMain { iid: 4 },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        second = true;
                        selection_b_pick(Some(3))
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert_eq!(second, chosen.is_none());
        }
    }

    #[test]
    fn formal_thomas_on_play_draw_keeps_active_targets_and_opt_choice() {
        let registry = crate::card_registry();
        let producer = &crate::cards::card_bt4_093::CARD;
        let plain = &crate::cards::card_st1_03::CARD;
        let drawn = &crate::cards::card_st1_04::CARD;
        assert_eq!(
            (producer.card_type, producer.play_cost),
            (CardType::Tamer, CardNumber::new(3))
        );
        let physical_count = |g: &Game| -> usize {
            g.players
                .iter()
                .map(|p| {
                    p.hand.len()
                        + p.deck.len()
                        + p.trash.len()
                        + p.security.len()
                        + p.battle
                            .iter()
                            .map(|i| i.stack().len() + i.links().len())
                            .sum::<usize>()
                })
                .sum()
        };
        for chosen in [Some(2), Some(3), None] {
            // Both events come from legal paid plays of the official Thomas card and its printed On Play draw.
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[CARD.number], false),
                selection_b_instance(2, &[plain.number], false),
                selection_b_instance(3, &[plain.number], true),
            ];
            game.players[0].hand = vec![producer.number.into(); 2];
            game.players[0].deck = vec![drawn.number.into(); 4];
            let total = physical_count(&game);
            let mut engine = Engine::new(game, &registry);
            let mut offered = false;
            let first = selection_b_drive(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
                |d, g| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        offered = true;
                        selection_b_options(d, &[1, 2, 3]);
                        assert_eq!(g.memory, 7);
                        assert_eq!(
                            g.players[0].deck.len(),
                            3,
                            "the official On Play draw precedes MagnaGarurumon's choice"
                        );
                        assert_eq!(g.players[0].hand.len(), 2);
                        assert_eq!(
                            g.players[0]
                                .hand
                                .iter()
                                .filter(|c| *c == drawn.number)
                                .count(),
                            1
                        );
                        assert!(
                            g.players[0]
                                .battle
                                .iter()
                                .any(|i| i.stack_top().is_some_and(|c| c == producer.number))
                        );
                        assert_eq!(physical_count(g), total);
                        selection_b_pick(chosen)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(offered);
            assert!(first.iter().any(|step| step.events.iter().any(|event| matches!(event, ClientEvent::EffectActivated { source, owner: 0, .. } if source.card.as_deref() == Some(producer.number)))));
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != Some(3)))
            );
            assert_eq!(physical_count(engine.game()), total);
            let mut second_offered = false;
            let second = selection_b_drive(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
                |d, g| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        second_offered = true;
                        selection_b_options(d, &[1, 2, 3]);
                        assert_eq!(g.memory, 4);
                        assert_eq!(g.players[0].deck.len(), 2);
                        assert_eq!(physical_count(g), total);
                        selection_b_pick(Some(2))
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert_eq!(
                second_offered,
                chosen.is_none(),
                "same-state acceptance spends OPT and declining leaves it available for the second real draw"
            );
            assert!(second.iter().any(|step| step.events.iter().any(|event| matches!(event, ClientEvent::EffectActivated { source, owner: 0, .. } if source.card.as_deref() == Some(producer.number)))));
            assert_eq!(engine.game().memory, 4);
            assert_eq!(engine.game().players[0].deck.len(), 2);
            assert_eq!(
                engine.game().players[0].hand,
                vec![drawn.number.to_string(); 2]
            );
            assert_eq!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .filter(|i| i.stack_top().is_some_and(|c| c == producer.number))
                    .count(),
                2,
                "the two Tamer producers never enter the Digimon selection"
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2 && !i.suspended)
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != Some(3)))
            );
            assert_eq!(physical_count(engine.game()), total);
        }
    }
}
