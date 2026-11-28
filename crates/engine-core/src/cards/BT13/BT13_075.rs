//! BT13-075 Alphamon（アルファモン） — Digimon / Black / Lv.6 / DP 12000 / play 12 / digivolve Black 4 from Lv.5
//! Traits: Holy Warrior · Royal Knight · X-Antibody · Form Mega · Attribute Vaccine
//! [Effect] [On Play][When Digivolving] By placing 1 Digimon card with the [X Antibody] or [Royal
//!   Knight] trait from your trash as this Digimon's bottom digivolution card, all of your opponent's
//!   play cost 10 or higher Digimon can't attack players until the end of their turn.
//!   [All Turns][Once Per Turn] When an effect would remove this Digimon from the battle area, by
//!   returning 1 card with the [X Antibody] or [Royal Knight] trait from this Digimon's digivolution
//!   cards to the bottom of the deck, prevent that removal.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2312 a Digimon that BECOMES play cost 10+ AFTER this resolves still can't attack players;
//!   Q2313 an attack already DECLARED continues even if the attacker becomes 10+ mid-attack.
//!
//! References: §15-7, §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_075::PLACE_GATE;
use crate::decision::prompt::catalog::bt13_075::PLACE_PICK;
use crate::decision::prompt::catalog::bt13_075::PREVENT_COST_PICK;
use crate::decision::prompt::catalog::bt13_075::PREVENT_GATE;

/// A Digimon card with the [X-Antibody] or [Royal Knight] trait (alias-aware effective view).
fn x_or_rk_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt13_075::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt13_075::TRAIT_EXACT_2.matches(&d))
}
/// A card (any type) with the [X-Antibody] or [Royal Knight] trait — the prevent-cost under-card filter.
fn x_or_rk_trait(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt13_075::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt13_075::TRAIT_EXACT_2.matches(&d)
}

const ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost candidates: [X-Antibody]/[Royal Knight] Digimon in the trash.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
            host: CostPlacementHost::This,
            accept: x_or_rk_digimon,
            count: CostCardCount::Exact(1),
            auto_all: true,
            prompt: &PLACE_PICK,
            below_top: false,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            // "all of your opponent's play cost 10 or higher Digimon can't attack players until the
            // end of their turn" — the GG8 retroactive board bar (Q2312): a Digimon that climbs to
            // play cost ≥10 AFTER this resolves is barred too, since `attack_legal` re-reads the
            // attacker's cost live. The bar carries the restricted player (the opponent) and the
            // turn_count it expires at (the opponent's upcoming turn = this turn_count + 1;
            // cleared at that player's turn-end).
            Ok(Outcome::Sequence(vec![
                Op::SetOpponentCost10PlusCantAttackPlayers {
                    player: 1 - ctx.controller,
                    until: crate::TurnEnd::at(ctx.game.turn_count() + 1),
                },
            ]))
        }),
    }),
};

