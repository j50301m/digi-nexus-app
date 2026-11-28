//! EX11-038 Sunarizamon（スナリザモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Reptile]/[LIBERATOR].
//! Number: EX11-038 · Name: Sunarizamon · Card Type: Digimon · Colour: Black · Level: 3 · DP: 1000 ·
//!   Cost: 3 · Attribute: Virus · Form: Rookie · Traits: [Reptile]/[LIBERATOR].
//! Digivolve: Black Lv.2: Cost 0.
//! [Effect]
//!   [When Moving] [On Play] By trashing 1 [Mineral] or [Rock] trait card from your hand or your
//!     Digimon's digivolution cards, ＜Draw 1＞.
//!   (Rule) Trait: Has [Mineral] Type.
//! [Inherited]
//!   When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, ＜Draw 1＞.
//! [Security] (none)
//! Q&A: Q5865 — the [When Moving][On Play] cost MAY trash a digivolution card from ANOTHER of your
//!   Digimon (not only the acting Sunarizamon's own stack). So the cost candidate set spans EVERY one
//!   of the controller's Digimon's digivolution cards, plus the hand.
//!
//! - The inherited trigger checks the original host traits captured before trashing.
//!
//! References: §15-7, §15-7-2, §15-7-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_038::COST_GATE;
use crate::decision::prompt::catalog::ex11_038::COST_PICK;

/// A card with the [Mineral] or [Rock] trait (effective, so a `rule_traits` [Mineral] counts).
fn mineral_or_rock(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex11_038::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex11_038::TRAIT_EXACT_2.matches(&d)
}

static TRASH_THEN_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashOwnCard {
        sources: CostTrashSources::HandOrDigivolution,
        accept: mineral_or_rock,
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});

