//! ST13-09 Ludomon（ルドモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Armor]/[Legend-Arms],
//! Data.
//! Digivolve: cost 0 from a Lv.2 Black OR Red.
//! Effect: [On Play] By placing this Digimon under 1 of your other Digimon that's red or has
//!         [Legend-Arms] in its traits as its bottom digivolution card, you may reveal the top card
//!         of your deck. You may play 1 Digimon card with [Legend-Arms] in its traits and a play
//!         cost of 7 or less among them without paying its memory cost. Add the rest to your hand.
//! Inherited: [Opponent's Turn] While you have a Digimon that's red or has [Legend-Arms] in its
//!            traits in play, this Digimon gains ＜Blocker＞.
//! Security: (none)

use crate::cards::prelude::*;

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_UNDER_GATE_PROMPT),
    payment: CostPlan::One(CostPart::PlaceSelfUnderDigimon {
        accept: |d| red_or_legend_arms(d, &crate::card_query::catalog::st13_09::TRAIT_EXACT_1),
        prompt: &PLACE_UNDER_HOST_PROMPT,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        reveal_then_play_one(
            ctx,
            1,
            RevealRest::Hand,
            false,
            |argument_0| {
                legend_arms_digimon_le7(
                    argument_0,
                    &crate::card_query::catalog::st13_09::TRAIT_EXACT_1,
                )
            },
            |_| Ok(Outcome::Sequence(Vec::new())),
        )
    }),
});

pub static CARD: CardDef = CardDef {
    number: "ST13-09",
    name: "ルドモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
        DigivolveReq {
            colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::ARMOR, crate::TypeTrait::LEGEND_ARMS],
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
            "[On Play] By placing this Digimon under 1 of your other Digimon that's red or has [Legend-Arms] in its traits as its bottom digivolution card, you may reveal the top card of your deck. You may play 1 Digimon card with [Legend-Arms] in its traits and a play cost of 7 or less among them without paying its memory cost. Add the rest to your hand.",
            "【登場時】このデジモンを特徴に「Legend-Arms」を持つか赤の他の自分のデジモン1体の進化元の下に置くことで、自分のデッキの上から1枚オープンする。そのカードが特徴に「Legend-Arms」を持つ登場コスト7以下のデジモンカードならコストを支払わずに登場できる。残りは手札に加える。",
            "【登場時】將此數碼寶貝放置在1隻我方其他擁有「Legend-Arms」特徵或紅色的數碼寶貝的進化元下面，並從我方卡組最上面翻開1張卡片。若是擁有「Legend-Arms」特徵且登場消耗值7以下的數碼寶貝卡則不需耗費消耗值即可登場。其餘卡片加入手牌。",
            "【登场时】可将此数码宝贝置于我方1只拥有“Legend-Arms”特征或其它红色数码宝贝的进化源最下方，并翻开我方卡组最上方的1张卡牌。若翻开的卡牌为拥有“Legend-Arms”特征的登场费用不高于7的数码宝贝卡牌时可以不支付费用登场。剩余的卡牌加入手牌。",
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
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
                    red_or_legend_arms(d, &crate::card_query::catalog::st13_09::TRAIT_EXACT_1)
                })
            },
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static REDHOST: CardDef = CardDef {
        number: "T-REDHOST",
        name: "RedHost",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LA3: CardDef = CardDef {
        number: "T-LA3",
        name: "LegendArms3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    // A plain black carrier (NOT red / Legend-Arms) so the Blocker condition depends on the red.
    static CARRIER: CardDef = CardDef {
        number: "T-CARRIER",
        name: "Carrier",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn the_placement_is_the_cost_and_the_reveal_is_what_it_buys() {
        let reg = Registry::new(vec![&CARD, &REDHOST, &LA3, &CARRIER, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST13-09"]));
        g.players[0].battle.push(stack_of(10, &["T-REDHOST"]));
        g.players[0].deck = vec!["T-LA3".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("ST13-09".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            CARD.effects[0].test_run(&ctx).expect("no pause")
        else {
            panic!("the placement cost must gate the reveal (§15-7-2)");
        };
        assert!(
            matches!(
                cost.as_slice(),
                [crate::OpData::PlaceUnderAsDigivolution {
                    source: 1,
                    host: 10
                }]
            ),
            "the cost batch holds the placement and nothing else: {cost:?}"
        );
    }

    #[test]
    fn on_play_places_self_under_red_host_and_plays_revealed_legend_arms() {
        let reg = Registry::new(vec![&CARD, &REDHOST, &LA3, &CARRIER, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(10, &["T-REDHOST"])); // red host (eligible)
        g.players[0].hand = vec!["ST13-09".into()];
        g.players[0].deck = vec!["T-LA3".into()];
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // host pick
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        ); // reveal play pick
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let p0 = &e.committed().players[0];
        let host = p0.battle.iter().find(|i| i.iid == 10).expect("host alive");
        assert_eq!(
            host.stack(),
            vec!["ST13-09".to_string(), "T-REDHOST".to_string()]
        );
        assert!(
            p0.battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LA3"))
        );
    }

    // Does the carrier (iid 1, Ludomon underneath) have <Blocker> on `turn`, with/without a red?
    fn carrier_has_blocker(turn: Pid, with_red: bool) -> bool {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RED]);
        let mut g = Game::new();
        g.turn = turn;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST13-09", "T-CARRIER"]));
        if with_red {
            g.players[0].battle.push(stack_of(2, &["T-RED"]));
        }
        if turn == 1 {
            crate::persistent_test_support::assert_keyword_outcome(
                &g,
                &reg,
                1,
                Property::Blocker,
                with_red,
            );
        }
        crate::has_keyword(&g, &reg, 1, Property::Blocker)
    }

    #[test]
    fn inherited_blocker_on_opponents_turn_with_a_red() {
        assert!(carrier_has_blocker(1, true));
    }

    #[test]
    fn inherited_no_blocker_without_red_or_legend_arms() {
        assert!(!carrier_has_blocker(1, false));
    }

    #[test]
    fn inherited_no_blocker_on_your_own_turn() {
        assert!(!carrier_has_blocker(0, true)); // [Opponent's Turn] only
    }
}
