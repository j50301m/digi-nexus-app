//! EX10-032 Proganomon（プロガノモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Mineral]/[LIBERATOR].
//! Digivolve: Black Lv.4: Cost 3.
//! [Effect]
//!   {Hand} [Main] If you have [Close], by placing 1 [Landramon] from your trash as any of your
//!     [Sunarizamon]'s bottom digivolution card, it digivolves into this card for a digivolution cost of
//!     3, ignoring digivolution requirements.
//!   [On Play] [When Digivolving] [When Attacking] By trashing any 1 [Mineral] or [Rock] trait card from
//!     your Digimon's digivolution cards, 1 of your such Digimon gains ＜Collision＞, ＜Piercing＞ and
//!     +3000 DP until your opponent's turn ends.
//! [Inherited]
//!   When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards,
//!     ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Security] (none)
//! Q&A:
//!   Q5091/Q5092 — (blank in the oracle; combination-cost / simultaneous-digivolve rulings not
//!     published) — no load-bearing change to the impl.
//!   Q5093 — the [On Play][When Digivolving][When Attacking] cost may trash a digivolution card from
//!     ANOTHER of your Digimon (cross-stack / multi-host).

use crate::card_query::catalog::ex10_032 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_032::COST_GATE;
use crate::decision::prompt::catalog::ex10_032::COST_PICK;
use crate::decision::prompt::catalog::ex10_032::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex10_032::GRANT_PICK;
use crate::decision::prompt::catalog::ex10_032::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::ex10_032::HAND_MAIN_HOST_PICK;

/// A card with the [Mineral] or [Rock] trait.
fn mineral_or_rock(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex10_032::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex10_032::TRAIT_EXACT_2.matches(&d)
}

/// The §15-8-4 condition: a field [Close] Tamer + a [Landramon] in the trash + a field [Sunarizamon].
fn can_activate_hand_main(ctx: &Ctx) -> bool {
    let me = ctx.controller;
    // "If you have [Close]" — a field Tamer named [Close].
    let has_close = ctx.game.battle(me).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && ctx.matches_name(&inst.iid(), &query::NAME_EXACT_1))
    });
    if !has_close {
        return false;
    }
    let has_landramon = ctx.game.trash(me).iter().any(|c| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_2.matches(&d)
        })
    });
    let has_sunarizamon = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| ctx.matches_name(&iid, &query::NAME_EXACT_3));
    has_landramon && has_sunarizamon
}

/// `{Hand}[Main]`: place a [Landramon] from trash under a [Sunarizamon], then that [Sunarizamon]
/// digivolves into THIS Proganomon (the activating hand card) for a fixed cost 3, ignoring reqs.
static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.activating_hand_idx().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_EXACT_3))
                },
                prompt: &HAND_MAIN_HOST_PICK,
                auto_single: false,
            },
            accept: |d| {
                d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_2.matches(&d)
            },
            count: CostCardCount::Exact(1),
            auto_all: true,
            prompt: &common::CARD_PLACEMENT_PICK,
            below_top: false,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            let Some(_hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            let Some(proga_idx) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: host,
                    hand_index: proga_idx,
                    payment: Payment::Specified(3),
                    requirements: crate::effect_evolution::catalog::ex10_032::IGNORE_ALL.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }]))
            }
        }),
    }),
};

/// Grantee = your field Digimon with the [Mineral]/[Rock] trait (effective).
fn grantees(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| mineral_or_rock(&d)))
        .collect()
}

