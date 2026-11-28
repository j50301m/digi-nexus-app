//! EX8-046 Gotsumon（ゴツモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, Data, [Rock].
//! Digivolve: Black Lv.2: Cost 0 (printed same-colour cost-area line — the ONLY digivolve line;
//!   no [Special Digivolution Condition] is printed).
//! [Effect]
//!   [On Deletion] By trashing 1 card with the [Mineral] or [Rock] trait in your hand, ＜Draw 2＞.
//! [Inherited]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_046::DRAW_GATE;
use crate::decision::prompt::catalog::ex8_046::TRASH_MINERAL_ROCK;

/// A card with the [Mineral] or [Rock] trait.
fn mineral_or_rock(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex8_046::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex8_046::TRAIT_EXACT_2.matches(&d)
}

/// `[On Deletion]`: by trashing 1 [Mineral]/[Rock] card in hand, draw 2 (§15-7-2 — forced when payable).
const ON_DELETION_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DRAW_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| mineral_or_rock(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_MINERAL_ROCK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX8-046",
    name: "ゴツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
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
    traits: &[crate::TypeTrait::ROCK],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] By trashing 1 card with the [Mineral] or [Rock] trait in your hand, ＜Draw 2＞.",
            "【消滅時】自分の手札から、特徴に「鉱物型」/「鉱石型」を持つカード1枚を破棄することで、≪2ドロー≫。",
            "【消滅時】從我方手牌中，廢除1張擁有「礦物型」/「礦石型」特徵的卡片，《2抽》。",
            "【消灭时】可从我方的手牌中，丢弃1张拥有“矿物型”/“矿石型”特征的卡牌，并《抽2张卡》。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnDeletion,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_DELETION_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Mineral]/[Rock] card in hand (the trash cost).
    static ROCK_CARD: CardDef = CardDef {
        number: "T-ROCK",
        name: "Rockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    static MINERAL_CARD: CardDef = CardDef {
        number: "T-MIN",
        name: "Mineralmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p0 [Main] Digimon that deletes iid 1 (a Cause::Effect deletion → fires [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn only_base_black_lv2_line() {
        assert_eq!(
            CARD.digivolve.len(),
            1,
            "only the printed Black Lv.2 line (no SDC)"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 0)
        );
    }

    // [On Deletion]: with a [Rock] card in hand, trash it → draw 2.
    #[test]
    fn on_deletion_trashes_rock_draws_two() {
        let reg = Registry::new(vec![&CARD, &ROCK_CARD, &MINERAL_CARD, &DELETER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX8-046"])); // Gotsumon
        g.players[0].battle.push(inst(2, &["T-DEL"])); // deletes iid 1
        g.players[0].hand = vec!["T-MIN".into()]; // a [Mineral] card to trash
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-MIN".to_string()),
            "the [Mineral] card was trashed"
        );
        // hand: started 1 (T-MIN), trashed it (-1), drew 2 (+2) = 2 cards.
        assert_eq!(c.players[0].hand.len(), 2, "trashed 1, drew 2");
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "2 cards drawn from a 3-card deck"
        );
    }

    // §15-7-4: trashing a [Mineral]/[Rock] card is the player's choice — declining the labeled gate
    // keeps the card and draws nothing.
    #[test]
    fn declining_the_draw_gate_keeps_the_mineral_card() {
        let reg = Registry::new(vec![&CARD, &ROCK_CARD, &MINERAL_CARD, &DELETER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX8-046"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-MIN".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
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
                    == Some(&DRAW_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&DRAW_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(saw_gate, "the trash-to-draw cost was offered as a gate");
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MIN".to_string()),
            "declined → the [Mineral] card stays in hand"
        );
        assert_eq!(c.players[0].deck.len(), 3, "declined → no draw");
    }

    // [On Deletion]: no [Mineral]/[Rock] card in hand → cost unpayable → no draw.
    #[test]
    fn on_deletion_no_eligible_card_is_noop() {
        let reg = Registry::new(vec![&CARD, &DELETER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX8-046"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-PLAIN".into()]; // no [Mineral]/[Rock] trait
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(r, StepResult::Idle, "no cost payable → no draw prompt");
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PLAIN".to_string()),
            "the plain card stays"
        );
        assert_eq!(c.players[0].deck.len(), 2, "no draw happened");
    }

    // Inherited ＜Blocker＞: granted to the host while Gotsumon is a digivolution card; NOT on its own top.
    #[test]
    fn inherited_blocker_grant() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.next_iid = 30;
        // As a top card: no printed ＜Blocker＞.
        g.players[0].battle.push(inst(1, &["EX8-046"]));
        // As a digivolution card under Hostmon: grants the host ＜Blocker＞.
        g.players[0].battle.push(inst(2, &["EX8-046", "T-HOST"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "no printed Blocker on top face"
        );
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "inherited Blocker on the host"
        );
    }
}