/// inherited self-in-trash reactor: when an effect trashes this card from a digivolution stack,
/// ＜Draw 1＞.
fn inherited_trashed_draw(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-038",
    name: "スナリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
    // (Rule) Trait: Has [Mineral] Type — Sunarizamon counts as a [Mineral]-trait card everywhere.
    rule_traits: &["鉱物型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] By trashing 1 [Mineral] or [Rock] trait card from your hand or your Digimon's digivolution cards, ＜Draw 1＞.",
                "【移動時】【登場時】自分の手札かデジモンの進化元から、特徴に「鉱物型」/「鉱石型」を持つカード1枚を破棄することで、≪1ドロー≫。",
                "【移動時】【登場時】從我方手牌中或從數碼寶貝的進化元中，廢除1張擁有「礦物型」/「礦石型」特徵的卡片，並《1抽》。",
                "【移动时】【登场时】可从我方手牌中或我方数码宝贝的进化源中，丢弃1张拥有“矿物型”/“矿石型”特征的卡牌，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, ＜Draw 1＞.",
                "このカードが特徴に「鉱物型」/「鉱石型」を持つデジモンの進化元から効果で破棄されたとき、≪1ドロー≫。",
                "這張卡片因效果而從擁有「礦物型」/「礦石型」特徵的數碼寶貝進化元中被廢除時，《1抽》。",
                "当此卡牌因效果从拥有“矿物型”/“矿石型”特征的数码宝贝进化源中被丢弃时，《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenMoving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_THEN_DRAW_STAGES,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_THEN_DRAW_STAGES,
            },
        ),
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    trashed_from_host_with_traits(
                        ctx,
                        &[
                            &crate::card_query::catalog::ex11_038::TRAIT_EXACT_1,
                            &crate::card_query::catalog::ex11_038::TRAIT_EXACT_2,
                        ],
                    )
                })),
                run: |ctx| inherited_trashed_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Rock]-trait card (hand or under-card cost fodder).
    static ROCK: CardDef = CardDef {
        number: "T-ROCK",
        name: "Rockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashDigivolutionAt {
                            iid: ctx.game.test_reference(1),
                            stack_indices: vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(1),
                                        position,
                                    )
                                })
                                .collect(),
                            count: None,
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
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    #[test]
    fn rule_mineral_trait_present() {
        assert!(
            test_base_traits(&CARD).any(|t| t == "鉱物型"),
            "(Rule) [Mineral] trait"
        );
        assert_eq!(CARD.digivolve.iter().filter(|r| r.cost == 0).count(), 1);
    }

    // [When Moving] (effect index 0): the §6-4 breeding→battle move pays the same [Rock] hand trash
    // for the ＜Draw 1＞.
    #[test]
    fn when_moving_trashes_hand_and_draws() {
        let reg = Registry::new(vec![&CARD, &ROCK, &FILLER]);
        let mut g = base();
        g.phase = Phase::Breeding;
        g.players[0].hand = vec!["T-ROCK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].breeding.push(inst(7, &["EX11-038"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            &[
                Answer::Number(1),                                          // breeding: "move"
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the [Rock] hand card pays the cost
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 7),
            "Sunarizamon moved into the battle area"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-ROCK".to_string()],
            "the [Rock] card paid the cost"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string()],
            "＜Draw 1＞ replaced it"
        );
        assert_eq!(c.players[0].deck.len(), 2, "…off the deck");
    }

    // [On Play]: trash a [Rock] card from hand → ＜Draw 1＞.
    #[test]
    fn on_play_trashes_hand_and_draws() {
        let reg = Registry::new(vec![&CARD, &ROCK, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-038".into(), "T-ROCK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ROCK"),
            "the [Rock] card was trashed as the cost"
        );
        assert!(
            c.players[0].deck.len() < 3,
            "＜Draw 1＞ resolved (deck shrank)"
        );
    }

    // Q5865: the cost may trash a digivolution card of ANOTHER of your Digimon.
    #[test]
    fn on_play_trashes_other_digimon_digivolution_and_draws() {
        let reg = Registry::new(vec![&CARD, &ROCK, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-038".into()]; // no hand fodder
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // Another of your Digimon carrying a [Rock] under-card (index 0).
        g.players[0].battle.push(inst(5, &["T-ROCK", "T-FILL"]));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("host survives");
        assert!(
            !host.stack().iter().any(|x| x == "T-ROCK"),
            "the other Digimon's [Rock] under-card was trashed as the cost"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "＜Draw 1＞ resolved"
        );
    }

    // No [Mineral]/[Rock] cost card anywhere → the box is a no-op (nothing to trash → no draw).
    #[test]
    fn on_play_no_op_without_cost_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-038".into(), "T-PLN".into()]; // no [Mineral]/[Rock]
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            deck_before,
            "no cost card → no draw"
        );
    }

    // §15-7-4: the cost is offered as a labeled gate, and declining it trashes nothing and draws
    // nothing.
    #[test]
    fn declining_the_cost_gate_trashes_nothing() {
        let reg = Registry::new(vec![&CARD, &ROCK, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-038".into(), "T-ROCK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&COST_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the trash cost was offered as a labeled gate");
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-ROCK".to_string()],
            "declined — the [Rock] card stayed in hand and nothing was drawn"
        );
        assert_eq!(c.players[0].deck.len(), 3, "declined — no ＜Draw 1＞");
    }

    // Inherited: an effect trashes Sunarizamon from a digivolution stack → ＜Draw 1＞.
    #[test]
    fn inherited_effect_trash_draws() {
        let reg = Registry::new(vec![&CARD, &HOST, &TRASHER]);
        let mut g = base();
        g.turn = 1;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX11-038", "T-HOST"])); // Sunarizamon at index 0
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()];
        g.players[1].battle.push(inst(9, &["T-TRASH"]));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack().iter().any(|x| x == "EX11-038")),
            "Sunarizamon was trashed from the digivolution cards"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "the inherited reactor drew 1"
        );
    }

    #[test]
    fn mixed_trash_cost_skips_a_protected_source_and_uses_a_hand_alternative() {
        static PROTECTED: CardDef = CardDef {
            number: "T-PROTECTED",
            name: "Protected Rock",
            card_type: CardType::Digimon,
            level: CardNumber::new(3),
            traits: &[crate::TypeTrait::ROCK],
            persistent: &[Persistent {
                active_at: ActiveAt::Inherited,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                        &const { crate::NameRef::test_exact("Protected Rock") },
                    ))]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PROTECTED, &ROCK, &FILLER]);
        for spare in [false, true] {
            let mut game = base();
            game.players[0]
                .battle
                .push(inst(5, &["T-PROTECTED", "T-FILL"]));
            game.players[0].hand = vec!["EX11-038".into()];
            if spare {
                game.players[0].hand.push("T-ROCK".into());
            }
            game.players[0].deck = vec!["T-FILL".into(); 3];
            let mut engine = Engine::new(game, &reg);
            let answers = if spare {
                vec![Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))]
            } else {
                vec![]
            };
            common::act_scripted(
                &mut engine,
                Action::PlayFromHand { player: 0, idx: 0 },
                &answers,
            );
            let game = engine.committed();
            assert_eq!(game.players[0].battle[0].stack().len(), 2);
            assert_eq!(game.players[0].deck.len(), if spare { 2 } else { 3 });
            assert_eq!(game.players[0].trash.len(), usize::from(spare));
        }
    }
}