static WOULD_LEAVE_BOARD_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // self-keyed
        }
        // "When an EFFECT would remove this Digimon" — effect-driven leaves only (a battle/rule departure
        // has `by_player == None`).
        if by_player.is_none() {
            return false;
        }
        // §15-7-2: the cost must be payable — an [X-Antibody]/[Royal Knight]-trait under-card.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::ReturnDigivolutionToDeck {
            host: CostPlacementHost::This,
            accept: x_or_rk_trait,
            count: CostCardCount::Exact(1),
            distinct_names: false,
            auto_all: false,
            prompt: &PREVENT_COST_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT13-075",
    name: "アルファモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::X_ANTIBODY,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] By placing 1 Digimon card with the [X Antibody] or [Royal Knight] trait from your trash as this Digimon's bottom digivolution card, all of your opponent's play cost 10 or higher Digimon can't attack players until the end of their turn.",
                "【登場時】【進化時】自分のトラッシュから、特徴に「X抗体」か「ロイヤルナイツ」を持つデジモンカード1枚をこのデジモンの進化元の下に置くことで、次の相手のターン終了まで、登場コスト10以上の相手のデジモン全てはプレイヤーにアタックできない。",
                "【登場時】【進化時】從我方廢卡區中，將1張擁有「X抗體」或「皇家騎士」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面，在下一個對方回合結束前，對方全體登場消耗值10以上的數碼寶貝無法攻擊玩家。",
                "【登场时】【进化时】可从我方的废弃区中，将1张拥有“X抗体”或“皇家骑士”特征的卡牌置于此数码宝贝的进化源最下方，直到下个对方的回合结束为止，对方所有登场费用为10或更高的数码宝贝无法攻击玩家。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an effect would remove this Digimon from the battle area, by returning 1 card with the [X Antibody] or [Royal Knight] trait from this Digimon's digivolution cards to the bottom of the deck, prevent that removal.",
                "【お互いのターン】[ターンに1回]このデジモンが効果でバトルエリアを離れるとき、このデジモンの進化元から、特徴に「X抗体」か「ロイヤルナイツ」を持つカード1枚をデッキの下に戻すことで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因效果離開戰鬥區時，從此數碼寶貝的進化元中，將1張擁有「X抗體」或「皇家騎士」特徵的卡片放回卡組下面，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因效果将要离开战斗区时，可将此数码宝贝进化源中1张拥有“X抗体”或“皇家骑士”特征的卡牌放回到卡组最下方，并使此数码宝贝不会离开。",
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
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_LEAVE_BOARD_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "デュナスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static RK_TRASH: CardDef = CardDef {
        number: "T-RKT",
        name: "ガンクゥモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    // An opponent Lv.7 with play cost 12 (≥10 → restricted).
    static OPP_BIG: CardDef = CardDef {
        number: "T-OBIG",
        name: "Oppbigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // An opponent Lv.4 with play cost 4 (<10 → not restricted).
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OSML",
        name: "Oppsmallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes 1 of your Digimon (an effect-driven leave).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(t),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: place a [Royal Knight] from trash under self → opponent's cost-10+ Digimon
    // can't attack players (the cost-4 one is not restricted).
    #[test]
    fn places_rk_and_restricts_cost10plus_opponents() {
        let reg = Registry::new(vec![&CARD, &SRC5, &RK_TRASH, &OPP_BIG, &OPP_SMALL, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"], false)); // Lv.5 black source
        g.players[0].hand = vec!["BT13-075".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-RKT".into()]; // the [Royal Knight] to place
        g.players[1].battle.push(inst(10, &["T-OBIG"], false)); // cost 13 → restricted
        g.players[1].battle.push(inst(11, &["T-OSML"], false)); // cost 4 → not restricted
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-RKT"),
            "RK placed at the bottom"
        );
        // GG8 (Q2312): the retroactive bar is set — the OPPONENT (player 1) is the restricted side,
        // expiring at their upcoming turn (turn_count 6 + 1 = 7). `attack_legal` re-reads each
        // attacker's play cost live, so the cost-13 opp is barred and the cost-4 opp is free (the
        // mechanism-level `gg8_retroactive_bar_*` test exercises the attack_legal read end-to-end).
        assert_eq!(
            c.opp_cost10plus_cant_attack_players,
            Some((1, 7)),
            "the opponent's cost-10+ Digimon are barred from attacking players until their turn ends"
        );
    }

    // [All Turns][OPT] WouldLeaveBoard: an EFFECT delete is prevented by returning an [X-Antibody]/
    // [Royal Knight] under-card to the deck bottom.
    #[test]
    fn effect_leave_prevented_by_returning_rk_under_card() {
        let reg = Registry::new(vec![&CARD, &RK_TRASH, &DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's option is an opponent effect to p0
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 50;
        // p0 Alphamon with a [Royal Knight] under-card (idx 0) = the prevent cost.
        g.players[0]
            .battle
            .push(inst(1, &["T-RKT", "BT13-075"], false));
        g.players[1].battle.push(inst(20, &["T-FILL"], false)); // §4-22 black source for the Option
        g.players[1].hand = vec!["T-DEL".into()];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Alphamon did NOT leave (prevent paid)"
        );
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            !me.stack().contains(&"T-RKT".to_string()),
            "the RK under-card left the stack"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 1,
            "the RK card went to the deck bottom"
        );
    }

    // Without an [X-Antibody]/[Royal Knight] under-card, the prevent can't be paid → Alphamon leaves.
    #[test]
    fn no_qualifying_under_card_no_prevent() {
        let reg = Registry::new(vec![&CARD, &DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 50;
        // a plain (non-RK/XA) under-card → no payable cost.
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "BT13-075"], false));
        g.players[1].battle.push(inst(20, &["T-FILL"], false));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut gates = 0;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                gates += 1;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gates += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            gates, 0,
            "no qualifying under-card → the prevent gate is never offered"
        );
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "Alphamon was deleted"
        );
    }

    // §15-7-2: the prevent's `cost` is the REAL deck-bottom return of the first
    // [X-Antibody]/[Royal Knight]-trait under-card (the engine's cost gate reads that op's report;
    // an empty / stand-in cost would be vacuously "paid"). Pure run on the effect board-leave.
    #[test]
    fn prevent_cost_is_the_real_under_card_return() {
        let reg = Registry::new(vec![&CARD, &RK_TRASH, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 30;
        // Stack (bottom→top): filler (idx 0), Gankoomon [Royal Knight] (idx 1), Alphamon (top).
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-RKT", "BT13-075"], false));
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT13-075".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: Some(1),
                battle: false,
                kind: LeaveKind::Deleted,
            },
            When::WouldLeave,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let effect = CARD
            .effects
            .iter()
            .find(|effect| effect.timing() == When::WouldLeave)
            .expect("registered prevent");
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            effect.test_run(&ctx).expect("no pause")
        else {
            panic!("expected a prevent");
        };
        let (outcome, _) =
            crate::sim::Sim::test_cost_body(effect, &ctx, &answers).expect("payment resolves");
        assert!(matches!(
            outcome,
            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                replace: crate::ReplaceData::PreventLeave,
                ..
            })
        ));
        assert!(
            matches!(
                           cost.as_slice(),
                           [crate::OpData::ReturnDigivolutionCardsToDeckBottom {
                               host: 1,
            cards: crate::UnderCardSetData::Chosen(stack_indices),
                            .. }] if stack_indices == &vec![crate::SelectedUnderCardData::test_selected(1, 1)]
                       ),
            "the cost names the [Royal Knight] under-card (index 1), not the filler: {cost:?}"
        );
    }

    // box0 [On Play]: playing Alphamon straight from hand also places an [X Antibody]/[Royal Knight]
    // from trash under it and restricts the opponent's cost-10+ Digimon.
    #[test]
    fn on_play_places_rk_and_restricts_cost10plus_opponents() {
        let reg = Registry::new(vec![&CARD, &RK_TRASH, &OPP_BIG, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT13-075".into()];
        g.players[0].trash = vec!["T-RKT".into()];
        g.players[1].battle.push(inst(10, &["T-OBIG"], false)); // cost 13 → restricted
        g.players[1].battle.push(inst(11, &["T-OSML"], false)); // cost 4 → not restricted
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack().contains(&"BT13-075".to_string()))
            .expect("on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-RKT"),
            "RK placed at the bottom"
        );
        assert_eq!(
            c.opp_cost10plus_cant_attack_players,
            Some((1, 7)),
            "the opponent's cost-10+ Digimon are barred from attacking players until their turn ends"
        );
    }

    // A SECOND qualifying digivolution card — [X-Antibody] by TRAIT, so the two candidates are
    // different cards and a test can tell which one paid.
    static XANTI_UNDER: CardDef = CardDef {
        number: "T-XAU",
        name: "オメガモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(14),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: with TWO qualifying digivolution cards, WHICH one is returned to the deck
    // bottom is the player's choice. Slot 0 is a non-qualifying filler, so the second candidate is
    // the THIRD slot — an answer read as a slot index would return the wrong card.
    #[test]
    fn the_player_chooses_which_under_card_pays_the_prevent() {
        let reg = Registry::new(vec![&CARD, &RK_TRASH, &XANTI_UNDER, &DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-RKT", "T-XAU", "BT13-075"], false));
        g.players[1].battle.push(inst(20, &["T-FILL"], false));
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut offered_piles: Vec<crate::Iid> = Vec::new();
        let mut offered_positions: Vec<usize> = Vec::new();
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards {
                    options,
                    piles,
                    positions,
                    ..
                } => {
                    candidates = options.clone();
                    offered_piles = piles.clone();
                    offered_positions = positions.clone();
                    e.answer_choice(Answer::Indices(vec![1])) // the SECOND qualifying card
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["T-RKT".to_string(), "T-XAU".to_string()],
            "both the [Royal Knight] and the [X-Antibody] digivolution card were offered"
        );
        assert_eq!(
            offered_piles,
            vec![1, 1],
            "every option carries the host pile, so the UI can show each one's depth"
        );
        assert_eq!(
            offered_positions,
            vec![1, 2],
            "…and its REAL slot: the filler at slot 0 is not offered, so counting the options \
             would label the first candidate one place too shallow"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].deck,
            vec!["T-XAU".to_string()],
            "the digivolution card the player chose went to the deck bottom"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(
            me.stack().contains(&"T-RKT".to_string()),
            "the candidate the player did NOT choose stayed under it"
        );
    }
}
