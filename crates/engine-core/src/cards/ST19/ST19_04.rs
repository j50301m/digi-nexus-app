//! ST19-04 PawnChessmon（ポーンチェスモン） — Yellow/Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Puppet], Virus.
//! Digivolve: Yellow/Black Lv.2: Cost 1.
//! Effect: [On Play] By trashing 1 card with the [Puppet] trait in your hand, ＜Draw 2＞.
//!         (Draw 2 cards from your deck.)
//! Inherited: ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST19-04",
    name: "ポーンチェスモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    // Two-color digivolve (§8-1-2-1): from a Lv.2 of EITHER colour, cost 1 — two alternative lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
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
    traits: &[crate::TypeTrait::PUPPET],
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
            "[On Play] By trashing 1 card with the [Puppet] trait in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【登場時】自分の手札から、特徴に「パペット型」を持つカード1枚を破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【登場時】從我方手牌中，廢除1張擁有「玩偶型」特徵的卡片，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【登场时】可从我方的手牌中，丢弃1张拥有“玩偶型”特征的卡牌，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::By(common::puppet_trash_draw(|_, d| {
                crate::card_query::catalog::st19_04::TRAIT_EXACT_1.matches(&d)
            })),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // [On Play]: playing PawnChessmon, then opting into the cost, trashes a [Puppet] from hand and
    // draws 2. Hand idx 0 = the PawnChessmon being played; idx 1 = a spare [Puppet] for the cost.
    #[test]
    fn on_play_trash_puppet_draws_two() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST19-04".into(), "ST19-04".into()];
        g.players[0].deck = vec!["ST19-04".into(), "ST19-04".into(), "ST19-04".into()];
        let before_deck = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            before_deck - 2,
            "＜Draw 2＞ removed 2 cards from the deck"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "ST19-04"),
            "the [Puppet] cost card was trashed"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
