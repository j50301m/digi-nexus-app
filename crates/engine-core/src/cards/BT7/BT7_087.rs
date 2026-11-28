//! BT7-087 Koji Minamoto（源輝二） — Blue Tamer, play cost 3.
//! Effect: [Security] Play this card without paying its memory cost.
//!         [Main][Once Per Turn] You may place 5 cards with [Hybrid] in their traits from your hand
//!           under this Tamer in any order to digivolve it into a [MagnaGarurumon] in your hand for
//!           its digivolution cost as if this Tamer is a level 5 blue Digimon.
//! Inherited: [Your Turn][Once Per Turn] When an effect adds a card to your hand, gain 1 memory.
//!           Then, this Digimon can't be blocked for the turn.
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: Q1658, Q1659, Q1660, Q1662, §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_087::MAIN_GATE;
use crate::decision::prompt::catalog::bt7_087::PLACE_PICK;
/// Indices of [Hybrid]-trait cards in `player`'s HAND (the placement candidates).
fn hybrid_hand_indices(ctx: &Ctx) -> Vec<usize> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            ctx.registry
                .get(c)
                .filter(|d| crate::card_query::catalog::bt7_087::TRAIT_EXACT_1.matches(d))
                .map(|_| i)
        })
        .collect()
}

/// "as if this Tamer is a level 5 blue Digimon" — the reading the line check uses.
fn as_blue_lv5() -> RequirementMode {
    crate::effect_evolution::catalog::bt7_087::SOURCE_TREATED_AS.mode()
}

/// The hand slots holding a name-matching [MagnaGarurumon] this Tamer can reach (Q1662: only that
/// name).
fn magna_slots(ctx: &Ctx, tamer: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &tamer,
        CardZone::Hand,
        &as_blue_lv5(),
        LineScope::PrintedRequirements,
        None,
        &|d| crate::card_query::catalog::bt7_087::NAME_EXACT_1.matches(&d),
    )
}

/// `[Main]` legality gate (Q1660 /): ≥5 [Hybrid]-trait cards in hand. The digivolve sub-step
/// is optional, so a MagnaGarurumon in hand is NOT required to activate.
fn can_place_five(ctx: &Ctx) -> bool {
    ctx.self_iid.clone().is_some() && hybrid_hand_indices(ctx).len() >= 5
}

static MAIN_PLACE_THEN_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::Hand),
        accept: |d| crate::card_query::catalog::bt7_087::TRAIT_EXACT_1.matches(&d),
        count: CostCardCount::Exact(5),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(tamer) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        // Q1659: the digivolve is "you may" — a yes/no, then (only if a MagnaGarurumon remains in
        // hand after the placements) digivolve THIS Tamer into it for its printed cost (Q1662).
        // The hand is read AFTER the placements, so its index needs no shift arithmetic.
        let slots = magna_slots(ctx, tamer.clone());
        let cards = slots
            .iter()
            .filter_map(|&index| ctx.game.own_hand().get(index).cloned())
            .collect();
        let Some(&hand_index) = ctx
            .pick_from_cards_prompt(cards, 0, 1, &OPTIONAL_DIGIVOLVE_CARD_PICK)?
            .first()
            .and_then(|&choice| slots.get(choice))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: tamer,
            hand_index,
            // "as if this Tamer is a level 5 blue Digimon … for its digivolution cost".
            payment: Payment::PrintedCost { discount: 0 },
            requirements: as_blue_lv5(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    }),
});

