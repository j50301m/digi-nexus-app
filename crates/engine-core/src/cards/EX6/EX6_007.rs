//! EX6-007 Zubamon.
//! digimon; red; play cost 4; level 3; DP 1000.
//! Traits: Weapon, Legend-Arms.
//! Form: Rookie. Attribute: Vaccine.
//! Digivolve:
//! red Lv.2: Cost 0.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] [Sakuttomon]/[Kakkinmon]: Cost 0
//! {Hand} [Main] By paying 1 cost and placing this card as 1 of your [Legend-Arms] trait or 1 of your level 3 Digimon's bottom digivolution card, that Digimon gets +4000 DP for the turn.[Your Turn] [Once Per Turn] When an effect adds to this Digimon's digivolution cards, ＜Draw 1＞.
//! Inherited:
//! [Your Turn] This Digimon gets +2000 DP.
//! Security:
//! None.

use crate::cards::prelude::*;

/// Host eligibility for the `{Hand}[Main]` placement: "1 of your [Legend-Arms] trait or 1 of your
/// level 3 Digimon". Any of the controller's Digimon whose top card has [Legend-Arms] OR is level 3.
fn host_ok(def: &impl CardTraits) -> bool {
    legend_arms(def, &crate::card_query::catalog::ex6_007::TRAIT_EXACT_1) || def.is_level(3)
}

/// Q3701: the whole `{Hand}[Main]` is one activation condition — offer it only with an eligible host
/// in play (no host ⇒ can't pay-only). Off-field run: `self_iid` is `None` (the card is in hand), so
/// no self-exclusion is needed.
fn has_host(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| host_ok(&d)))
}

use crate::decision::prompt::catalog::ex6_007::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::ex6_007::PLACE_HOST_PROMPT;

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
                delta: 4000,
                duration: Duration::ThisTurn,
            }]))
        }
    }),
});

fn when_under_placed(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    match ctx.event.clone() {
        Event::UnderPlaced { host, .. } if host == self_iid => {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }
        _ => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX6-007",
    name: "ズバモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(4),
    digivolve: &[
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
        // [Special Digivolution Condition] [Digivolve] [Sakuttomon]: Cost 0.
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("サクットモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // [Special Digivolution Condition] [Digivolve] [Kakkinmon]: Cost 0.
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("カッキンモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::WEAPON, crate::TypeTrait::LEGEND_ARMS],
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
                "{Hand} [Main] By paying 1 cost and placing this card as 1 of your [Legend-Arms] trait or 1 of your level 3 Digimon's bottom digivolution card, that Digimon gets +4000 DP for the turn.",
                "［手札］【メイン】1コスト支払い、このカードを特徴に「Legend-Arms」を持つかLv.3の自分のデジモン1体の進化元の下に置くことで、ターン終了まで、そのデジモンをDP+4000。",
                "［手牌］【主要】耗費1消耗值，將這張卡片放置在我方1隻擁有「Legend-Arms」特徵或Lv.3的數碼寶貝的進化元下面，在回合結束前，該數碼寶貝的DP值+4000。",
                "[手牌]【主要】可支付1费用，然后将此卡牌置于我方1只拥有“Legend-Arms”特征或Lv.3的数码宝贝的进化源最下方，直到回合结束为止，该数码宝贝的DP+4000。",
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
                "[Your Turn] [Once Per Turn] When an effect adds to this Digimon's digivolution cards, ＜Draw 1＞.",
                "【自分のターン】[ターンに1回]効果でこのデジモンの進化元が増えたとき、≪1ドロー≫。",
                "【我方回合】［每回合1次］因效果增加此數碼寶貝的進化元時，《1抽》。",
                "【我方的回合】[每回合1次]当此数码宝贝的进化源因效果而增加时，《抽1张卡》。",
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
        turn: TurnScope::YourTurn,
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
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static LV3_HOST: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3host",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4_PLAIN: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4plain",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn hand_main_only_legal_with_eligible_host() {
        let reg = Registry::new(vec![&CARD, &LV4_PLAIN, &LA_HOST, &LV3_HOST]);
        // Only a Lv.4 plain host → NOT a [Legend-Arms]/Lv.3 host → not offered.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-LV4"]));
        g.players[0].hand = vec!["EX6-007".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "no [Legend-Arms]/Lv.3 host ⇒ {{Hand}}[Main] not offered (Q3701)"
        );
        // Add a Legend-Arms host → offered.
        g.players[0].battle.push(stack_of(2, &["T-LAHOST"]));
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "eligible host ⇒ offered"
        );
    }

    #[test]
    fn hand_main_places_self_under_host_and_buffs_it() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-007".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // activation gate
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle); // host pick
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
        assert_eq!(host.stack_bottom().map(String::as_str), Some("EX6-007"));
        assert_eq!(host.stack_top().map(String::as_str), Some("T-LAHOST"));
        assert!(
            !c.players[0].hand.iter().any(|x| x == "EX6-007"),
            "left hand"
        );
        assert_eq!(c.memory, 4, "paid 1 memory");
        assert!(
            host.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(4000))),
            "host gained +4000 DP"
        );
    }

    // Q3701 / §15-7-2: the 1 memory and the placement are ONE cost — both ops sit in the `cost`
    // batch, so a placement that does not happen buys no DP. In an `Ops` batch after the memory the
    // +4000 DP would land whatever the placement did.
    #[test]
    fn the_memory_and_the_placement_are_one_cost_batch() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-007".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX6-007".into()),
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
            panic!("the memory and the placement are one cost (Q3701)");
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

    // §15-7-4: declining the gate pays no memory and leaves this card in hand.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-007".into()];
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
            c.players[0].hand.iter().any(|x| x == "EX6-007"),
            "Zubamon stayed in hand"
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

    // Placing a card under a Zubamon host (via another effect) on your turn draws 1.
    static PLACER: CardDef = CardDef {
        number: "T-PLACER",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn under_placed_draws_one_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &PLACER, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        // iid 10 = the host with EX6-007 as its TOP (so the self-keyed WhenUnderPlaced fires for it).
        g.players[0].battle.push(stack_of(10, &["EX6-007"]));
        g.players[0].battle.push(stack_of(20, &["T-SRC"]));
        g.players[0].battle.push(stack_of(30, &["T-PLACER"]));
        g.players[0].deck = vec!["T-SRC".into()]; // for the draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "drew 1 on the under-add");
    }

    #[test]
    fn inherited_plus_2000_on_your_turn_only() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["EX6-007", "T-SRC"]));
        g.turn = 0; // your turn
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000 + 2000);
        g.turn = 1; // opponent's turn
        assert_eq!(crate::effective_dp(&g, &reg, 1), 3000);
    }
}
