//! ST19-05 PawnChessmon（ポーンチェスモン） — Black/Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Puppet], Virus.
//! Digivolve: Black/Yellow Lv.2: Cost 1.
//! Effect: ＜Blocker＞ (This Digimon can block in the blocker timing.)
//!         [On Deletion] By trashing 1 card with the [Puppet] trait in your hand, ＜Draw 2＞.
//!         (Draw 2 cards from your deck.)
//!
//! - properties: ＜Blocker＞ (§16-5) printed icon.
//! - effect[0] `[On Deletion]`: the shared "by trashing 1 [Puppet] in hand → Draw 2" body
//!   (`trash_puppet_in_hand_draw_two`, also on ST19-04's `[On Play]`).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST19-05",
    name: "ポーンチェスモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    // Two-color digivolve (§8-1-2-1): from a Lv.2 of EITHER colour, cost 1 — two alternative lines.
    digivolve: &[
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
    ],
    traits: &[crate::TypeTrait::PUPPET],
    properties: &[Property::Blocker],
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
            "[On Deletion] By trashing 1 card with the [Puppet] trait in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【消滅時】自分の手札から、特徴に「パペット型」を持つカード1枚を破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【消滅時】從我方手牌中，廢除1張擁有「玩偶型」特徵的卡片，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【消灭时】可从我方的手牌中，丢弃1张拥有“玩偶型”特征的卡牌，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnDeletion,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::By(common::puppet_trash_draw(|_, d| {
                crate::card_query::catalog::st19_05::TRAIT_EXACT_1.matches(&d)
            })),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: a §17 DP→0 deletion fires the trigger; opting in trashes a [Puppet] and draws 2.
    #[test]
    fn on_deletion_trash_puppet_draws_two() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        let mut pc = inst(1, &["ST19-05"]);
        pc.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-2000),
            crate::DurationData::ThisTurn, // §17-1-3-1: DP 0 → deletion → [On Deletion]
        ));
        g.players[0].battle = vec![pc];
        g.players[0].hand = vec!["ST19-05".into()]; // a [Puppet] to trash
        g.players[0].deck = vec!["ST19-05".into(), "ST19-05".into()];
        let before_deck = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
            "＜Draw 2＞ on deletion"
        );
    }
}
