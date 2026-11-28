//! EX6-009 Duramon.
//! digimon; red; play cost 7; level 5; DP 7000.
//! Traits: Weapon, Legend-Arms.
//! Form: Ultimate. Attribute: Vaccine.
//! Digivolve:
//! red Lv.4: Cost 3.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Legend-Arms] trait: Cost 3
//! {Hand} [Main] By paying 2 cost and placing this card as 1 of your [Legend-Arms] trait or 1 of your level 5 Digimon's bottom digivolution card, that Digimon gains ＜Security A. +1＞ for the turn.[Your Turn] [Once Per Turn] When an effect adds to this Digimon's digivolution cards, this Digimon gains ＜Raid＞ and ＜Piercing＞ for the turn.
//! Inherited:
//! [Your Turn] [Once Per Turn] When this Digimon's attack target is switched, trash the top card of your opponent's security stack.
//! Security:
//! None.

use crate::cards::prelude::*;

/// Host eligibility: "1 of your [Legend-Arms] trait or 1 of your level 5 Digimon".
fn host_ok(def: &impl CardTraits) -> bool {
    legend_arms(def, &crate::card_query::catalog::ex6_009::TRAIT_EXACT_1) || def.is_level(5)
}

/// Q3703: single activation condition — offer only with an eligible host in play.
fn has_host(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| host_ok(&d)))
}

use crate::decision::prompt::catalog::ex6_009::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::ex6_009::PLACE_HOST_PROMPT;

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
        CostStep::pay_memory(2),
        CostStep::place_hand(place_hosts, &PLACE_HOST_PROMPT, false, true),
    )),
    benefit: &EffectStage::Process(|_ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(1)) else {
            return Ok(Outcome::Nothing);
        };
        {
            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![host],
                keyword: Kw::SecurityAttack(1),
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
        Event::UnderPlaced { host, .. } if host == self_iid => Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![self_iid.clone()],
                keyword: Kw::Raid,
                duration: Duration::ThisTurn,
            },
            Op::GrantKeyword {
                targets: vec![self_iid],
                keyword: Kw::Piercing,
                duration: Duration::ThisTurn,
            },
        ])),
        _ => Ok(Outcome::Nothing),
    }
}

