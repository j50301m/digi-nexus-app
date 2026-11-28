//! EX7-051 Sparrowmon（スパロウモン） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, Data, [Avian].
//! Digivolve: Purple Lv.2: Cost 0.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.2 w/[Three Musketeers] in text: Cost 0.
//! [Effect]
//!   [Start of Your Main Phase] By placing 1 Option card with the [Three Musketeers] trait from your
//!     hand or trash as 1 of your Digimon's bottom digivolution card, ＜Draw 1＞.
//! [Inherited] ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!   battled.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_051::HOST_PICK;
use crate::decision::prompt::catalog::ex7_051::PLACE_GATE;
use crate::decision::prompt::catalog::ex7_051::SOURCE_PICK;

/// An Option card carrying the [Three Musketeers] trait — the placement source.
fn three_musketeers_option(d: &impl CardTraits) -> bool {
    d.is_option_card() && crate::card_query::catalog::ex7_051::TRAIT_EXACT_1.matches(&d)
}

/// `[Start of Your Main Phase]`: by placing 1 [Three Musketeers] Option from hand/trash as the
/// bottom digivolution card of one of your Digimon, ＜Draw 1＞.
static START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
            distinct_numbers: false,
            sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
            accept: |d| three_musketeers_option(&d),
            count: CostCardCount::Exact(1),
            pick: CostMixedCardPick::Together(&SOURCE_PICK),
            host: CostPlacementHost::Field {
                candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
                prompt: &HOST_PICK,
                auto_single: false,
            },
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;
            Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX7-051",
    name: "スパロウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Three Musketeers] in text: Cost 0 — the `name`
        // slot convention (no colour gate; the special line is text-scoped).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AVIAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Start of Your Main Phase]",
            "【自分のメインフェイズ開始時】",
            "【我方主要階段開始時】",
            "【我方的主要阶段开始时】",
        )),
        text: PromptText::new(
            "[Start of Your Main Phase] By placing 1 Option card with the [Three Musketeers] trait from your hand or trash as 1 of your Digimon's bottom digivolution card, ＜Draw 1＞.",
            "【自分のメインフェイズ開始時】自分の手札/トラッシュから、特徴に「三銃士」を持つオプションカード1枚を自分のデジモン1体の進化元の下に置くことで、≪1ドロー≫。",
            "【我方主要階段開始時】從我方手牌/廢卡區中，將1張擁有「三槍手」特徵的行動卡放置在我方1隻數碼寶貝的進化元下面，並《1抽》。",
            "【我方的主要阶段开始时】可从我方的手牌/废弃区中，将1张拥有“三枪手”特征的选项卡牌置于我方1只数码宝贝的进化源最下方，并《抽1张卡》。",
        ),
    }],
    effects: &[Effect::staged(
        When::StartOf(Phase::Main),
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &START_OF_MAIN_STAGES,
        },
    )],
    // Inherited ＜Retaliation＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Three Musketeers] Option (the placement source).
    static TMO: CardDef = CardDef {
        number: "T-TMO",
        name: "MusketeerOption",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    // A non-[Three Musketeers] Option (control: never a source).
    static PLO: CardDef = CardDef {
        number: "T-PLO",
        name: "PlainOption",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A host Digimon.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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

    /// p1 passes, handing the turn to p0; the `[Start of Your Main Phase]` box then fires on the
    /// freshly opened turn. `script` answers it. Returns the committed board.
    fn open_p0_main(g: Game, reg: &Registry, script: &[Answer]) -> Game {
        let mut e = Engine::new(g, reg);
        act_scripted(&mut e, Action::Pass, script);
        e.committed().clone()
    }

    /// The shared board: p0 owns Sparrowmon (iid 2) and a host (iid 1); p1 holds the turn.
    fn pregame() -> Game {
        let mut g = base_game();
        g.turn = 1; // p1's turn — passing opens p0's turn
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].battle.push(inst(2, &["EX7-051"]));
        g.players[0].deck = vec!["T-PLO".into(), "T-PLO".into(), "T-PLO".into()];
        g.players[1].deck = vec!["T-PLO".into(), "T-PLO".into()];
        g
    }

    // Placing a [3M] Option from hand under a host draws 1 — both halves land on the board.
    #[test]
    fn places_from_hand_and_draws() {
        let reg = Registry::new(vec![&CARD, &TMO, &PLO, &HOST]);
        let mut g = pregame();
        g.players[0].hand = vec!["T-TMO".into()];
        let c = open_p0_main(
            g,
            &reg,
            // gate yes, host iid 1, source index 0.
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1,
            ]))))],
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the host is still there");
        assert_eq!(
            host.stack(),
            vec!["T-TMO".to_string(), "T-HOST".to_string()],
            "the Option went UNDER the host (§4-4-2 bottom)"
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-TMO"));
        // The turn draw (1) plus the ＜Draw 1＞ the placement paid for.
        assert_eq!(c.players[0].deck.len(), 1, "3 − turn draw − ＜Draw 1＞");
    }

    // Placing a [3M] Option from TRASH (bottom) also draws 1.
    #[test]
    fn places_from_trash_and_draws() {
        let reg = Registry::new(vec![&CARD, &TMO, &PLO, &HOST]);
        let mut g = pregame();
        g.players[0].trash = vec!["T-TMO".into()];
        let c = open_p0_main(
            g,
            &reg,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1,
            ]))))],
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the host is still there");
        assert_eq!(
            host.stack(),
            vec!["T-TMO".to_string(), "T-HOST".to_string()]
        );
        assert!(c.players[0].trash.is_empty());
        assert_eq!(c.players[0].deck.len(), 1);
    }

    // No eligible [3M] Option → the whole clause (gate + draw) is skipped, nothing is asked.
    #[test]
    fn no_eligible_option_skips() {
        let reg = Registry::new(vec![&CARD, &TMO, &PLO, &HOST]);
        let mut g = pregame();
        g.players[0].hand = vec!["T-PLO".into()]; // not a [3M] Option
        let c = open_p0_main(g, &reg, &[]);
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the host is still there");
        assert_eq!(host.stack(), vec!["T-HOST".to_string()]);
        assert_eq!(c.players[0].deck.len(), 2, "only the turn draw");
    }

    // Inherited ＜Retaliation＞ present on the carrier.
    #[test]
    fn inherited_retaliation() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-051", "T-HOST"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "inherited ＜Retaliation＞ applies to the carrier"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