/// `[On Play][When Digivolving][When Attacking]`: by trashing 1 [Mineral]/[Rock] dv card from your
/// Digimon (cross-stack), a [Mineral]/[Rock] Digimon gains ＜Collision＞ + ＜Piercing＞ + +3000 DP.
static COST_THEN_GRANT_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| ctx.all_digimons(Filter::your_digimon()),
        accept: Some(|d| mineral_or_rock(&d)),
        count: CostCardCount::Exact(1),
        prompt: &COST_PICK,
        auto_all: false,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let dur = until_their_turn_end(ctx);
        // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board (the
        // cost strips a digivolution card, which can change what an effective trait reads).
        let hosts = grantees(ctx);
        if hosts.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(grantee) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &GRANT_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![grantee.clone()],
                keyword: Kw::Collision,
                duration: dur.clone(),
            },
            Op::GrantKeyword {
                targets: vec![grantee.clone()],
                keyword: Kw::Piercing,
                duration: dur.clone(),
            },
            Op::ModifyDp {
                iid: grantee,
                delta: 3000,
                duration: dur,
            },
        ]))
    }),
});

/// inherited M1 reactor: when an effect trashes this card from a stack, ＜De-Digivolve 1＞ 1 opp Digimon.
fn inherited_trashed_dedigivolve(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &DEDIGI_PICK)?
            .first()
        {
            Some(t) => Outcome::Sequence(vec![Op::DeDigivolve {
                iid: t.clone(),
                max: 1,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX10-032",
    name: "プロガノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Main]",
                "{手札}【メイン】",
                "｛手牌｝【主要】",
                "{手牌}【主要】",
            )),
            text: PromptText::new(
                "{Hand} [Main] If you have [Close], by placing 1 [Landramon] from your trash as any of your [Sunarizamon]'s bottom digivolution card, it digivolves into this card for a digivolution cost of 3, ignoring digivolution requirements.",
                "{手札}【メイン】自分の「クローズ」がいるなら、自分のトラッシュから、「ランドラモン」1枚を自分の「スナリザモン」の進化元の下に置くことで、そのデジモンをこのカードに進化条件を無視して進化コスト3で進化させる。",
                "｛手牌｝【主要】若場上存在我方的「克洛茲」，從我方廢卡區中，將1張「陸龍獸」放置在我方「沙蜥蝪獸」的進化元下面，該數碼寶貝可無視進化條件耗費進化消耗值3進化成這張卡片。",
                "{手牌}【主要】若我方的场上存在“克洛兹”，则可从我方的废弃区中，将1张“沙地龙兽”置于我方“沙蜥蜴兽”的进化源最下方，并将该数码宝贝无视进化条件且支付3费用进化成此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking]",
                "【登場時】【進化時】【アタック時】",
                "【登場時】【進化時】【攻擊時】",
                "【登场时】【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] By trashing any 1 [Mineral] or [Rock] trait card from your Digimon's digivolution cards, 1 of your such Digimon gains ＜Collision＞, ＜Piercing＞ and +3000 DP until your opponent's turn ends.",
                "【登場時】【進化時】【アタック時】自分のデジモンの進化元から、特徴に「鉱物型」/「鉱石型」を持つカード1枚を破棄することで、相手のターン終了まで、特徴に「鉱物型」/「鉱石型」を持つ自分のデジモン1体は≪衝突≫と≪貫通≫を得て、DP+3000。",
                "【登場時】【進化時】【攻擊時】從我方數碼寶貝的進化元中，廢除1張擁有「礦物型」/「礦石型」特徵的卡片，在對方回合結束前，我方1隻擁有「礦物型」/「礦石型」特徵的數碼寶貝獲得《衝突》和《貫通》、DP值+3000。",
                "【登场时】【进化时】【攻击时】可从我方数码宝贝的进化源中，丢弃1张拥有“矿物型”/“矿石型”特征的卡牌，直到对方的回合结束为止，我方1只拥有“矿物型”/“矿石型”特征的数码宝贝获得《冲突》和《贯通》效果，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "このカードが特徴に「鉱物型」/「鉱石型」を持つデジモンの進化元から効果で破棄されたとき、相手のデジモン1体を≪退化1≫。",
                "這張卡片因效果而從擁有「礦物型」/「礦石型」特徵的數碼寶貝進化元中被廢除時，將對方1隻數碼寶貝《退化1》。",
                "当此卡牌因效果从拥有“矿物型”/“矿石型”特征的数码宝贝进化源中被丢弃时，将对方的1只数码宝贝《退化1》。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(can_activate_hand_main)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &COST_THEN_GRANT_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &COST_THEN_GRANT_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &COST_THEN_GRANT_STAGES,
            },
        ),
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    trashed_from_host_with_traits(
                        ctx,
                        &[
                            &crate::card_query::catalog::ex10_032::TRAIT_EXACT_1,
                            &crate::card_query::catalog::ex10_032::TRAIT_EXACT_2,
                        ],
                    )
                })),
                run: |ctx| inherited_trashed_dedigivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CLOSE: CardDef = CardDef {
        number: "T-CLOSE",
        name: "クローズ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SUNARIZAMON: CardDef = CardDef {
        number: "T-SUNA",
        name: "スナリザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    static LANDRAMON: CardDef = CardDef {
        number: "T-LAND",
        name: "ランドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    static MIN3: CardDef = CardDef {
        number: "T-MIN3",
        name: "Mineralmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ROCK_HOST: CardDef = CardDef {
        number: "T-ROCK",
        name: "RockHost",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashDigivolutionAt {
                            iid: ctx.game.test_reference(1),
                            stack_indices: vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(1),
                                        position,
                                    )
                                })
                                .collect(),
                            count: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // An opponent Digimon with a digivolution card (so ＜De-Digivolve 1＞ trims its top).
    static OPP_TOP: CardDef = CardDef {
        number: "T-OPPTOP",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OPPBASE",
        name: "OppBasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // {Hand}[Main]: with [Close] + [Landramon] in trash + a field [Sunarizamon], place Landramon under
    // Sunarizamon and digivolve it into Proganomon for cost 3. Driven through the real engine.
    #[test]
    fn hand_main_places_landramon_and_digivolves() {
        let reg = Registry::new(vec![&CARD, &CLOSE, &SUNARIZAMON, &LANDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6; // enough for the cost-3 digivolve
        g.next_iid = 40;
        g.players[0].hand = vec!["EX10-032".into()];
        g.players[0].trash = vec!["T-LAND".into()];
        g.players[0].battle.push(inst(1, &["T-SUNA"])); // field [Sunarizamon] (host)
        g.players[0].battle.push(inst(2, &["T-CLOSE"])); // field [Close] Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                // Proganomon's own [When Digivolving] "trash 1 [Mineral]/[Rock] dv card" mandatory
                // cost — trash T-SUNA (index 1) so the placed Landramon stays for the assertion.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        let sun = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host on field");
        assert_eq!(
            sun.stack_top().map(String::as_str),
            Some("EX10-032"),
            "Sunarizamon digivolved into Proganomon"
        );
        assert!(
            sun.stack().iter().any(|x| x == "T-LAND"),
            "Landramon placed as a digivolution card"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "EX10-032"),
            "Proganomon left the hand"
        );
    }

    // box #1 [On Play] (real drive): playing Proganomon, by trashing a [Mineral] dv card from another
    // host, grants a [Mineral] Digimon ＜Collision＞ + ＜Piercing＞ + +3000 DP.
    #[test]
    fn on_play_real_grants_collision_piercing_dp() {
        let reg = Registry::new(vec![&CARD, &MIN3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 7;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX10-032".into()];
        g.players[0].battle.push(inst(2, &["T-MIN3", "T-PLN"])); // the cross-stack cost source
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0]),
                Answer::Iids(vec![40]),
            ],
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 40, Property::Collision),
            "grantee (the played Proganomon) gained ＜Collision＞"
        );
        assert!(crate::has_keyword(c, &reg, 40, Property::Piercing));
        assert_eq!(crate::effective_dp(c, &reg, 40), 7000 + 3000);
    }

    // box #2 [When Digivolving] (real drive): digivolving into Proganomon grants the same riders.
    #[test]
    fn when_digivolving_real_grants_collision_piercing_dp() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &MIN3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // the digivolve source
        g.players[0].hand = vec!["EX10-032".into()];
        g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        g.players[0].battle.push(inst(2, &["T-MIN3", "T-PLN"])); // the cross-stack cost source
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![1])),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Collision),
            "the digivolved Proganomon gained ＜Collision＞ from [When Digivolving]"
        );
    }

    // box #3 [When Attacking] (real drive): a declared attack pays the cross-stack [Mineral] cost and
    // grants the attacker ＜Collision＞ + ＜Piercing＞ + +3000 DP.
    #[test]
    fn when_attacking_real_grants_collision_piercing_dp() {
        let reg = Registry::new(vec![&CARD, &MIN3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        let mut atk = inst(1, &["EX10-032"]);
        atk.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(atk);
        g.players[0].battle.push(inst(2, &["T-MIN3", "T-PLN"])); // the cross-stack cost source
        g.players[1].security = vec!["T-PLN".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
            ],
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Collision),
            "the attacker gained ＜Collision＞ from [When Attacking]"
        );
        assert!(crate::has_keyword(c, &reg, 1, Property::Piercing));
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.stack() == ["T-PLN"]),
            "the cost trashed the other host's [Mineral] digivolution card"
        );
    }

    // [When Attacking]: trash a [Mineral] dv card (cross-stack) → grant a [Mineral] Digimon
    // ＜Collision＞ + ＜Piercing＞ + +3000 DP. Pure `run`, revert-proof via the op set.
    #[test]
    fn attack_cost_grants_collision_piercing_dp() {
        let reg = Registry::new(vec![&CARD, &MIN3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        // Proganomon ([Mineral]) grantee at iid 1 (no under-cards).
        g.players[0].battle.push(inst(1, &["EX10-032"]));
        // Another host (iid 2) with a [Mineral] under-card at index 0 — the cross-stack cost source.
        g.players[0].battle.push(inst(2, &["T-MIN3", "T-PLN"]));
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![1]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-032".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let (_, resolved) = crate::sim::Sim::test_cost_body(&CARD.effects[1], &ctx, &answers)
            .expect("resolves payment and benefit");
        assert_eq!(
            resolved.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack()
                .len(),
            1,
            "the other host lost its chosen under-card"
        );
        assert!(crate::has_keyword(&resolved, &reg, 1, Property::Collision));
        assert!(crate::has_keyword(&resolved, &reg, 1, Property::Piercing));
        assert_eq!(
            crate::effective_dp(&resolved, &reg, 1),
            crate::effective_dp(&g, &reg, 1) + 3000
        );
    }

    // §15-7-4: the "by trashing" cost is offered as a labeled gate, and declining it trashes
    // nothing and grants nothing.
    #[test]
    fn declining_the_cost_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &MIN3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 7;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX10-032".into()];
        g.players[0].battle.push(inst(2, &["T-MIN3", "T-PLN"])); // the cross-stack cost source
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&COST_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the cost was offered as a labeled gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(2),
            "declined — the [Mineral] under-card stayed"
        );
        assert!(
            !crate::has_keyword(c, &reg, 40, Property::Collision),
            "declined — no ＜Collision＞ granted"
        );
    }

    // Inherited: an effect trashes Proganomon from a digivolution stack → ＜De-Digivolve 1＞ an opp
    // Digimon (its top dv card is trashed). Revert-sensitive through the real engine.
    #[test]
    fn effect_trash_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &ROCK_HOST, &TRASHER, &OPP_TOP, &OPP_BASE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-032", "T-ROCK"])); // Proganomon at stack index 0
        g.players[1].battle.push(inst(9, &["T-TRASH"]));
        g.players[1]
            .battle
            .push(inst(10, &["T-OPPBASE", "T-OPPTOP"])); // opp with a dv card to trim
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack().iter().any(|x| x == "EX10-032")),
            "Proganomon was trashed from the digivolution cards"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp still on field");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OPPBASE"),
            "the opponent's top dv card was trashed by ＜De-Digivolve 1＞"
        );
    }
}
