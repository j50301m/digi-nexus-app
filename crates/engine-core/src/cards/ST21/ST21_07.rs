//! ST21-07 Palmon（パルモン） — Green Digimon, Lv.3, DP 1000, play cost 3, Rookie,
//! [Vegetation/ADVENTURE], Data.
//! Digivolve: (a) [Special Digivolution Condition] Lv.2 w/[ADVENTURE] trait: Cost 0 (effect text)
//!            (b) Green Lv.2: Cost 0 (the printed cost-area line. An earlier pass
//!                dropped it, believing the crawler had garbled the cost to 0; nothing was
//!                garbled — a promo printing was overwriting this card's base row).
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[ADVENTURE] trait: Cost 0
//!         [On Play] By trashing 1 card with the [ADVENTURE] trait in your hand, ＜Draw 2＞.
//!         (Draw 2 cards from your deck.)
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st21_07::TRASH_ADV_GATE;
use crate::decision::prompt::catalog::st21_07::TRASH_ADV_PICK;

// [On Play] By trashing 1 card with the [ADVENTURE] trait in your hand, <Draw 2>.

pub static CARD: CardDef = CardDef {
    number: "ST21-07",
    name: "パルモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Green],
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
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::ADVENTURE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] By trashing 1 card with the [ADVENTURE] trait in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【登場時】自分の手札から、特徴に「アドベンチャー」を持つカード1枚を破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【登場時】從我方手牌中，廢除1張擁有「大冒險」特徵的卡片，並《2抽》（從我方的卡組中抽取2張卡片）。",
            "【登场时】可从我方的手牌中，丢弃1张拥有“大冒险”特征的卡牌，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                |_, d| adventure(&d, &crate::card_query::catalog::st21_07::TRAIT_EXACT_1),
                &TRASH_ADV_GATE,
                &TRASH_ADV_PICK,
            )),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An OPTION with the [ADVENTURE] trait — proves the cost reads "card", not "Digimon card".
    static ADV_OPT: CardDef = CardDef {
        number: "T-AOPT",
        name: "AdvOption",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // An [ADVENTURE] Digimon — a second legal trash candidate (keeps the pick a real choice).
    static ADV_DIG: CardDef = CardDef {
        number: "T-ADIG",
        name: "AdvDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A trait-less hand card — must never be offered as the trash cost.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &ADV_OPT, &ADV_DIG, &PLAIN, &TOP, &FILLER])
    }

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] yes → the candidate list spans CARD TYPES ([ADVENTURE] Option AND Digimon; the
    // trait-less card excluded); trashing the OPTION pays the cost and draws 2.
    #[test]
    fn on_play_trashes_an_adventure_option_and_draws_two() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec![
            "ST21-07".into(),
            "T-AOPT".into(),
            "T-ADIG".into(),
            "T-PLAIN".into(),
        ];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut seen: Vec<&str> = Vec::new();
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    seen.push("gate");
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    seen.push("pick");
                    assert_eq!(
                        options,
                        vec!["T-AOPT".to_string(), "T-ADIG".to_string()],
                        "ANY card type with [ADVENTURE] qualifies; the trait-less card doesn't"
                    );
                    e.answer_choice(Answer::Indices(vec![0])) // trash the Option
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(seen, vec!["pick"], "one optional selection");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-AOPT"),
            "the [ADVENTURE] Option was trashed as the cost"
        );
        assert_eq!(
            (c.players[0].hand)
                .iter()
                .map(|card| card.number().clone())
                .collect::<Vec<_>>(),
            vec![
                "T-ADIG".to_string(),
                "T-PLAIN".to_string(),
                "T-FILL".to_string(),
                "T-FILL".to_string()
            ],
            "kept the unpicked cards and drew 2"
        );
        assert_eq!(c.players[0].deck.len(), 1, "drew exactly 2");
        assert_eq!(c.memory, 2, "only the play cost 3 was paid");
    }

    // Declining the gate is a no-op: nothing trashed, nothing drawn.
    #[test]
    fn declining_the_gate_trashes_and_draws_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST21-07".into(), "T-AOPT".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        let c = e.committed();
        assert!(c.players[0].trash.is_empty(), "nothing trashed");
        assert_eq!(
            c.players[0].hand,
            vec!["T-AOPT".to_string()],
            "hand untouched"
        );
        assert_eq!(c.players[0].deck.len(), 2, "no draw");
    }

    // No [ADVENTURE] card in hand ⇒ no offer at all (the gate never even asks).
    #[test]
    fn no_adventure_card_in_hand_skips_without_a_prompt() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST21-07".into(), "T-PLAIN".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no candidate ⇒ no decision"
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-PLAIN".to_string()]);
        assert_eq!(c.players[0].deck.len(), 2, "no draw");
    }

    // Inherited [All Turns] +1000 DP: live on BOTH players' turns while a digivolution card;
    // not granted when Palmon is the top itself.
    #[test]
    fn inherited_all_turns_plus_1000_dp() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST21-07", "T-TOP"])); // Palmon under a top
        g.players[0].battle.push(stack_of(2, &["ST21-07"])); // Palmon as the top
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "your turn: 5000 + 1000"
        );
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "opponent's turn too ([All Turns])"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            1000,
            "no inherited grant on the top itself"
        );
    }
}
