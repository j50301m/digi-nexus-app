//! BT21-022 Canoweissmon（カノーヴァイスモン） — Digimon / Red / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine / [Sky Dragon].
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Gammamon] in text: Cost 3
//!         [On Play] [When Digivolving] By placing 1 Digimon card with [Gammamon] in its text from your
//!           hand as this Digimon's bottom digivolution card, delete 1 of your opponent's Digimon with
//!           7000 DP or less.
//! Inherited: [All Turns] [Once Per Turn] When this Digimon with [Gammamon] in its text would leave the
//!           battle area by your opponent's effects, by trashing 3 Digimon cards from its digivolution
//!           cards, it doesn't leave.
//! Security: (none)
//! Q&A: Q4531 — "[X] in its text" = name/traits/effects/inherited/(Rule)/digivolve/DNA/DigiXros/burst/
//!      App Fusion/Link superset. Q4532 — the inherited "by trashing 3"
//!      is all-or-none: trashing only 2 does NOT satisfy it.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_022::DELETE_PICK;
use crate::decision::prompt::catalog::bt21_022::PLACE_GATE;
use crate::decision::prompt::catalog::bt21_022::PLACE_PICK;
use crate::decision::prompt::catalog::bt21_022::PREVENT_GATE;
use crate::decision::prompt::catalog::bt21_022::PREVENT_PICK;

