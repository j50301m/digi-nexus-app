//! BT21-091 Spirit Evolution!（スピリットエボリューション！） — Option / Red / play cost 3 / [Ten Warriors].
//! [Effect]
//!   While you have a Tamer with inherited effects, you can ignore this card's color requirements.
//!   [Main] By trashing 1 card with the [Hybrid] trait from your hand, ＜Draw 2＞. Then, place this
//!     card in the battle area.
//!   [All Turns] When any of your Tamers with inherited effects are played, ＜Delay＞.
//!     ・1 of your Tamers may digivolve into a Digimon card with the [Hybrid] trait in the hand
//!       without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 Tamer card with inherited effects from your hand or trash
//!   without paying the cost. Then, add this card to the hand.
//! Q&A: (no official Q&A)
//!
//! References: Q2880, §15-7-2, §15-7-4, §15-7-5, §16-17, §9-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_091::DELAY_GATE;
use crate::decision::prompt::catalog::bt21_091::HYBRID_PICK;
use crate::decision::prompt::catalog::bt21_091::MAIN_GATE;
use crate::decision::prompt::catalog::bt21_091::SEC_GATE;
use crate::decision::prompt::catalog::bt21_091::TAMER_PICK;
use crate::decision::prompt::catalog::bt21_091::TRASH_PICK;

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        tamer_with_inherited(d)
    })
}

/// "a card with the [Hybrid] trait" (the [Main] trash cost).
fn hybrid_trait_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt21_091::TRAIT_EXACT_1.matches(&d)
}

/// Full printed Tamer routes, including locks and under-card requirements, restricted to Hybrid.
fn hand_spirit_cards(ctx: &Ctx, tamer: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &tamer,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt21_091::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &hybrid_trait_card,
    )
    .into_iter()
    .filter_map(|index| {
        ctx.game
            .own_hand()
            .get(index)
            .cloned()
            .map(|card| (index, card))
    })
    .collect()
}

fn spirit_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|instance| {
            top_card_def(ctx.game, ctx.registry, instance.iid()).is_some_and(|card| card.is_tamer())
        })
        .map(|instance| instance.iid())
        .filter(|tamer| !hand_spirit_cards(ctx, tamer.clone()).is_empty())
        .collect()
}

const MAIN_TRASH_DRAW_PLACE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| hybrid_trait_card(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![
            Op::Draw { player: p, n: 2 },
            Op::PlaceThisOptionInBattle,
        ]))
    }),
});

fn delay_spirit_evolve_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            iid: ref played,
            player,
            ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "your Tamers … are played"
        }
        // "a Tamer WITH INHERITED EFFECTS" — the just-played Tamer must qualify.
        if !top_card_def(ctx.game, ctx.registry, played).is_some_and(|d| tamer_with_inherited(&d)) {
            return false;
        }
        true
    })
}

const DELAY_SPIRIT_EVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞: can't activate the turn this Option entered the battle area.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }

        // §16-17's trash cost is always payable; §15-7-5 leaves the Tamer/spirit pool to the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-8-3-7: Tamer and spirit are chosen on the board the cost left behind (this Option
            // is already trashed, so no branch below may re-emit that trash op).
            let Some(tamer) = ctx
                .pick_from_iids_prompt(spirit_sources(ctx), 0, 1, &TAMER_PICK)?
                .into_iter()
                .next()
            else {
                return Ok(Outcome::Nothing);
            };
            let cands = hand_spirit_cards(ctx, tamer.clone());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(hand_index) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &HYBRID_PICK)?
                .first()
                .and_then(|&j| cands.get(j).map(|(i, _)| *i))
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::SpiritEvolveByEffect {
                controller: p,
                target: tamer,
                hand_index,
            }]))
        }),
    }),
};

