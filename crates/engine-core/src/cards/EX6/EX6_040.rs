//! EX6-040 TiaLudomon.
//! digimon; black; play cost 5; level 4; DP 4000.
//! Traits: Armor, Legend-Arms.
//! Form: Champion. Attribute: Data.
//! Digivolve:
//! black Lv.3: Cost 2.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Legend-Arms] trait: Cost 2
//! {Hand} [Main] By paying 1 cost and placing this card as 1 of your [Legend-Arms] trait or 1 of your level 4 Digimon's bottom digivolution card, that Digimon gets +2000 DP until the end of your opponent's turn.[Your Turn] [Once Per Turn] When an effect adds to this Digimon's digivolution cards, it gains ＜Blocker＞ and ＜Reboot＞ until the end of your opponent's turn.
//! Inherited:
//! [Opponent's Turn] This Digimon gets +2000 DP.
//! Security:
//! None.

use crate::cards::prelude::*;

/// Host eligibility: "1 of your [Legend-Arms] trait or 1 of your level 4 Digimon".
fn host_ok(def: &impl CardTraits) -> bool {
    legend_arms(def, &crate::card_query::catalog::ex6_040::TRAIT_EXACT_1) || def.is_level(4)
}

/// Q3762: single activation condition — offer only with an eligible host in play.
fn has_host(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| host_ok(&d)))
}

use crate::decision::prompt::catalog::ex6_040::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::ex6_040::PLACE_HOST_PROMPT;

/// Your Digimon this card may be placed under.
fn place_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| host_ok(&d)))
        .collect()
}

static HAND_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&HAND_MAIN_GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::pay_memory(1),
        CostStep::place_hand(place_hosts, &PLACE_HOST_PROMPT, false, true),
    )),
    benefit: &EffectStage::Process(|_ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(1)) else {
            return Ok(Outcome::Nothing);
        };
        {
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: host,
                delta: 2000,
                duration: Duration::UntilNextTurn,
            }]))
        }
    }),
});

