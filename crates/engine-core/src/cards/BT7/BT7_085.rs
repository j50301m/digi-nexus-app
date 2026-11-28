//! BT7-085 Takuya Kanbara（神原拓也） — Red Tamer, play cost 3.
//! Effect: [Security] Play this card without paying its memory cost.
//!         [Main][Once Per Turn] You may place 5 cards with [Hybrid] in their traits from your trash
//!           under this Tamer in any order to digivolve it into an [EmperorGreymon] in your hand for
//!           its digivolution cost as if this Tamer is a level 5 red Digimon.
//! Inherited: [Your Turn] This Digimon gets +2000 DP. While this Digimon has 10000 DP or more, it
//!           gains ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Q&A:
//!   Q1652: Placing five Hybrid cards does not require digivolving into EmperorGreymon.
//!   Q1653: Four Hybrid cards cannot be placed instead of five.
//!   Q1654: The level-5 red Digimon treatment applies only to this effect's EmperorGreymon digivolution.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_085::DIGIVOLVE_PICK;

use crate::decision::prompt::catalog::bt7_085::MAIN_GATE;
use crate::decision::prompt::catalog::bt7_085::PLACE_PICK;
/// Indices of [Hybrid]-trait cards in `player`'s trash (the placement candidates).
fn hybrid_trash_indices(ctx: &Ctx, player: Pid) -> Vec<usize> {
    ctx.game
        .trash(player)
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            ctx.registry
                .get(c)
                .filter(|d| crate::card_query::catalog::bt7_085::TRAIT_EXACT_1.matches(d))
                .map(|_| i)
        })
        .collect()
}

/// "as if this Tamer is a level 5 red Digimon" — the reading the line check uses.
fn as_red_lv5() -> RequirementMode {
    crate::effect_evolution::catalog::bt7_085::SOURCE_TREATED_AS.mode()
}

/// The hand slots holding a name-matching [EmperorGreymon] this Tamer can reach (Q1654: no other
/// Lv.6).
fn emperor_slots(ctx: &Ctx, tamer: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &tamer,
        CardZone::Hand,
        &as_red_lv5(),
        LineScope::PrintedRequirements,
        None,
        &|d| crate::card_query::catalog::bt7_085::NAME_EXACT_1.matches(&d),
    )
}

/// `[Main]` legality gate (Q1653 /): ≥5 [Hybrid]-trait cards in the trash. The digivolve
/// sub-step is optional, so an EmperorGreymon in hand is NOT required to activate.
fn can_place_five(ctx: &Ctx) -> bool {
    ctx.self_iid.clone().is_some() && hybrid_trash_indices(ctx, ctx.controller).len() >= 5
}

