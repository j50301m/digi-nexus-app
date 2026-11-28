//! EX12-054 Guardromon（ガードロモン） — Digimon / Black / Lv.4 / DP 5000 / play cost 5 / Champion / Virus /
//!   [Machine]/[ME].
//! Digivolve: Black Lv.3: Cost 2.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[ME] trait: Cost 2.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] By trashing 1 card with the [Machine], [Cyborg] or [ME] trait
//!     from your hand, ＜Draw 2＞.
//! [Inherited]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_054::TRASH_GATE;
use crate::decision::prompt::catalog::ex12_054::TRASH_PICK;

/// A card with the [Machine], [Cyborg] or [ME] trait (the trash-cost hand filter).
fn machine_cyborg_or_me(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_054::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex12_054::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::ex12_054::TRAIT_EXACT_3.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "EX12-054",
    name: "ガードロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[ME] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ME"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::ME],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] By trashing 1 card with the [Machine], [Cyborg] or [ME] trait from your hand, ＜Draw 2＞.",
            "【登場時】【進化時】自分の手札から、特徴「マシーン型」/「サイボーグ型」/「ME」を持つカード1枚を破棄することで、≪2ドロー≫。",
            "【登場時】【進化時】從我方手牌中，廢除1張擁有「機械型」/「生化型」/「ME」特徵的卡片，《2抽》。",
            "【登场时】【进化时】可从我方的手牌中，丢弃1张拥有“机械型”/“改造型”/“ME”特征的卡牌，并《抽2张卡》。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                    |_, d| machine_cyborg_or_me(d),
                    &TRASH_GATE,
                    &TRASH_PICK,
                )),
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                    |_, d| machine_cyborg_or_me(d),
                    &TRASH_GATE,
                    &TRASH_PICK,
                )),
            },
        ),
    ],
    // Inherited ＜Blocker＞.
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

    // A [Machine]-trait card in hand — the trash-cost candidate.
    static MACH: CardDef = CardDef {
        number: "T-MACH",
        name: "Machinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // Neither [Machine]/[Cyborg]/[ME] — not trashable for the cost.
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A carrier top for the inherited ＜Blocker＞.
    static CARR: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// A black Lv.3 to digivolve EX12-054 off (its printed Black-Lv.3 line).
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        // Above the play cost, so paying it does not hand the turn over mid-effect.
        g.memory = 9;
        g.next_iid = 30;
        g
    }

    // [On Play]: trash the [Machine] hand card → ＜Draw 2＞ (§15-7 all-or-nothing).
    #[test]
    fn on_play_trashes_machine_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &MACH, &VANILLA]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX12-054".into(), "T-MACH".into(), "T-VAN".into()];
        g.players[0].deck = vec!["T-VAN".into(), "T-VAN".into(), "T-VAN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the only [Machine] candidate
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|card| card == "T-MACH"),
            "the [Machine] card was trashed as the cost"
        );
        assert!(c.players[0].trash.iter().any(|card| card == "T-MACH"));
        // T-VAN stayed + 2 drawn.
        assert_eq!(c.players[0].hand.len(), 3, "＜Draw 2＞ resolved");
        assert_eq!(c.players[0].deck.len(), 1);
    }

    // Declining the §15-7 cost gate stops the whole clause: nothing trashed, nothing drawn.
    #[test]
    fn declining_the_gate_draws_nothing() {
        let reg = Registry::new(vec![&CARD, &MACH, &VANILLA]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX12-054".into(), "T-MACH".into()];
        g.players[0].deck = vec!["T-VAN".into(), "T-VAN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-MACH".to_string()]);
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // No matching hand card: the by-cost is unpayable → the clause is skipped without even a gate
    // (an unscripted pause would fail this test).
    #[test]
    fn no_matching_hand_card_skips() {
        let reg = Registry::new(vec![&CARD, &VANILLA]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX12-054".into(), "T-VAN".into()];
        g.players[0].deck = vec!["T-VAN".into(), "T-VAN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-VAN".to_string()]);
        assert_eq!(c.players[0].deck.len(), 2, "nothing was drawn");
    }

    // [When Digivolving]: the same clause fires off the Black-Lv.3 digivolve line.
    #[test]
    fn when_digivolving_trashes_machine_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &MACH, &VANILLA, &SRC3]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].hand = vec!["EX12-054".into(), "T-MACH".into()];
        // 1 for the §8-1-3 digivolve draw + 2 for ＜Draw 2＞.
        g.players[0].deck = vec!["T-VAN".into(), "T-VAN".into(), "T-VAN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(!c.players[0].hand.iter().any(|card| card == "T-MACH"));
        assert_eq!(c.players[0].hand.len(), 3, "1 digivolve draw + ＜Draw 2＞");
        assert!(c.players[0].deck.is_empty());
    }

    // Printed ＜Blocker＞ on the top card AND the inherited grant while buried both read true.
    #[test]
    fn blocker_printed_and_inherited() {
        let reg = Registry::new(vec![&CARD, &CARR]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX12-054"])); // printed
        g.players[0].battle.push(inst(2, &["EX12-054", "T-CARR"])); // inherited grant to the host
        g.players[0].battle.push(inst(3, &["T-CARR"])); // no source
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed"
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
            "inherited grant"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Blocker),
            "no source, no grant"
        );
    }
}