fn security(ctx: &ActivationCtx) -> RunResult {
    let mut ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |card| (tamer_with_inherited)(&card),
        &SEC_GATE,
    )? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(),
    };
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-091",
    name: "スピリットエボリューション！",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::TEN_WARRIORS],
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 Tamer card with inherited effects from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、進化元効果を持つテイマーカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張持有進化元效果的馴獸師卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By trashing 1 card with the [Hybrid] trait from your hand, ＜Draw 2＞. Then, place this card in the battle area.",
                "【メイン】自分の手札から、特徴に「ハイブリッド体」を持つカード1枚を破棄することで、≪2ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌中，廢除1張擁有「混合體」特徵的卡片，《2抽》。之後，將這張卡片放置在戰鬥區。",
                "【主要】可从我方的手牌中，丢弃1张拥有“混合体”特征的卡牌，并《抽2张卡》。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Tamers with inherited effects are played, ＜Delay＞.・1 of your Tamers may digivolve into a Digimon card with the [Hybrid] trait in the hand without paying the cost.",
                "【お互いのターン】進化元効果を持つ自分のテイマーが登場したとき、≪ディレイ≫。・自分のテイマー1体を手札の特徴に「ハイブリッド体」を持つデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】我方持有進化元效果的馴獸師登場時，《延遲》。・我方1隻馴獸師不需耗費消耗值即可進化成手牌中擁有「混合體」特徵的數碼寶貝卡。",
                "【双方的回合】当我方拥有进化源效果的驯兽师登场时，《延迟》。\n·可以不支付费用将我方1张驯兽师进化成手牌中拥有“混合体”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_TRASH_DRAW_PLACE_STAGES,
        }),
        Effect::staged(
            When::WhenTamerPlayed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(delay_spirit_evolve_trigger)),
                stages: &DELAY_SPIRIT_EVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A red Tamer WITH inherited effects (satisfies the waiver + a spirit source).
    static INHERIT_TAMER: CardDef = CardDef {
        number: "T-INHT",
        name: "Frontier Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    // A [Hybrid] Digimon that may spirit-evolve onto a red Tamer.
    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "アグニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        form: Form::Hybrid,
        digivolve_onto_tamer: &[SpiritEvolution {
            method: TamerEvolutionMethod::Requirement {
                printed_cost_level: 3,
            },
            color: Some(Color::Red),
            cost: SpiritCost::Memory(2),
            ..SpiritEvolution::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: trash a [Hybrid] from hand → draw 2, and place the Option in the battle area.
    #[test]
    fn main_trashes_hybrid_draws_two_and_places() {
        let reg = Registry::new(vec![&CARD, &INHERIT_TAMER, &HYBRID, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-INHT"])); // waiver source
        g.players[0].hand = vec!["BT21-091".into(), "T-HYB".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the only Hybrid
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-HYB".to_string()),
            "the [Hybrid] was trashed"
        );
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-PLAIN").count(),
            2,
            "＜Draw 2＞"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-091")),
            "the Option landed in the battle area"
        );
    }

    // §15-7-4: declining the [Main] gate trashes nothing, draws nothing, and leaves the Option
    // unplaced (the 「その後」 place is bought by the same cost, §15-7-2).
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &INHERIT_TAMER, &HYBRID, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-INHT"]));
        g.players[0].hand = vec!["BT21-091".into(), "T-HYB".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HYB".to_string()),
            "the [Hybrid] cost card stayed in hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-PLAIN"),
            "no ＜Draw 2＞"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-091")),
            "the Option was not placed in the battle area"
        );
    }

    // ＜Delay＞: playing a Tamer-with-inherited → trash the Option and spirit-evolve a Tamer into a
    // hand [Hybrid] for free.
    #[test]
    fn delay_spirit_evolves_a_tamer_on_tamer_play() {
        let reg = Registry::new(vec![&CARD, &INHERIT_TAMER, &HYBRID, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-INHT"])); // the Tamer to spirit-evolve
        g.players[0]
            .battle
            .push(inst(2, &["BT21-091"]).with_effect_placement()); // the placed Option (entered a prior turn)
        g.players[0].hand = vec!["T-INHT".into(), "T-HYB".into()]; // play the Tamer (the trigger) + the Hybrid
        g.players[0].deck = vec!["T-PLAIN".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play T-INHT
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the ＜Delay＞ Option was trashed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-HYB"),
            "the Tamer spirit-evolved into the hand [Hybrid] (it is now the top)"
        );
    }

    // §15-7-5: with no hand [Hybrid] spirit to evolve into, the ＜Delay＞ gate is still offered and
    // saying yes really trashes the Option (the §16-17 cost).
    #[test]
    fn the_delay_gate_is_offered_with_no_hand_spirit() {
        let reg = Registry::new(vec![&CARD, &INHERIT_TAMER, &HYBRID, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-INHT"]));
        g.players[0]
            .battle
            .push(inst(2, &["BT21-091"]).with_effect_placement());
        g.players[0].hand = vec!["T-INHT".into()]; // only the trigger Tamer — no [Hybrid] spirit
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&DELAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the ＜Delay＞ cost was really paid (the Option was trashed)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Security]: play a Tamer-with-inherited from hand for free, then add this card to the hand.
    #[test]
    fn security_plays_inherited_tamer_and_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &INHERIT_TAMER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"]));
        g.players[0].hand = vec!["T-INHT".into()];
        g.players[0].security = vec!["BT21-091".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-INHT")),
            "the Tamer-with-inherited was played for free"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT21-091".to_string()),
            "the security card was added to hand"
        );
    }
    #[test]
    fn real_hybrid_delay_excludes_non_hybrid_and_prohibited_sources() {
        static BLUE_TRIGGER: CardDef = CardDef {
            number: "T-BLUE-TRIGGER",
            name: "Blue inherited Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            effects: INHERIT_TAMER.effects,
            ..CardDef::EMPTY
        };
        static NON_HYBRID: CardDef = CardDef {
            number: "T-NON-HYBRID-SPIRIT",
            name: "Non Hybrid spirit",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            form: Form::Champion,
            digivolve_onto_tamer: HYBRID.digivolve_onto_tamer,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &INHERIT_TAMER,
            &BLUE_TRIGGER,
            &NON_HYBRID,
            &crate::cards::card_bt18_011::CARD,
            &PLAIN,
        ]);
        for locked in [false, true] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 8;
            g.next_iid = 50;
            let mut tamer = inst(1, &["T-INHT"]);
            if locked {
                tamer.buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Digivolve),
                    crate::DurationData::ThisTurn,
                ));
            }
            g.players[0].battle = vec![tamer, inst(2, &["BT21-091"]).with_effect_placement()];
            g.players[0].hand = vec![
                "T-BLUE-TRIGGER".into(),
                "T-NON-HYBRID-SPIRIT".into(),
                "BT18-011".into(),
            ];
            g.players[0].deck = vec!["T-PLAIN".into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut offered_hybrid = false;
            let mut saw_delay_gate = false;
            for _ in 0..30 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let decision = e.decision().unwrap().clone();
                if matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::Confirm | DecisionKind::YesNo
                ) && decision
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(decision.prompt.label.as_ref())
                    == Some(&DELAY_GATE)
                {
                    saw_delay_gate = true;
                }
                r = match decision.kind.selection_kind().clone() {
                    DecisionKind::ChooseCards { options, .. }
                        if decision.prompt.label.as_ref() == Some(&HYBRID_PICK) =>
                    {
                        // TrashSelfOption has a fixed subject: its optional Confirm pays it
                        // directly, without a card-selection question. Inspect the paid board.
                        assert!(saw_delay_gate);
                        assert!(
                            !e.game().players[0].battle.iter().any(|i| i.iid == 2),
                            "the evolution benefit follows the actual Delay payment"
                        );
                        assert!(
                            e.game().players[0]
                                .trash
                                .iter()
                                .any(|card| card == "BT21-091")
                        );
                        assert_eq!(options, vec!["BT18-011".to_string()]);
                        assert!(!locked);
                        offered_hybrid = true;
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChooseCards { options, .. } => {
                        // Agunimon's subsequent When Digivolving may recover the paid Option.
                        assert!(offered_hybrid);
                        assert_eq!(
                            decision.prompt.label.as_ref(),
                            Some(&*crate::decision::prompt::catalog::bt18_011::RETURN_PICK)
                        );
                        assert_eq!(options, vec!["BT21-091".to_string()]);
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        assert!(!locked);
                        assert!(options.contains(&1));
                        e.answer_choice(Answer::Iids(vec![1]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert!(
                saw_delay_gate,
                "Delay cost was offered in both source states"
            );
            assert_eq!(offered_hybrid, !locked);
            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 2),
                "Delay cost remains paid"
            );
            assert!(
                c.players[0]
                    .hand
                    .iter()
                    .any(|card| card == "T-NON-HYBRID-SPIRIT")
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .stack_top()
                    .map(String::as_str),
                Some(if locked { "T-INHT" } else { "BT18-011" })
            );
        }
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &INHERIT_TAMER, &HYBRID, &PLAIN]);
            let mut g = crate::cards::common::choice_obligation_game(5, 50);
            g.players[0].battle.push(inst(1, &["T-INHT"]));
            g.players[0]
                .battle
                .push(inst(2, &["BT21-091"]).with_effect_placement());
            g.players[0].hand = vec!["T-INHT".into(), "T-HYB".into()];
            g.players[0].deck = vec!["T-PLAIN".into(); 3];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                },
            );
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, TAMER_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(c.players[seat].trash.iter().any(|v| v == "BT21-091"));
            assert_eq!(
                c.players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .expect("source Tamer")
                    .stack_top()
                    .map(String::as_str),
                Some("T-INHT")
            );
            assert!(c.players[seat].hand.iter().any(|v| v == "T-HYB"));
        }
    }
}