static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: |d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::bt21_022::TEXT_GAMMAMON.matches(&d)
            },
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            // §15-7-2: once the cost is paid, delete 1 opponent Digimon ≤7000 (mandatory when a target exists).
            let cap = CardNumber::new(7000_i32).plus(ctx.dp_deletion_cap_bonus());
            if let Some(t) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_dp(cap),
                false,
                &DELETE_PICK,
            )? {
                ops.push(Op::Delete { iid: t });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

static INHERITED_WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false; // self-replacement only (the W6 sweep also dispatches to others)
        }
        // "by your opponent's effects" — an EFFECT leave owned by the opponent.
        if by_player != Some(1 - ctx.controller) {
            return false;
        }
        // §4-23-2: "「ガンマモン」の記述があるこのデジモン" is its TOP card's own print. Q2080: a
        // rename changes what the top has in its text.
        if !top_card_def(ctx.game, ctx.registry, host)
            .is_some_and(|d| crate::card_query::catalog::bt21_022::TEXT_GAMMAMON.matches(&d))
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
            hosts: |ctx| ctx.self_iid.clone().into_iter().collect(),
            accept: Some(|d| d.printed_card_type() == CardType::Digimon),
            count: CostCardCount::Exact(3),
            prompt: &PREVENT_PICK,
            auto_all: false,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-022",
    name: "カノーヴァイスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Gammamon] in text: Cost 3 (approximated as
        // name-contains "Gammamon"; see header note).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::Gammamon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SKY_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 Digimon card with [Gammamon] in its text from your hand as this Digimon's bottom digivolution card, delete 1 of your opponent's Digimon with 7000 DP or less.",
                "【登場時】【進化時】自分の手札から、「ガンマモン」の記述があるデジモンカード1枚をこのデジモンの進化元の下に置くことで、DP7000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】從我方手牌中，將1張有記載「伽馬獸」的數碼寶貝卡放置在此數碼寶貝的進化元下面，並消滅對方1隻DP值7000以下的數碼寶貝。",
                "【登场时】【进化时】可从我方的手牌中，将1张记述有“伽马兽”的数码宝贝卡牌置于此数码宝贝的进化源最下方，并消灭对方1只DP不高于7000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with [Gammamon] in its text would leave the battle area by your opponent's effects, by trashing 3 Digimon cards from its digivolution cards, it doesn't leave.",
                "【お互いのターン】[ターンに1回]「ガンマモン」の記述があるこのデジモンが相手の効果でバトルエリアを離れるとき、このデジモンの進化元から、デジモンカード3枚を破棄することで、離れない。",
                "【雙方回合】［每回合1次］有記載「伽馬獸」的此數碼寶貝因對方的效果即將離開戰鬥區時，從此數碼寶貝的進化元中，廢除數碼寶貝卡3張，即不會離開。",
                "【双方的回合】[每回合1次]当记述有“伽马兽”的此数码宝贝因对方的效果将要离开战斗区时，可从此数码宝贝的进化源中，丢弃3张数码宝贝卡牌，并使此数码宝贝不会离开。",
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
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WOULD_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A card with [Gammamon] in its TEXT but not in its name. Buried, it must NOT lend the
    /// carrier that text (§4-23-2).
    static TEXT_CARD: CardDef = CardDef {
        number: "BT21-028",
        name: "Zzzmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    use super::*;

    static GAMMA4: CardDef = CardDef {
        number: "T-G4",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE7: CardDef = CardDef {
        number: "T-F7",
        name: "Foe7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE8: CardDef = CardDef {
        number: "T-F8",
        name: "Foe8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An opponent Digimon whose [Main] deletes Canoweissmon (drives the WouldLeave prevent).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place a [Gammamon]-text Digimon (cost), delete the ≤7000 foe; the 8000 foe survives.
    #[test]
    fn on_play_places_then_deletes_le_7000() {
        let reg = Registry::new(vec![&CARD, &GAMMA4, &FOE7, &FOE8]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-022".into(), "T-G4".into()];
        g.players[1].battle.push(inst(10, &["T-F7"]));
        g.players[1].battle.push(inst(11, &["T-F8"]));
        // Play Canoweissmon (free here via memory) — its [On Play] places the hand [Gammamon] then deletes.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // place the Gammamon
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤7000 foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤7000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 8000 foe survives"
        );
    }

    // [When Digivolving]: same body driven by an actual digivolve (separate effect slot from [On Play]).
    #[test]
    fn when_digivolving_places_then_deletes_le_7000() {
        static SOURCE: CardDef = CardDef {
            number: "T-SRC22",
            name: "Sourcemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SOURCE, &GAMMA4, &FOE7, &FOE8]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC22"]));
        g.players[0].hand = vec!["BT21-022".into(), "T-G4".into()];
        g.players[0].deck = vec!["T-SRC22".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-F7"]));
        g.players[1].battle.push(inst(11, &["T-F8"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // place the Gammamon
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤7000 foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤7000 foe deleted on digivolve"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 8000 foe survives"
        );
    }

    // inherited WouldLeave: an opponent effect deletes the carrier → trash 3 Digimon dv-cards → doesn't leave.
    #[test]
    fn inherited_prevents_leave_by_trashing_three() {
        let reg = Registry::new(vec![&CARD, &GAMMA4, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        // The inherited leave-prevent is only live from the BURIED position, so Canoweissmon sits as
        // a digivolution card under a Gammamon carrier (T-G4 top) with 3 [Fillmon] Digimon dv-cards
        // below it as the trashable cost.
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "T-FILL", "BT21-022", "T-G4"]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier did NOT leave"
        );
        let carrier = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            carrier.stack(),
            vec!["BT21-022", "T-G4"],
            "the 3 [Fillmon] Digimon dv-cards were trashed (cost)"
        );
    }

    // §15-7-2 / Q2006 + Q2002: the controller also has a BT10-084 Tactimon with NO
    // digivolution cards. On the opponent's turn it may take the trash instead, and a redirect onto a
    // bare stack "still resolves, trashing nothing" (Q2002) — so none of the cards the cost asked for
    // are removed, the "by trashing" condition is unmet, and the leave happens after all.
    #[test]
    fn a_tactimon_redirect_onto_a_bare_stack_leaves_the_cost_unmet() {
        let reg = Registry::new(vec![
            &CARD,
            &GAMMA4,
            &FILLER,
            &DELETER,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "T-FILL", "BT21-022", "T-G4"]));
        g.players[0].battle.push(inst(2, &["BT10-084"])); // bare Tactimon
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 25, "the decision loop terminated");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: the redirect trashed 0 of 3 ⇒ the cost is unmet ⇒ the carrier left"
        );
    }
    /// §4-23-2: a Digimon's text is its TOP card's. Same board as
    /// [`inherited_prevents_leave_by_trashing_three`], except the [Gammamon] text is BURIED
    /// (Canoweissmon's own digivolve line, and a [Gammamon]-text card below it) while the top is a
    /// plain [Fillmon] — so the carrier is not "this Digimon with [Gammamon] in its text" and the
    /// prevent never offers.
    #[test]
    fn a_buried_text_card_is_not_the_digimons_text() {
        let reg = Registry::new(vec![&CARD, &TEXT_CARD, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(
            1,
            &[
                "T-FILL", "T-FILL", "T-FILL", "BT21-028", "BT21-022", "T-FILL",
            ],
        ));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the buried [Gammamon] text is that card's, so the carrier had no prevent and left"
        );
    }
}
