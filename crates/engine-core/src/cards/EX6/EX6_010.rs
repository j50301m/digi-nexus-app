//! EX6-010 Durandamon.
//! digimon; red; play cost 12; level 6; DP 12000.
//! Traits: Holy Sword, Legend-Arms.
//! Form: Mega. Attribute: Vaccine.
//! Digivolve:
//! red Lv.5: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Legend-Arms] trait: Cost 4
//! {Hand} [Main] By paying 3 cost and placing this card as 1 of your [Legend-Arms] trait or 1 of your level 6 Digimon's bottom digivolution card, delete 1 of your opponent’s Digimon with as much or less DP as that Digimon.＜Raid＞ ＜Piercing＞[When Digivolving] 1 of your Digimon may attack.
//! Inherited:
//! ＜Piercing＞[Your Turn] While this Digimon is [RagnaLoardmon], it doesn't activate [Security] effects on cards it checks.
//! Security:
//! None.

use crate::card_query::catalog::ex6_010 as query;
use crate::cards::prelude::*;

/// Host eligibility: "1 of your [Legend-Arms] trait or 1 of your level 6 Digimon".
fn host_ok(def: &impl CardTraits) -> bool {
    legend_arms(def, &crate::card_query::catalog::ex6_010::TRAIT_EXACT_1) || def.is_level(6)
}

/// Q3704: single activation condition — offer only with an eligible host in play.
fn has_host(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| host_ok(&d)))
}

use crate::decision::prompt::catalog::ex6_010::ATTACKER_PROMPT;
use crate::decision::prompt::catalog::ex6_010::DELETE_PROMPT;
use crate::decision::prompt::catalog::ex6_010::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::ex6_010::PLACE_HOST_PROMPT;

fn placement_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| host_ok(&d)))
        .collect()
}

