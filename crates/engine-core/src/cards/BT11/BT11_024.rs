//! BT11-024 Penguinmon（ペンモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, Vaccine, [Avian].
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [On Play] By placing 1 blue level 3 Digimon card or 1 Digimon card with [Aqua] or
//!         [Sea Animal] in one of its traits from your hand under this Digimon as its bottom
//!         digivolution card, ＜Draw 1＞.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[On Play]`: a §15-7 "by placing … (cost), ＜Draw 1＞ (benefit)" clause. The cost is
//!   placing 1 hand card under THIS Digimon as its BOTTOM digivolution card (§4-4-2,
//!   `Op::PlaceHandCardUnderAsDigivolution { bottom: true }`). The eligible card is a blue level-3
//!   Digimon OR a Digimon with [Aqua] or [Sea Animal] in its traits. Behind a labeled yes/no gate
//!   (`activation_cost_gate`, hidden hand only); ＜Draw 1＞ follows only actual complete payment. No
//!   eligible hand card / declined ⇒ no placement and no draw (§15-7-2 unpayable cost = no benefit).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_024::PLACE_GATE;
use crate::decision::prompt::catalog::bt11_024::PLACE_PICK;

/// "1 blue level 3 Digimon card OR 1 Digimon with [Aqua] or [Sea Animal] in its traits."
fn place_eligible(d: LiveCard<'_>) -> bool {
    (d.printed_colors().contains(&Color::Blue) && d.printed_level().equal_to(3))
        || has_aqua_trait(&d, &crate::card_query::catalog::bt11_024::TRAIT_CONTAINS_1)
}

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::Hand),
        accept: |d| d.printed_card_type() == CardType::Digimon && place_eligible(d),
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT11-024",
    name: "ペンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AVIAN],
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
            "[On Play] By placing 1 blue level 3 Digimon card or 1 Digimon card with [Aqua] or [Sea Animal] in one of its traits from your hand under this Digimon as its bottom digivolution card, ＜Draw 1＞.",
            "【登場時】自分の手札から、青のLv.3のデジモンカードか特徴に「水棲」を含むデジモンカード1枚をこのデジモンの進化元の下に置くことで、≪1ドロー≫。",
            "【登場時】從我方手牌中，將1張藍色Lv.3的數碼寶貝卡或含有「水棲」特徵的數碼寶貝卡放置在此數碼寶貝的進化元最下面，並《1抽》。",
            "【登场时】可从我方的手牌中，将1张Lv.3的蓝色数码宝贝卡牌或特征中包含“水栖”的数码宝贝卡牌置于此数码宝贝的进化源最下方，并《抽1张卡》。",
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_LV3: CardDef = CardDef {
        number: "T-BL3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static AQUA: CardDef = CardDef {
        number: "T-AQ",
        name: "Aquamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    static INELIGIBLE: CardDef = CardDef {
        number: "T-IN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place a blue Lv.3 from hand under self (bottom), then draw 1.
    #[test]
    fn places_blue_lv3_under_then_draws() {
        let reg = Registry::new(vec![&CARD, &BLUE_LV3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 1; // Penguinmon enters as iid 1
        g.players[0].hand = vec!["BT11-024".into(), "T-BL3".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let peng = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            peng.stack_bottom().map(String::as_str),
            Some("T-BL3"),
            "placed at the BOTTOM"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "drew 1"
        );
    }

    // [On Play]: an [Aqua]-trait Digimon is also eligible.
    #[test]
    fn places_aqua_trait_under_then_draws() {
        let reg = Registry::new(vec![&CARD, &AQUA, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 1;
        g.players[0].hand = vec!["BT11-024".into(), "T-AQ".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "drew 1 via [Aqua]"
        );
    }

    // [On Play]: declining the cost (or no eligible card) → no draw.
    #[test]
    fn no_eligible_card_no_draw() {
        let reg = Registry::new(vec![&CARD, &INELIGIBLE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 1;
        g.players[0].hand = vec!["BT11-024".into(), "T-IN".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        // No eligible hand card → no gate, no pause, no draw.
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "no eligible card → no draw"
        );
    }

    #[test]
    fn hand_only_cost_never_offers_a_tamer_under_card() {
        static TAMER: CardDef = CardDef {
            number: "T-PENGUIN-TAMER",
            card_type: CardType::Tamer,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&CARD, &BLUE_LV3, &FILLER, &TAMER]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 2;
        game.memory = 5;
        game.next_iid = 3;
        game.players[0]
            .battle
            .push(inst(1, &[BLUE_LV3.number, TAMER.number]));
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].deck = vec![FILLER.number.into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(engine.committed().players[0].hand.is_empty());
        assert_eq!(engine.committed().players[0].deck.len(), 1);
        assert_eq!(engine.committed().players[0].battle[0].stack().len(), 2);
    }
}
