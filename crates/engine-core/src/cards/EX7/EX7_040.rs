//! EX7-040 ToyAgumon（トイアグモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, Virus, [Puppet].
//! Digivolve: Black Lv.2: Cost 0.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.2 w/[Three Musketeers] in text: Cost 0.
//! [Effect]
//!   [On Play] By trashing 1 card with the [Three Musketeers] trait in your hand, ＜Draw 2＞.
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_040::TRASH_GATE;
use crate::decision::prompt::catalog::ex7_040::TRASH_PICK;

/// A [Three Musketeers]-TRAIT card (any card type — the [On Play] hand-trash cost).
fn three_musketeers_trait(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex7_040::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "EX7-040",
    name: "トイアグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Three Musketeers] in text: Cost 0 (`in_text`,
        // no colour gate).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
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
            "[On Play] By trashing 1 card with the [Three Musketeers] trait in your hand, ＜Draw 2＞.",
            "【登場時】自分の手札から、特徴に「三銃士」を持つカード1枚を破棄することで、≪2ドロー≫。",
            "【登場時】從我方手牌中，廢除1張擁有「三槍手」特徵的卡片，並《2抽》。",
            "【登场时】可从我方的手牌中，丢弃1张拥有“三枪手”特征的卡牌，并《抽2张卡》。",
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
                |_, d| three_musketeers_trait(d),
                &TRASH_GATE,
                &TRASH_PICK,
            )),
        },
    )],
    // Inherited ＜Reboot＞: a role-scoped grant, live only while buried under a carrier.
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

    // A [Three Musketeers]-trait hand card (the [On Play] cost candidate).
    static TM_CARD: CardDef = CardDef {
        number: "T-TM",
        name: "Musketeermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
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
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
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

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [On Play]: trash the [3M]-trait hand card → ＜Draw 2＞.
    #[test]
    fn on_play_trashes_three_musketeers_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &TM_CARD, &PLAIN]);
        let mut g = base_game();
        // Playing index 0 leaves [T-PLAIN, T-TM] in hand; only T-TM is a [3M] candidate.
        g.players[0].hand = vec!["EX7-040".into(), "T-PLAIN".into(), "T-TM".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-TM".to_string()],
            "the [3M]-trait hand card was trashed as the cost"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "＜Draw 2＞ took two off the deck"
        );
        // Hand: T-PLAIN kept + the 2 drawn cards; T-TM paid, EX7-040 played.
        assert_eq!(c.players[0].hand.len(), 3);
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["EX7-040".to_string()])
        );
    }

    // REVERT-PROOF: no [3M]-trait hand card → the [On Play] never even offers its gate.
    #[test]
    fn on_play_skips_without_three_musketeers_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX7-040".into(), "T-PLAIN".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(c.players[0].trash.is_empty(), "nothing trashed");
        assert_eq!(c.players[0].deck.len(), 3, "nothing drawn");
        assert_eq!(c.players[0].hand, vec!["T-PLAIN".to_string()]);
    }

    // Declining the gate keeps the hand card and draws nothing.
    #[test]
    fn on_play_declined_keeps_the_card() {
        let reg = Registry::new(vec![&CARD, &TM_CARD, &PLAIN]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX7-040".into(), "T-TM".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-TM".to_string()]);
        assert_eq!(c.players[0].deck.len(), 3);
        assert!(c.players[0].trash.is_empty());
    }

    // Inherited ＜Reboot＞ grants to the carrier while ToyAgumon is a digivolution card under it.
    #[test]
    fn inherited_reboot_grants_to_carrier() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-040", "T-CAR"]));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Reboot, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "the carrier gains ＜Reboot＞ from the buried ToyAgumon"
        );
    }
}