static HAND_MAIN: StagedProgram = StagedProgram {
    turn: TurnScope::Unmarked,
    uses_per_turn: 0,
    condition: Some(EffectCondition::AtActivation(has_host)),
    stages: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::Prepared(IndependentCosts::new(
            CostStep::pay_memory(3),
            CostStep::place_hand(placement_hosts, &PLACE_HOST_PROMPT, false, true),
        )),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(host) = input.paid().and_then(|paid| paid.placement_host(1)) else {
                return Ok(Outcome::Nothing);
            };
            let cap = ctx.dp(&host);
            let Some(target) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_dp(cap),
                false,
                &DELETE_PROMPT,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
        }),
    }),
};

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // Q3705: sickness and suspension still exclude attackers; effect attacks ignore ordinary memory gates.
    let attackers: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|a| ctx.can_effect_attack(a, OptionalAttackScope::Any))
        .collect();
    if attackers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Optional single pick: "up to 1" — labeled, declinable by an empty selection (min 0).
    let Some(attacker) = ctx
        .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker,
        scope: OptionalAttackScope::Any,
        end_of_turn: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-010",
    name: "デュランダモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[Legend-Arms] trait: Cost 4.
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 4,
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
    traits: &[crate::TypeTrait::HOLY_SWORD, crate::TypeTrait::LEGEND_ARMS],
    properties: &[Property::Raid, Property::Piercing],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] 1 of your Digimon may attack.",
                "【進化時】自分のデジモン1体でアタックできる。",
                "【進化時】我方1隻數碼寶貝可進行攻擊。",
                "【进化时】可以用我方的1只数码宝贝进行攻击。",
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
                "{Hand} [Main] By paying 3 cost and placing this card as 1 of your [Legend-Arms] trait or 1 of your level 6 Digimon's bottom digivolution card, delete 1 of your opponent’s Digimon with as much or less DP as that Digimon.＜Raid＞ ＜Piercing＞",
                "［手札］【メイン】3コスト支払い、このカードを特徴に「Legend-Arms」を持つかLv.6の自分のデジモン1体の進化元の下に置くことで、そのデジモンのDP以下の相手のデジモン1体を消滅させる。≪突進≫≪貫通≫",
                "［手牌］【主要】耗費3消耗值，將這張卡片放置在我方1隻擁有「Legend-Arms」特徵或Lv.6的數碼寶貝的進化元下面，並消滅對方1隻DP值低於等於該數碼寶貝的數碼寶貝。《突進》《貫通》",
                "[手牌]【主要】可支付3费用，然后将此卡牌置于我方1只拥有“Legend-Arms”特征或Lv.6的数码宝贝的进化源最下方，并消灭对方1只DP不高于该数码宝贝DP的数码宝贝。\n《突进》《贯通》",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(HAND_MAIN),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
    ],
    persistent: &[
        // Inherited ＜Piercing＞ (all turns).
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Piercing)],
            },
        },
        // Inherited [Your Turn]: while the carrier's top is [RagnaLoardmon], suppress the [Security]
        // effects of every card it checks (Q3706).
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |pctx| {
                    pctx.this_card()
                        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
                },
                grants: &[Modifier::SuppressCheckedOptionSecurity],
            },
        },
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
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static LV6_HOST: CardDef = CardDef {
        number: "T-LV6",
        name: "Lv6host",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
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
    // Opponent Digimon: one at 10000 (deletable ≤ host 13000) and one at 15000 (safe).
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OPPS",
        name: "OppSmall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OPPB",
        name: "OppBig",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static RAGNA: CardDef = CardDef {
        number: "T-RAGNA",
        name: "ラグナロードモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static OTHER7: CardDef = CardDef {
        number: "T-OTHER7",
        name: "Other7",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static LV5_SRC: CardDef = CardDef {
        number: "T-LV5SRC",
        name: "Lv5src",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn hand_main_only_legal_with_eligible_host() {
        let reg = Registry::new(vec![&CARD, &LV5_PLAIN, &LV6_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-LV5"])); // Lv.5 plain — not eligible
        g.players[0].hand = vec!["EX6-010".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                })
        );
        g.players[0].battle.push(stack_of(2, &["T-LV6"])); // Lv.6 — eligible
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
    fn hand_main_places_self_and_deletes_by_host_dp() {
        let reg = Registry::new(vec![&CARD, &LA_HOST, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(10, &["T-LAHOST"])); // host DP 13000
        g.players[0].hand = vec!["EX6-010".into()];
        g.players[1].battle.push(stack_of(20, &["T-OPPS"])); // 10000 — deletable
        g.players[1].battle.push(stack_of(21, &["T-OPPB"])); // 15000 — safe
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // activation gate
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        ); // host pick
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle); // delete pick (≤13000)
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 10),
            "host alive"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "10000 opp deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "15000 opp safe"
        );
        assert_eq!(c.memory, 2, "paid 3 memory");
    }

    #[test]
    fn payment_keeps_the_selected_host_and_reads_its_updated_dp() {
        static GROWING_HOST: CardDef = CardDef {
            number: "T-GROWING-HOST",
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|ctx| {
                    if ctx
                        .game
                        .instance(ctx.self_iid.as_ref().unwrap())
                        .is_some_and(|i| i.digivolution_len() > 0)
                    {
                        vec![Modifier::Dp(7000)]
                    } else {
                        vec![]
                    }
                }),
            }],
            name: "Growinghost",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            traits: &[crate::TypeTrait::LEGEND_ARMS],
            ..CardDef::EMPTY
        };
        for growing in [false, true] {
            let reg = Registry::new(vec![&CARD, &LA_HOST, &LV5_SRC, &GROWING_HOST, &OPP_SMALL]);
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 5;
            game.next_iid = 30;
            game.players[0].hand.push("EX6-010".into());
            game.players[0].battle.push(stack_of(10, &["T-LAHOST"]));
            game.players[0].battle.push(stack_of(
                11,
                &[if growing {
                    "T-GROWING-HOST"
                } else {
                    "T-LV5SRC"
                }],
            ));
            game.players[1].battle.push(stack_of(20, &["T-OPPS"]));
            let mut engine = Engine::new(game, &reg);
            assert_eq!(
                engine.act(Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );

            let result = engine.answer_choice(Answer::Iids(vec![11]));
            if growing {
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(
                    engine.answer_choice(Answer::Iids(vec![20])),
                    StepResult::Idle
                );
            } else {
                assert_eq!(
                    result,
                    StepResult::Idle,
                    "the unchosen 13000 DP host cannot supply the cap"
                );
            }
            let game = engine.committed();
            assert_eq!(game.memory, 2);
            assert_eq!(
                game.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 11)
                    .unwrap()
                    .stack_bottom()
                    .map(String::as_str),
                Some("EX6-010")
            );
            assert_eq!(game.players[1].battle.iter().any(|i| i.iid == 20), !growing);
        }
    }

    #[test]
    fn when_digivolving_offers_a_ready_attacker_and_can_decline() {
        // Digivolve EX6-010 from hand onto a Lv.5 Legend-Arms source → the [When Digivolving] box
        // pauses to ask which (if any) friendly Digimon attacks. Only a can-attack Digimon (iid 2,
        // played earlier — NOT the just-digivolved summoning-sick iid 1, Q3705) is a candidate.
        // Declining with an empty selection resolves cleanly (the attack itself is a "may").
        let reg = Registry::new(vec![&CARD, &LV5_SRC, &OTHER7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        // The Lv.5 Legend-Arms source Durandamon digivolves onto.
        let mut src = stack_of(1, &["T-LV5SRC"]);
        src.played_this_turn = false;
        src.entered_turn = 0;
        g.players[0].battle.push(src);
        // A separate ready friendly attacker (the only legal candidate).
        let mut atk = stack_of(2, &["T-OTHER7"]);
        atk.played_this_turn = false;
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["EX6-010".into()];
        g.players[0].deck = vec!["T-OTHER7".into()]; // for the §8-1-3 digivolve draw
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Red") && labels[1].en.contains("Legend-Arms"))
        );
        r = e.answer_choice(Answer::Number(1));
        // The box paused for the attacker pick (proving `when_digivolving` built a non-empty pool).
        assert_eq!(r, StepResult::AwaitDecision);
        // Decline (empty selection) → the optional attack is skipped and resolution finishes.
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        // Durandamon is now the top of iid 1 (the digivolve landed).
        let inst = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap();
        assert_eq!(inst.stack_top().map(String::as_str), Some("EX6-010"));
    }

    #[test]
    fn when_digivolving_pool_excludes_summoning_sick_attacker() {
        // With NO ready friendly Digimon (only the summoning-sick just-digivolved self), the box
        // builds an empty pool and does NOT pause (Q3705).
        let reg = Registry::new(vec![&CARD, &LV5_SRC, &OTHER7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        // The source is itself summoning-sick this turn (entered_turn == current turn_count),
        // so after the digivolve the only Digimon (iid 1) can't attack → empty pool.
        let mut src = stack_of(1, &["T-LV5SRC"]);
        src.played_this_turn = true;
        src.entered_turn = 1;
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["EX6-010".into()];
        g.players[0].deck = vec!["T-OTHER7".into()];
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Red") && labels[1].en.contains("Legend-Arms"))
        );
        r = e.answer_choice(Answer::Number(1));
        assert_eq!(
            r,
            StepResult::Idle,
            "no can-attack Digimon ⇒ the effect never pauses (Q3705)"
        );
    }

    // effect[1] END-TO-END: the picked friendly Digimon really ATTACKS. The two tests above only
    // reach the pool-building half — declining and an empty pool both end in `Outcome::Nothing`, so
    // the box never emits its `Op::OptionalDigimonAttack` on a committed pass.
    #[test]
    fn when_digivolving_granted_attack_resolves() {
        let reg = Registry::new(vec![&CARD, &LV5_SRC, &OTHER7, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3; // legal cost-4 digivolve crosses memory 0
        g.players[0].battle.push(stack_of(1, &["T-LV5SRC"])); // the digivolve target
        g.players[0].battle.push(stack_of(2, &["T-OTHER7"])); // the ready attacker (DP 15000)
        g.players[0].hand = vec!["EX6-010".into()];
        g.players[0].deck = vec!["T-OTHER7".into()]; // for the §8-1-3 digivolve draw
        // One opponent security card (a DP 10000 Digimon) — the attacker wins that §13 battle, and the
        // opponent is never at 0 security when checked, so the attack doesn't end the game.
        g.players[1].security = vec!["T-OPPS".into()];
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Red") && labels[1].en.contains("Legend-Arms"))
        );
        r = e.answer_choice(Answer::Number(1));
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.game().memory,
            -1,
            "the paid digivolve crossed memory 0 before attack selection"
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle); // attack the opponent player
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the granted attack really happened — the attacker is suspended (§11-2-3)"
        );
        assert!(
            c.players[1].security.is_empty(),
            "…and the opponent's checked security card lost the §13 battle"
        );
    }

    #[test]
    fn inherited_piercing_all_turns() {
        let reg = Registry::new(vec![&CARD, &OTHER7]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(stack_of(1, &["EX6-010", "T-OTHER7"]));
        g.turn = 0;
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing));
        g.turn = 1;
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing));
    }

    #[test]
    fn inherited_suppress_checked_security_only_under_ragnaloardmon_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &RAGNA, &OTHER7]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0]
            .battle
            .push(stack_of(1, &["EX6-010", "T-RAGNA"])); // under RagnaLoardmon
        g.players[0]
            .battle
            .push(stack_of(2, &["EX6-010", "T-OTHER7"])); // under a non-Ragna top
        crate::persistent_test_support::assert_security_suppressed(&g, &reg, 1, true);
        crate::persistent_test_support::assert_security_suppressed(&g, &reg, 2, false);
        let under_ragna = crate::collect_modifiers(&g, &reg, 1);
        let under_other = crate::collect_modifiers(&g, &reg, 2);
        assert!(under_ragna.contains(&Modifier::SuppressCheckedOptionSecurity));
        assert!(!under_other.contains(&Modifier::SuppressCheckedOptionSecurity));
        // Opponent's turn: [Your Turn]-scoped → not conferred.
        g.turn = 1;
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::SuppressCheckedOptionSecurity)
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
        g.players[0].hand = vec!["EX6-010".into()];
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
            c.players[0].hand.iter().any(|x| x == "EX6-010"),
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
