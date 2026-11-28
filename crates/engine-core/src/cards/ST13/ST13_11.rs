//! ST13-11 TiaLudomon（ティアルドモン） — Black Digimon, Lv.4, DP 4000, play cost 5, Champion,
//! [Armor]/[Legend-Arms], Data.
//! Digivolve: cost 2 from a Lv.3 Black OR Red.
//! Effect: [On Play] By placing this Digimon under 1 of your other Digimon that's red or has
//!         [Legend-Arms] in its traits as its bottom digivolution card, 1 of your Digimon gains
//!         ＜Reboot＞ until the end of your opponent's turn.
//! Inherited: [Opponent's Turn] While you have a Digimon that's red or has [Legend-Arms] in its
//!            traits in play, this Digimon gains ＜Blocker＞.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st13_11::{GRANT_REBOOT, PLACE_UNDER_GATE};

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_UNDER_GATE),
    payment: CostPlan::One(CostPart::PlaceSelfUnderDigimon {
        accept: |d| red_or_legend_arms(d, &crate::card_query::catalog::st13_11::TRAIT_EXACT_1),
        prompt: &PLACE_UNDER_GATE,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(t) = ctx.pick_digimon_prompt(
            Filter::your_digimon().exclude(ctx.self_iid.clone()),
            false,
            &GRANT_REBOOT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![t],
            keyword: Kw::Reboot,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "ST13-11",
    name: "ティアルドモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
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
            level: Some(3),
            cost: 2,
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
            "[On Play] By placing this Digimon under 1 of your other Digimon that's red or has [Legend-Arms] in its traits as its bottom digivolution card, 1 of your Digimon gains ＜Reboot＞ until the end of your opponent's turn. (Unsuspend this Digimon during your opponent's unsuspend phase.)",
            "【登場時】このデジモンを特徴に「Legend-Arms」を持つか赤の他の自分のデジモン1体の進化元の下に置くことで、次の相手のターン終了まで、自分のデジモン1体は≪再起動≫（相手のアクティブフェイズに、このデジモンをアクティブにする）を得る。",
            "【登場時】將此數碼寶貝放置在1隻我方其他擁有「Legend-Arms」特徵或紅色的數碼寶貝的進化元下面，在下一個對方回合結束前，我方1隻數碼寶貝獲得《再起動》（在對方的活動階段，此數碼寶貝置為活動狀態）。",
            "【登场时】可将此数码宝贝置于我方1只拥有“Legend-Arms”特征或其它红色数码宝贝的进化源最下方，直到下个对方的回合结束为止，我方的1只数码宝贝获得《重启》（在对方的激活阶段中，将此数码宝贝转换为活跃状态）效果。",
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
                    red_or_legend_arms(d, &crate::card_query::catalog::st13_11::TRAIT_EXACT_1)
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

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn the_placement_is_the_cost_and_the_reboot_is_what_it_buys() {
        let reg = Registry::new(vec![&CARD, &REDHOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST13-11"]));
        g.players[0].battle.push(stack_of(10, &["T-REDHOST"]));
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("ST13-11".into()),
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
            panic!("the placement cost must gate the ＜Reboot＞ grant (§15-7-2)");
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
    fn on_play_places_self_under_then_grants_reboot() {
        let reg = Registry::new(vec![&CARD, &REDHOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(10, &["T-REDHOST"])); // red host = the only other Digimon
        g.players[0].hand = vec!["ST13-11".into()];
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
        ); // Reboot target pick
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle); // grant to the host
        let p0 = &e.committed().players[0];
        let host = p0.battle.iter().find(|i| i.iid == 10).expect("host alive");
        assert_eq!(
            host.stack(),
            vec!["ST13-11".to_string(), "T-REDHOST".to_string()]
        );
        // The host gained ＜Reboot＞ (a granted-keyword buff).
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            10,
            Property::Reboot
        ));
    }

    #[test]
    fn inherited_keyword_changes_battle_outcome() {
        static HOST: CardDef = CardDef {
            number: "TEST-KW-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            colors: &[Color::Red],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(Instance::new(
            1,
            vec![CARD.number.into(), HOST.number.into()],
        ));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        g.players[0].battle[0] = Instance::new(1, vec![HOST.number.into()]);
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            false,
        );
    }
    #[test]
    fn self_placed_tialudomon_grants_reboot_until_next_opponent_end() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::kaiser_game(owner, "ST13-11", "BT8-067");
            game.players[owner].battle[0].suspended = true;
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::kaiser_play(&mut engine, &registry),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::Idle
            );
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .all(|i| i.iid != 100),
                "the grant survives its source moving under the host"
            );
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Reboot
            ));
            for handover in 0..2 {
                assert_eq!(
                    witness::act(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
                assert!(
                    crate::has_keyword(engine.game(), &registry, 1, Property::Reboot),
                    "the next opponent end has not occurred"
                );
                if handover == 0 {
                    assert_eq!(
                        witness::act(
                            &mut engine,
                            &registry,
                            Action::Attack {
                                attacker: 1,
                                target: crate::AttackTargetData::Digimon(10)
                            }
                        ),
                        StepResult::Idle
                    );
                    assert!(
                        engine.game().players[owner]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .suspended
                    );
                }
            }
            assert!(
                !engine.game().players[owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .suspended,
                "Reboot actually unsuspends the host at the next opponent phase"
            );
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert!(!crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Reboot
            ));
        }
    }
}