fn inherited_target_switched(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // "When THIS Digimon's attack target is switched" — subject-keyed on the attacker.
    let Event::TargetSwitched { attacker } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if attacker != self_iid {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-009",
    name: "デュラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[Legend-Arms] trait: Cost 3.
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &["Legend-Arms"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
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
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon's attack target is switched, trash the top card of your opponent's security stack.",
                "【自分のターン】[ターンに1回]このデジモンのアタックの対象が変更されたとき、相手のセキュリティを上から1枚破棄する。",
                "【我方回合】［每回合1次］此數碼寶貝的攻擊對象變更時，從對方安全區最上面廢除1張卡片。",
                "【我方的回合】[每回合1次]当此数码宝贝的攻击对象被变更时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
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
                "{Hand} [Main] By paying 2 cost and placing this card as 1 of your [Legend-Arms] trait or 1 of your level 5 Digimon's bottom digivolution card, that Digimon gains ＜Security A. +1＞ for the turn.",
                "［手札］【メイン】2コスト支払い、このカードを特徴に「Legend-Arms」を持つかLv.5の自分のデジモン1体の進化元の下に置くことで、ターン終了まで、そのデジモンは≪Sアタック+1≫を得る。",
                "［手牌］【主要】耗費2消耗值，將這張卡片放置在我方1隻擁有「Legend-Arms」特徵或Lv.5的數碼寶貝的進化元下面，在回合結束前，該數碼寶貝獲得《S攻擊+1》。",
                "[手牌]【主要】可支付2费用，然后将此卡牌置于我方1只拥有“Legend-Arms”特征或Lv.5的数码宝贝的进化源最下方，直到回合结束为止，该数码宝贝获得《安防攻击+1》效果。",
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
                "[Your Turn] [Once Per Turn] When an effect adds to this Digimon's digivolution cards, this Digimon gains ＜Raid＞ and ＜Piercing＞ for the turn.",
                "【自分のターン】[ターンに1回]効果でこのデジモンの進化元が増えたとき、ターン終了まで、このデジモンは≪突進≫と≪貫通≫を得る。",
                "【我方回合】［每回合1次］因效果增加此數碼寶貝的進化元時，在回合結束前，此數碼寶貝獲得《突進》和《貫通》。",
                "【我方的回合】[每回合1次]当此数码宝贝的进化源因效果而增加时，直到回合结束为止，此数码宝贝获得《突进》和《贯通》效果。",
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
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_target_switched(ctx),
            },
        ),
    ],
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
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static LV5_HOST: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5host",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static LV6_PLAIN: CardDef = CardDef {
        number: "T-LV6",
        name: "Lv6plain",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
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

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn hand_main_only_legal_with_eligible_host() {
        let reg = Registry::new(vec![&CARD, &LV6_PLAIN, &LV5_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-LV6"])); // Lv.6 plain — not eligible
        g.players[0].hand = vec!["EX6-009".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                })
        );
        g.players[0].battle.push(stack_of(2, &["T-LV5"])); // Lv.5 — eligible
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
    fn hand_main_places_self_and_grants_host_security_attack() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-009".into()];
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
        assert_eq!(host.stack_bottom().map(String::as_str), Some("EX6-009"));
        assert_eq!(c.memory, 3, "paid 2 memory");
        assert!(crate::has_keyword(c, &reg, 10, Property::SecurityAttack(1)));
    }

    // Q3703 / §15-7-2: the memory and the placement are ONE cost — both ops sit in the `cost`
    // batch, so a placement that does not happen buys nothing. In an `Ops` batch after the memory
    // the reward would land whatever the placement did.
    #[test]
    fn the_memory_and_the_placement_are_one_cost_batch() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-009".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX6-009".into()),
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
            panic!("the memory and the placement are one cost (Q3703)");
        };
        assert!(
            matches!(
                cost.as_slice(),
                [
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: -2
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

    #[test]
    fn under_placed_grants_raid_and_piercing_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &PLACER, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(10, &["EX6-009"]));
        g.players[0].battle.push(stack_of(20, &["T-SRC"]));
        g.players[0].battle.push(stack_of(30, &["T-PLACER"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
        let c = e.committed();
        assert!(crate::has_keyword(c, &reg, 10, Property::Raid));
        assert!(crate::has_keyword(c, &reg, 10, Property::Piercing));
    }

    // Inherited [Your Turn][OPT] TargetSwitched: Duramon (as a dv card under a host) attacks the
    // player; the opponent blocks → the attack target switches → trash the opponent's top security.
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static HOST_TOP: CardDef = CardDef {
        number: "T-HOSTTOP",
        name: "Hosttop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    #[test]
    fn inherited_target_switch_trashes_opponent_security_top() {
        let reg = Registry::new(vec![&CARD, &BLOCKER, &HOST_TOP]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 2;
        // Duramon sits UNDER the attacking host (its inherited [Your Turn] TargetSwitched box is live);
        // the ATTACKER is the host instance (iid 1), which IS `self_iid` for the inherited box.
        g.players[0]
            .battle
            .push(stack_of(1, &["EX6-009", "T-HOSTTOP"]));
        g.players[1].battle.push(stack_of(2, &["T-BLK"])); // <Blocker>
        g.players[1].security = vec!["T-BLK".into(), "T-BLK".into()]; // 2 security cards
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![2])); // block → target switches
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            e.committed().players[1].security.len(),
            1,
            "opponent's top security was trashed on the target switch"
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
        g.players[0].hand = vec!["EX6-009".into()];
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
            c.players[0].hand.iter().any(|x| x == "EX6-009"),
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