static MAIN_PLACE_THEN_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
        host: CostPlacementHost::This,
        accept: |d| crate::card_query::catalog::bt7_085::TRAIT_EXACT_1.matches(&d),
        count: CostCardCount::Exact(5),
        auto_all: false,
        prompt: &PLACE_PICK,
        below_top: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(tamer) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        {
            // Q1652: the digivolve is "you may" — a yes/no, then (only if an EmperorGreymon is in
            // hand) digivolve THIS Tamer into it for its printed cost (Q1654: only EmperorGreymon).
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            let slots = emperor_slots(ctx, tamer.clone());
            let opts: Vec<CardId> = slots.iter().filter_map(|&i| hand.get(i).cloned()).collect();
            let Some(&chosen_index) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
                .first()
                .and_then(|&j| slots.get(j))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: tamer,
                hand_index: chosen_index,
                // "as if this Tamer is a level 5 red Digimon … for its digivolution cost".
                payment: Payment::PrintedCost { discount: 0 },
                requirements: as_red_lv5(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT7-085",
    name: "神原拓也",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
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
                "[Main][Once Per Turn] You may place 5 cards with [Hybrid] in their traits from your trash under this Tamer in any order to digivolve it into an [EmperorGreymon] in your hand for its digivolution cost as if this Tamer is a level 5 red Digimon.",
                "【メイン】［ターンに1回］自分のトラッシュから、特徴に「ハイブリッド体」を持つカード5枚を好きな順番でこのテイマーの下に置くことで、このテイマーを赤のLv.5のデジモンとして扱い手札の「カイゼルグレイモン」に進化コストを支払って進化できる。",
                "【主要】［每回合1次］從我方廢卡區中，將5張擁有「混合體」特徵的卡片依任意順序放置在此馴獸師下面，可使此馴獸師作為紅色Lv.5的數碼寶貝耗費進化消耗值進化成手牌中的「凱撒暴龍獸」。",
                "【主要】[每回合1次]可从我方的废弃区中，将5张拥有“混合体”特征的卡牌自选顺序置于此驯兽师的下方，并可以将此驯兽师视为Lv.5的红色数码宝贝支付进化费用进化成手牌中的“恺撒暴龙兽”。",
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
    ],
    // Inherited `[Your Turn]`: +2000 DP, and ＜Security Attack +1＞ while effective DP ≥10000 (M11).
    // Two persistents: the DP grant (DpAndKeyword) is a SIBLING of the threshold grant, so its +2000
    // IS counted by the threshold's base-DP read (which only skips threshold grants).
    persistent: &[
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(2000)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::DpThresholdKeyword {
                min_dp: 10000,
                grants: &[Property::SecurityAttack(1)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A name-exact EmperorGreymon with a real printed Lv.5-red line (cost 4 = BT7-016).
    static EMPEROR: CardDef = CardDef {
        number: "T-EMP",
        name: "カイゼルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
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
    // [Hybrid]-trait Digimon (the placement fodder) — WITH DP so a placed-under card is benign.
    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "アグニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    // A non-Hybrid Digimon in trash (must NOT be a placement candidate).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.5 red Digimon to carry the Takuya inherited box (for the DP/SecA threshold test).
    static REDLV5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000), // 8000 + 2000 = 10000 → threshold met on your turn
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static REDLV5_LOW: CardDef = CardDef {
        number: "T-R5L",
        name: "Red5lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000), // 7000 + 2000 = 9000 → below threshold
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

    // [Main]: place 5 [Hybrid] trash cards under the Tamer, then digivolve into EmperorGreymon for
    // its printed cost (4). The Tamer becomes a digivolution card; the 5 Hybrids + Tamer are under it.
    #[test]
    fn main_places_five_and_digivolves_into_emperor() {
        let reg = Registry::new(vec![&CARD, &EMPEROR, &HYBRID, &PLAIN, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT7-085"])); // Takuya (the Tamer, self)
        g.players[0].hand = vec!["T-EMP".into()]; // EmperorGreymon to digivolve into
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        // 5 Hybrid in trash (placement fodder) + 1 non-Hybrid (must be excluded).
        g.players[0].trash = vec![
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-HYB".into(),
            "T-PLN".into(),
        ];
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
                    // Only the 5 Hybrid cards are candidates (the non-Hybrid is filtered out).
                    assert_eq!(options.iter().filter(|c| *c == "T-HYB").count(), 5);
                    assert!(!options.iter().any(|c| c == "T-PLN"), "non-Hybrid excluded");
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2, 3, 4]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                } // opt in to digivolve
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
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
            Some("T-EMP"),
            "digivolved into EmperorGreymon"
        );
        assert!(
            host.stack().contains(&"BT7-085".to_string()),
            "Takuya is now a digivolution card"
        );
        assert_eq!(
            host.stack().iter().filter(|c| *c == "T-HYB").count(),
            5,
            "the 5 [Hybrid] cards were placed under the Tamer"
        );
        // The non-Hybrid stays in the trash; cost 4 paid (memory 8 → 4).
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PLN".to_string()),
            "non-Hybrid not placed"
        );
        assert_eq!(
            c.memory, 4,
            "paid EmperorGreymon's printed digivolve cost (4)"
        );
    }

    // The sentence names RED Lv.5 only: an EmperorGreymon whose line wants a BLUE Lv.5 is out of
    // reach, so the placements happen, the digivolve is never offered and nothing is paid.
    #[test]
    fn a_source_the_printed_line_rejects_asks_nothing() {
        static EMPEROR_BLUE_LINE: CardDef = CardDef {
            number: "T-EMPB",
            name: "カイゼルグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            digivolve: &[DigivolveReq {
                colors: &[Color::Blue],
                level: Some(5),
                cost: 4,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EMPEROR_BLUE_LINE, &HYBRID, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT7-085"]));
        g.players[0].hand = vec!["T-EMPB".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[0].trash = vec!["T-HYB".into(); 5];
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
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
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
            Some("BT7-085"),
            "the Tamer is still the top card — nothing digivolved"
        );
        assert_eq!(c.players[0].hand, ["T-EMPB"], "the card stayed in hand");
        assert_eq!(c.memory, 8, "nothing was paid");
    }

    // Q1652: place 5 then DECLINE the digivolve — the 5 Hybrids + Tamer stay (the Tamer is still on
    // top, now with 5 digivolution cards under it), nothing digivolves.
    #[test]
    fn main_places_five_and_declines_digivolve() {
        let reg = Registry::new(vec![&CARD, &EMPEROR, &HYBRID, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT7-085"]));
        g.players[0].hand = vec!["T-EMP".into()];
        g.players[0].trash = vec!["T-HYB".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
        let mut gate_answered = false;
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
                        Answer::Indices(vec![]),
                    )
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2, 3, 4]),
                    )
                }
                // yes to the activation gate, no to the digivolve step
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let accept = !gate_answered;
                    gate_answered = true;
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(accept))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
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
            Some("BT7-085"),
            "Tamer still on top (no digivolve)"
        );
        assert_eq!(
            host.stack().iter().filter(|c| *c == "T-HYB").count(),
            5,
            "5 Hybrids placed under"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-EMP".to_string()),
            "EmperorGreymon stays in hand"
        );
        assert_eq!(c.memory, 8, "no cost paid (digivolve declined)");
    }

    // Q1653: the [Main] is NOT offered with only 4 [Hybrid] cards in trash.
    #[test]
    fn main_not_offered_with_fewer_than_five_hybrid() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &EMPEROR, &HYBRID, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["BT7-085"]));
        g.players[0].hand = vec!["T-EMP".into()];
        g.players[0].trash = vec!["T-HYB".into(); 4]; // only 4
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "with only 4 Hybrid in trash the [Main] must NOT be offered (Q1653)"
        );
        g.players[0].trash.push("T-HYB".into()); // now 5
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "with 5 Hybrid in trash the [Main] is offered"
        );
    }

    // Inherited (M11): on YOUR turn, a Lv.5 red carrier with Takuya buried gets +2000 DP, and when
    // that brings it to ≥10000 it ALSO gains ＜Security Attack +1＞; a carrier that stays <10000 does NOT.
    #[test]
    fn inherited_dp_and_security_attack_threshold() {
        let reg = Registry::new(vec![&CARD, &REDLV5, &REDLV5_LOW]);
        let mut g = Game::new();
        g.turn = 0; // YOUR turn → the [Your Turn] inherited is live
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        // iid 1: 8000-DP Lv.5 with Takuya under it → 8000 + 2000 = 10000 (threshold MET).
        g.players[0].battle.push(inst(1, &["BT7-085", "T-R5"]));
        // iid 2: 7000-DP Lv.5 with Takuya under it → 7000 + 2000 = 9000 (threshold NOT met).
        g.players[0].battle.push(inst(2, &["BT7-085", "T-R5L"]));
        let reg2 = reg;
        assert_eq!(
            crate::effective_dp(&g, &reg2, 1),
            10000,
            "+2000 on your turn"
        );
        assert!(
            crate::has_keyword(&g, &reg2, 1, Property::SecurityAttack(1)),
            "≥10000 DP → gains ＜Security Attack +1＞"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg2, 2),
            9000,
            "+2000 on your turn"
        );
        assert!(
            !crate::has_keyword(&g, &reg2, 2, Property::SecurityAttack(1)),
            "<10000 DP → does NOT gain ＜Security Attack +1＞"
        );
    }

    // Off-turn the inherited `[Your Turn]` +2000 is gone, so the 8000-DP carrier is below 10000 and
    // loses ＜Security Attack +1＞ too (the threshold is re-checked against the off-turn DP).
    #[test]
    fn inherited_inactive_off_turn() {
        let reg = Registry::new(vec![&CARD, &REDLV5]);
        let mut g = Game::new();
        g.turn = 1; // OPPONENT's turn → [Your Turn] persistent inactive
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT7-085", "T-R5"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "no +2000 off your turn"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "8000 < 10000 off-turn → no ＜Security Attack +1＞"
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
        g.players[0].security = vec!["BT7-085".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT7-085")),
            "Takuya was played from security for free"
        );
    }

    // §15-7-4: declining the gate places nothing and, since nothing activated, leaves the
    // [Once Per Turn] use unspent (§15-14-1) — the [Main] is still declarable.
    #[test]
    fn declining_the_main_gate_pays_nothing_and_keeps_the_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &EMPEROR, &HYBRID, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT7-085"]));
        g.players[0].hand = vec!["T-EMP".into()];
        g.players[0].trash = vec!["T-HYB".into(); 5];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-HYB").count(),
            5,
            "nothing left the trash"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "nothing was placed under the Tamer"
        );
        assert_eq!(c.memory, 8, "no digivolution cost paid");
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Once Per Turn] use is unspent"
        );
    }
}
