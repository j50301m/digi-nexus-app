//! BT6-033 Pulsemon（パルスモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beastkin], Vaccine.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [On Play] You may trash cards from the top of your security stack until there are 3 left;
//!         gain 1 memory for each security card trashed.
//! Inherited: [Your Turn] While you have 3 security cards, this Digimon gains ＜Jamming＞. (This
//!            Digimon can't be deleted in battles against Security Digimon.)
//! Security: (none)
//! JA effect: 【登場時】自分のセキュリティを3枚になるまで上から破棄することで、破棄したセキュリティ1枚
//!            ごとに、メモリーを+1する。
//! JA inherited: 【自分のターン】自分のセキュリティが3枚の間、このデジモンは、≪ジャミング≫（このデジモン
//!               はセキュリティデジモンとのバトルでは消滅しない）を得る。
//!
//! Q&A references: Q1422, Q1424, Q1423.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_033::TRASH_COUNT_PROMPT;

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::TrashOwnSecurityToLimit {
        keep: 3,
        prompt: &TRASH_COUNT_PROMPT,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let p = ctx.controller;
        let Some(paid) = input.paid() else {
            return Ok(Outcome::Nothing);
        };
        let applied = paid.applied();
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: p,
            delta: applied.count(0) as i32,
        }]))
    }),
});

/// [Your Turn] while you have EXACTLY 3 security cards → ＜Jamming＞.
fn inherited_jamming_at_three_condition(pctx: &PersistentCtx) -> bool {
    let sec = pctx.game.security_len(pctx.controller);
    sec == 3
}

pub static CARD: CardDef = CardDef {
    number: "BT6-033",
    name: "パルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] You may trash cards from the top of your security stack until there are 3 left; gain 1 memory for each security card trashed.",
            "【登場時】自分のセキュリティを3枚になるまで上から破棄することで、破棄したセキュリティ1枚ごとに、メモリーを+1する。",
            "【登場時】從最上面開始廢除我方安全區卡片至3張為止，每廢除1張安全區卡片，記憶體+1。",
            "【登场时】可丢弃我方安防区最上方的卡牌直到3张为止，每丢弃1张安防卡牌，内存值+1。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_jamming_at_three_condition,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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

    // [On Play] Q1424: 5 security → may trash up to 2; trashing 2 gains 2 memory and leaves 3.
    #[test]
    fn on_play_trashes_chosen_count_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10; // start high so paying the play cost never flips the turn
        g.next_iid = 20;
        g.players[0].hand = vec!["BT6-033".into()];
        g.players[0].security = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision, "the trash-count pick");
        r = e.answer_choice(Answer::Number(2));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 3, "trashed down to 3");
        // §7-1-3 pays Pulsemon's play cost 3 (10 → 7), then the effect gains +2 (7 → 9).
        assert_eq!(
            c.memory, 9,
            "paid cost 3, then gained 2 memory for the 2 trashed"
        );
    }

    #[test]
    fn choosing_zero_security_cards_declines_without_a_failed_payment() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 10;
        game.players[0].hand = vec!["BT6-033".into()];
        game.players[0].security = vec!["T-FILL".into(); 5];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.answer_choice(Answer::Number(0)), StepResult::Idle);
        assert_eq!(engine.committed().players[0].security.len(), 5);
        assert_eq!(engine.committed().memory, 7);
        assert!(
            !engine
                .events()
                .iter()
                .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. }))
        );
    }

    // [On Play] Q1423: with exactly 3 security, the max trashable is 0 → no decision, nothing happens.
    #[test]
    fn on_play_does_nothing_at_three_or_fewer_security() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10; // start high so paying the play cost never flips the turn
        g.next_iid = 20;
        g.players[0].hand = vec!["BT6-033".into()];
        g.players[0].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no decision when ≤ 3 security"
        );
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 3, "untouched");
        // Only the §7-1-3 play cost 3 moved memory (10 → 7); the clause gained nothing.
        assert_eq!(c.memory, 7, "paid cost 3, no memory gained");
    }

    // Inherited [Your Turn]: ＜Jamming＞ only while the controller has EXACTLY 3 security cards.
    #[test]
    fn inherited_jamming_at_exactly_three_security() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT6-033", "T-CARRY"])); // Pulsemon buried
        g.players[0].security = vec!["T-FILL".into(); 3];
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Jamming,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "Jamming at 3 security"
        );
        // 4 security → no Jamming.
        g.players[0].security = vec!["T-FILL".into(); 4];
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Jamming));
        // Back to 3 but on the opponent's turn → [Your Turn] gate closed.
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.turn = 1;
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }
}