/// `[Your Turn][Once Per Turn]` `When::WhenUnderPlaced` (self-keyed): a dv card added to THIS Digimon
/// on your turn → it gains ＜Blocker＞ + ＜Reboot＞ until the end of your opponent's turn.
fn when_under_placed(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    match ctx.event.clone() {
        Event::UnderPlaced { host, .. } if host == self_iid => Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![self_iid.clone()],
                keyword: Kw::Blocker,
                duration: Duration::UntilNextTurn,
            },
            Op::GrantKeyword {
                targets: vec![self_iid],
                keyword: Kw::Reboot,
                duration: Duration::UntilNextTurn,
            },
        ])),
        _ => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX6-040",
    name: "ティアルドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[Legend-Arms] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["Legend-Arms"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ARMOR, crate::TypeTrait::LEGEND_ARMS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Main]",
                "［手札］【メイン】",
                "［手牌］【主要】",
                "[手牌]【主要】",
            )),
            text: PromptText::new(
                "{Hand} [Main] By paying 1 cost and placing this card as 1 of your [Legend-Arms] trait or 1 of your level 4 Digimon's bottom digivolution card, that Digimon gets +2000 DP until the end of your opponent's turn.",
                "［手札］【メイン】1コスト支払い、このカードを特徴に「Legend-Arms」を持つかLv.4の自分のデジモン1体の進化元の下に置くことで、相手のターン終了まで、そのデジモンをDP+2000。",
                "［手牌］【主要】耗費1消耗值，將這張卡片放置在我方1隻擁有「Legend-Arms」特徵或Lv.4的數碼寶貝的進化元下面，在對方回合結束前，該數碼寶貝的DP值+2000。",
                "[手牌]【主要】可支付1费用，然后将此卡牌置于我方1只拥有“Legend-Arms”特征或Lv.4的数码宝贝的进化源最下方，直到对方的回合结束为止，该数码宝贝的DP+2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When an effect adds to this Digimon's digivolution cards, it gains ＜Blocker＞ and ＜Reboot＞ until the end of your opponent's turn.",
                "【自分のターン】[ターンに1回]効果でこのデジモンの進化元が増えたとき、相手のターン終了まで、このデジモンは≪ブロッカー≫と≪再起動≫を得る。",
                "【我方回合】［每回合1次］因效果增加此數碼寶貝的進化元時，在對方回合結束前，此數碼寶貝獲得《格擋》和《再起動》。",
                "【我方的回合】[每回合1次]当此数码宝贝的进化源因效果而增加时，直到对方的回合结束为止，此数码宝贝获得《阻挡者》和《重启》效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(has_host)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_under_placed(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LA_HOST: CardDef = CardDef {
        number: "T-LAHOST",
        name: "LegendHost",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static LV4_HOST: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4host",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV5_PLAIN: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5plain",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    #[test]
    fn special_dig_lv3_legend_arms_line() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.level == Some(3) && r.traits == ["Legend-Arms"] && r.cost == 2),
            "the Lv.3 w/[Legend-Arms] special line is present"
        );
    }

    #[test]
    fn hand_main_only_legal_with_eligible_host() {
        let reg = Registry::new(vec![&CARD, &LV5_PLAIN, &LV4_HOST]);
        let mut g = main_game();
        g.players[0].battle.push(stack_of(1, &["T-LV5"])); // Lv.5 plain — not eligible
        g.players[0].hand = vec!["EX6-040".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                })
        );
        g.players[0].battle.push(stack_of(2, &["T-LV4"])); // Lv.4 — eligible
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    #[test]
    fn hand_main_places_self_and_buffs_host() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = main_game();
        g.players[0].battle.push(stack_of(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-040".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // activation gate
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "both cost ops took effect — no §15-7-2 line"
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("EX6-040"),
            "placed at bottom"
        );
        assert_eq!(c.memory, 4, "paid 1 memory");
        assert!(
            host.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(2000))
                    && matches!(b.duration, crate::DurationData::UntilNextTurn)),
            "host gained +2000 DP until the end of the opponent's turn"
        );
    }

    // Q3762 / §15-7-2: the memory and the placement are ONE cost — both ops sit in the `cost`
    // batch, so a placement that does not happen buys nothing. In an `Ops` batch after the memory
    // the reward would land whatever the placement did.
    #[test]
    fn the_memory_and_the_placement_are_one_cost_batch() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = main_game();
        g.players[0].battle.push(stack_of(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-040".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX6-040".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 0 },
            When::Main,
            None,
            None,
            Some(0),
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            CARD.effects[0].test_run(&ctx).expect("no pause")
        else {
            panic!("the memory and the placement are one cost (Q3762)");
        };
        assert!(
            matches!(
                cost.as_slice(),
                [
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: -1
                    },
                    crate::OpData::PlaceHandCardUnderAsDigivolution {
                        host: 10,
                        hand_index: 0,
                        bottom: true
                    },
                ]
            ),
            "both halves of the by-cost are in the cost batch: {cost:?}"
        );
    }

    // Placing a card under TiaLudomon (top) on your turn grants it ＜Blocker＞ + ＜Reboot＞.
    static PLACER: CardDef = CardDef {
        number: "T-PLACER",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceUnderAsDigivolution {
                            source: _ctx.game.test_reference(20),
                            host: _ctx.game.test_reference(10),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn under_placed_grants_blocker_and_reboot_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &PLACER, &SRC]);
        let mut g = main_game();
        g.players[0].battle.push(stack_of(10, &["EX6-040"]));
        g.players[0].battle.push(stack_of(20, &["T-SRC"]));
        g.players[0].battle.push(stack_of(30, &["T-PLACER"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 10, Property::Blocker),
            "gained ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 10, Property::Reboot),
            "gained ＜Reboot＞"
        );
    }

    #[test]
    fn inherited_plus_2000_on_opponent_turn_only() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = main_game();
        g.players[0].battle.push(stack_of(1, &["EX6-040", "T-SRC"]));
        g.turn = 1; // opponent's turn
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000 + 2000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000 + 2000);
        g.turn = 0; // your turn
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000);
    }

    // §15-7-4: declining the gate pays no memory and leaves this card in hand.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = main_game();
        g.players[0].battle.push(stack_of(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-040".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert_eq!(c.memory, 5, "no cost was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX6-040"),
            "the card stayed in hand"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "nothing was placed under the host"
        );
    }
}