fn card_added_memory_unblockable(ctx: &ActivationCtx) -> RunResult {
    // `[Your Turn]`: only on the controller's own turn (an opponent-turn counter adding to your hand
    // must not open it). The event fires for whoever's hand grew; this carrier reacts only on its turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        },
        // "Then, this Digimon can't be blocked for the turn" — a §12-1 unblockable restriction on the
        // carrier for the turn (aged like a DP buff).
        Op::Restrict {
            iid: me,
            restriction: Restriction::Unblockable,
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-087",
    name: "源輝二",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main][Once Per Turn]",
                "【メイン】［ターンに1回］",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main][Once Per Turn] You may place 5 cards with [Hybrid] in their traits from your hand under this Tamer in any order to digivolve it into a [MagnaGarurumon] in your hand for its digivolution cost as if this Tamer is a level 5 blue Digimon.",
                "【メイン】［ターンに1回］自分の手札から、特徴に「ハイブリッド体」を持つカード5枚を好きな順番でこのテイマーの下に置くことで、このテイマーを青のLv.5のデジモンとして扱い手札の「マグナガルルモン」に進化コストを支払って進化できる。",
                "【主要】［每回合1次］從我方手牌中，將5張擁有「混合體」特徵的卡片依任意順序放置在此馴獸師下面，可使此馴獸師作為藍色Lv.5的數碼寶貝耗費進化消耗值進化成手牌中的「鎧甲加魯魯獸」。",
                "【主要】[每回合1次]可从我方的手牌中，将5张拥有“混合体”特征的卡牌自选顺序置于此驯兽师的下方，并可以将此驯兽师视为Lv.5的蓝色数码宝贝支付进化费用进化成手牌中的“盔甲加鲁鲁兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an effect adds a card to your hand, gain 1 memory. Then, this Digimon can't be blocked for the turn.",
                "【自分のターン】［ターンに1回］自分の手札が効果で増えたとき、メモリーを+1する。その後、このターンの間、このデジモンはブロックされない。",
                "【我方回合】［每回合1次］我方的手牌因效果增加時，記憶體+1。之後，在這個回合，此數碼寶貝不會遭到格擋。",
                "【我方的回合】[每回合1次]当我方的手牌因效果而增加时，内存值+1。此后，本回合中，此数码宝贝不会被阻挡。",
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
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: Some(EffectCondition::AtActivation(can_place_five)),
                stages: &MAIN_PLACE_THEN_DIGIVOLVE_STAGES,
            },
        ),
        // Inherited (M10): [Your Turn][Once Per Turn] when an effect adds a card to your hand, gain 1
        // memory, then this Digimon can't be blocked for the turn.
        Effect::new(
            When::CardAddedToHand,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| card_added_memory_unblockable(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A name-exact MagnaGarurumon with a real printed Lv.5-blue line (cost 4 = BT7-029).
    static MAGNA: CardDef = CardDef {
        number: "T-MAG",
        name: "マグナガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
        ..CardDef::EMPTY
    };
    // [Hybrid]-trait Digimon (the hand placement fodder).
    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "ヴォルフモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    // A Digimon whose `[Main]` does an EFFECT draw — the M10 producer for the inherited test.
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
    // A plain Lv.5 blue carrier for the inherited (so the inherited box sits on a Digimon).
    static BLUELV5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The sentence names BLUE Lv.5 only: a MagnaGarurumon whose line wants a RED Lv.5 is out of
    // reach, so the placements happen, the digivolve is never offered and nothing is paid.
    #[test]
    fn a_source_the_printed_line_rejects_asks_nothing() {
        static MAGNA_RED_LINE: CardDef = CardDef {
            number: "T-MAGR",
            name: "マグナガルルモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(5),
                cost: 4,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MAGNA_RED_LINE, &HYBRID, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT7-087"]));
        g.players[0].hand = vec![
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-MAGR".into(),
        ];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut yesno = 0;
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                yesno += 1;
            }
            r = match kind {
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2, 3, 4]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yesno += 1;
                    {
                        let answer = crate::card_test_choices::first_complete_selection(
                            &e.decision().unwrap().kind,
                        );
                        crate::cards::common::resume_with_placement_order(&mut e, answer)
                    }
                }
                _ => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            yesno, 1,
            "only the activation gate — the digivolve gate has nothing to offer"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Tamer instance");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT7-087"),
            "the Tamer is still the top card — nothing digivolved"
        );
        assert_eq!(c.players[0].hand, ["T-MAGR"], "the card stayed in hand");
        assert_eq!(c.memory, 8, "nothing was paid");
    }

    // [Main]: place 5 [Hybrid] hand cards under the Tamer, then digivolve into MagnaGarurumon for its
    // printed cost (4). The MagnaGarurumon target survives the 5 placements (it's the 6th hand card).
    #[test]
    fn main_places_five_from_hand_and_digivolves_into_magna() {
        let reg = Registry::new(vec![&CARD, &MAGNA, &HYBRID, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT7-087"])); // Koji (the Tamer, self)
        // Hand: 5 Hybrid + 1 MagnaGarurumon (the digivolve target).
        g.players[0].hand = vec![
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-MAG".into(),
        ];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChooseCards { options, .. } => {
                    // Only the 5 Hybrid cards are candidates (the MagnaGarurumon is excluded).
                    assert_eq!(options.iter().filter(|c| *c == "T-HYB").count(), 5);
                    assert!(
                        !options.iter().any(|c| c == "T-MAG"),
                        "MagnaGarurumon not a placement candidate"
                    );
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2, 3, 4]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                } // opt in to digivolve
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Tamer instance");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-MAG"),
            "digivolved into MagnaGarurumon"
        );
        assert!(
            host.stack().contains(&"BT7-087".to_string()),
            "Koji is now a digivolution card"
        );
        assert_eq!(
            host.stack().iter().filter(|c| *c == "T-HYB").count(),
            5,
            "the 5 [Hybrid] hand cards were placed under the Tamer"
        );
        assert_eq!(
            c.memory, 4,
            "paid MagnaGarurumon's printed digivolve cost (4)"
        );
        // Hand emptied of the 5 Hybrids + the digivolved MagnaGarurumon (the §8-1-3 draw added 1).
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-MAG"),
            "MagnaGarurumon left the hand"
        );
    }

    // Q1660: the [Main] is NOT offered with only 4 [Hybrid] cards in hand.
    #[test]
    fn main_not_offered_with_fewer_than_five_hybrid_in_hand() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &MAGNA, &HYBRID, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["BT7-087"]));
        g.players[0].hand = vec![
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-MAG".into(),
        ]; // 4 Hybrid
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "with only 4 Hybrid in hand the [Main] must NOT be offered (Q1660)"
        );
        g.players[0].hand.push("T-HYB".into()); // now 5 Hybrid
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "with 5 Hybrid in hand the [Main] is offered"
        );
    }

    // Inherited (M10): an effect draw (Drawmon's `[Main]`) grows the controller's hand → the buried
    // Koji's inherited box gains 1 memory AND makes the carrier unblockable for the turn.
    #[test]
    fn inherited_gains_memory_and_unblockable_on_effect_hand_add() {
        let reg = Registry::new(vec![&CARD, &DRAWER, &BLUELV5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 30;
        // iid 1: a Lv.5 carrier with Koji buried (the inherited reactor) — must NOT be summoning-sick
        // for the later unblockable to matter, but the grant lands regardless.
        g.players[0].battle.push(inst(1, &["BT7-087", "T-B5"]));
        g.players[0].battle.push(inst(2, &["T-DRAW"])); // the effect-draw producer
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, 3,
            "gained 1 memory (2 → 3) from the inherited box"
        );
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert!(
            carrier
                .buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Unblockable)),
            "the carrier (iid 1) was granted unblockable for the turn"
        );
    }

    // The inherited does NOT fire on the rule turn-draw (only an EFFECT-driven hand-add counts).
    #[test]
    fn inherited_not_offered_on_rule_turn_draw() {
        let reg = Registry::new(vec![&CARD, &BLUELV5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Draw; // advancing FROM Draw fires the rule draw
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT7-087", "T-B5"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            assert!(
                !matches!(kind, DecisionKind::YesNo),
                "the inherited box must NOT be offered on the rule turn-draw"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 2, "the rule turn-draw drew 1 card");
        assert_eq!(
            c.memory, 2,
            "no memory gained — the inherited did not fire on the rule draw"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT7-087".into()];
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
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT7-087")),
            "Koji was played from security for free"
        );
    }

    // §15-7-4: declining the gate places nothing, digivolves nothing, spends no [Once Per Turn].
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &MAGNA, &HYBRID, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT7-087"]));
        g.players[0].hand = vec![
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-MAG".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 6, "the hand is untouched");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "nothing was placed under the Tamer"
        );
        assert_eq!(c.memory, 8, "no cost was paid");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining spent no [Once Per Turn] — the [Main] is still offered"
        );
    }

    #[test]
    fn inherited_mandatory_processing_has_no_decline() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &DRAWER, &BLUELV5, &FILL]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 2;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT7-087", "T-B5"]));
            g.players[0].battle.push(inst(2, &["T-DRAW"]));
            g.players[0].deck = vec!["T-FILL".into()];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
            assert_eq!(crate::memory_from(e.committed(), seat), 3);
            assert!(
                crate::collect_modifiers(e.committed(), &reg, 1)
                    .contains(&Modifier::Restrict(Restriction::Unblockable))
            );
        }
    }
}
