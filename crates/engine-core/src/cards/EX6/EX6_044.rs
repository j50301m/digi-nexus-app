//! EX6-044 BryweLudramon.
//! digimon; black; play cost 12; level 6; DP 12000.
//! Traits: Armor, Legend-Arms.
//! Form: Mega. Attribute: Data.
//! Digivolve:
//! black Lv.5: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Legend-Arms] trait: Cost 4
//! {Hand} [Main] By paying 3 cost and placing this card as 1 of your [Legend-Arms] trait or 1 of your level 6 Digimon's bottom digivolution card, ＜De-Digivolve 1＞ all of your opponent's Digimon with as much or less DP as that Digimon.＜Blocker＞ ＜Reboot＞[When Digivolving] Until the end of your opponent's turn, 1 of your Digimon isn't affected by the effects of your opponent's Digimon.
//! Inherited:
//! ＜Blocker＞[Opponent's Turn] While this Digimon is [RagnaLoardmon], this Digimon can't leave the battle area other than by your effects or deletion.
//! Security:
//! None.

use crate::card_query::catalog::ex6_044 as query;
use crate::cards::prelude::*;

/// Host eligibility: "1 of your [Legend-Arms] trait or 1 of your level 6 Digimon".
fn host_ok(def: &impl CardTraits) -> bool {
    legend_arms(def, &crate::card_query::catalog::ex6_044::TRAIT_EXACT_1) || def.is_level(6)
}

/// Q3770: single activation condition — offer only with an eligible host in play.
fn has_host(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| host_ok(&d)))
}

use crate::decision::prompt::catalog::ex6_044::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::ex6_044::IMMUNE_PICK;
use crate::decision::prompt::catalog::ex6_044::PLACE_HOST_PROMPT;

static HAND_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&HAND_MAIN_GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::pay_memory(3),
        CostStep::place_hand(
            |ctx| {
                ctx.all_digimons(Filter::your_digimon())
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| host_ok(&d))
                    })
                    .collect()
            },
            &PLACE_HOST_PROMPT,
            false,
            true,
        ),
    )),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(1)) else {
            return Ok(Outcome::Nothing);
        };
        {
            // "as much or less DP as that Digimon" — read on the post-cost board, after the card the
            // cost placed is under it (§15-8-3-7; the Q4085/Q4112 family).
            let cap = ctx.dp(&host);
            // ＜De-Digivolve 1＞ ALL opponent Digimon with effective DP ≤ cap (no pick — "all").
            Ok(ops_or_nothing(
                Simultaneous::DeDigivolve {
                    targets: ctx.all_digimons(Filter::opponent_digimon().max_dp(cap)),
                    max: 1,
                }
                .into_ops(),
            ))
        }
    }),
});

/// `[When Digivolving]`: pick 1 of your Digimon → it isn't affected by opponent Digimon effects until
/// the opponent's turn ends.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &IMMUNE_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![target],
        immunity: Immunity::OpponentDigimonEffects,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-044",
    name: "ブリウエルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[Legend-Arms] trait: Cost 4.
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["Legend-Arms"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ARMOR, crate::TypeTrait::LEGEND_ARMS],
    properties: &[Property::Blocker, Property::Reboot],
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
                "[When Digivolving] Until the end of your opponent's turn, 1 of your Digimon isn't affected by the effects of your opponent's Digimon.",
                "【進化時】相手のターン終了まで、自分のデジモン1体は相手のデジモンの効果を受けない。",
                "【進化時】在對方回合結束前，我方1隻數碼寶貝不受對方數碼寶貝的效果影響。",
                "【进化时】直到对方的回合结束为止，我方1只数码宝贝不受到对方数码宝贝的效果影响。",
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
                "{Hand} [Main] By paying 3 cost and placing this card as 1 of your [Legend-Arms] trait or 1 of your level 6 Digimon's bottom digivolution card, ＜De-Digivolve 1＞ all of your opponent's Digimon with as much or less DP as that Digimon.＜Blocker＞ ＜Reboot＞",
                "［手札］【メイン】3コスト支払い、このカードを特徴に「Legend-Arms」を持つかLv.6の自分のデジモン1体の進化元の下に置くことで、そのデジモンのDP以下の相手のデジモン全てを≪退化1≫。≪ブロッカー≫≪再起動≫",
                "［手牌］【主要】耗費3消耗值，將這張卡片放置在我方1隻擁有「Legend-Arms」特徵或Lv.6的數碼寶貝的進化元下面，將對方DP值低於等於該數碼寶貝的數碼寶貝全數《退化1》。《格擋》《再起動》",
                "[手牌]【主要】可支付3费用，然后将此卡牌置于我方1只拥有“Legend-Arms”特征或Lv.6的数码宝贝的进化源最下方，并将对方所有DP不高于该数码宝贝DP的数码宝贝《退化1》。\n《阻挡者》《重启》",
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
        // Inherited ＜Blocker＞ (all turns).
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Blocker)],
            },
        },
        // Inherited [Opponent's Turn]: while the carrier's top is [RagnaLoardmon], it can't leave the
        // battle area other than by your effects or deletion → block OPPONENT return/security-move
        // effects (deletion + your effects remain open).
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: |pctx| {
                    pctx.this_card()
                        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
                },
                grants: &[Modifier::Immune(Immunity::ReturnByOpponentEffects)],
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
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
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
    // Opponent Digimon: one at 10000 DP (De-Dig'd ≤ host 14000) with an under-card, one at 15000 (safe).
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OSM",
        name: "OppSmall",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OBG",
        name: "OppBig",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RAGNA: CardDef = CardDef {
        number: "T-RAGNA",
        name: "ラグナロードモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static OTHER7: CardDef = CardDef {
        number: "T-OTHER7",
        name: "Other7",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // {Hand}[Main] not offered without an eligible [Legend-Arms]/Lv.6 host (Q3770).
    #[test]
    fn hand_main_only_legal_with_eligible_host() {
        let reg = Registry::new(vec![&CARD, &LV5_PLAIN, &LA_HOST, &LV6_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-LV5"])); // Lv.5 plain, not a host
        g.players[0].hand = vec!["EX6-044".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "no [Legend-Arms]/Lv.6 host ⇒ {{Hand}}[Main] not offered (Q3770)"
        );
        g.players[0].battle.push(inst(2, &["T-LAHOST"]));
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

    // {Hand}[Main]: place self under a host (pay 3) → ＜De-Digivolve 1＞ ALL opponent Digimon with DP
    // ≤ the host's DP. The 10000 Digimon loses its top dv card; the 15000 Digimon is untouched.
    #[test]
    fn hand_main_dedigivolves_all_opponents_at_or_below_host_dp() {
        let reg = Registry::new(vec![&CARD, &LA_HOST, &OPP_SMALL, &OPP_BIG, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(10, &["T-LAHOST"])); // host, DP 14000
        g.players[0].hand = vec!["EX6-044".into()];
        g.players[1].battle.push(inst(20, &["T-UND", "T-OSM"])); // DP 10000, has a dv card
        g.players[1].battle.push(inst(21, &["T-UND", "T-OBG"])); // DP 15000, safe
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // activation gate
                _ => e.answer_choice(Answer::Iids(vec![10])), // host pick
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 5, "paid 3 memory");
        let small = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("small alive");
        assert_eq!(
            small.stack().len(),
            1,
            "10000 DP Digimon ＜De-Digivolve 1＞'d (dv card trashed)"
        );
        let big = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 21)
            .expect("big alive");
        assert_eq!(
            big.stack().len(),
            2,
            "15000 DP Digimon untouched (> host DP)"
        );
    }

    // A black Lv.5 source the printed line accepts (for the digivolve-into-BryweLudramon test).
    static SRC5B: CardDef = CardDef {
        number: "T-LV5B",
        name: "Lv5black",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: 1 of your Digimon gains OpponentDigimonEffects immunity until opp turn end.
    #[test]
    fn when_digivolving_grants_opponent_digimon_immunity() {
        let reg = Registry::new(vec![&CARD, &SRC5B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        // A black Lv.5 source on field to digivolve into BryweLudramon (fires [When Digivolving]).
        g.players[0].battle.push(inst(1, &["T-LV5B"]));
        g.players[0].hand = vec!["EX6-044".into()];
        g.players[0].deck = vec!["T-LV5B".into(); 3];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ブリウエルドラモン");
        assert!(
            me.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::OpponentDigimonEffects))),
            "the chosen Digimon gained OpponentDigimonEffects immunity"
        );
    }

    // Inherited ＜Blocker＞ (all turns).
    #[test]
    fn inherited_blocker() {
        let reg = Registry::new(vec![&CARD, &OTHER7]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-044", "T-OTHER7"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.contains(&Modifier::Keyword(Property::Blocker)),
            "inherited Blocker"
        );
    }

    // Inherited [Opponent's Turn]: only while [RagnaLoardmon] does the return-by-opponent immunity apply.
    #[test]
    fn inherited_return_immunity_only_under_ragnaloardmon_on_opp_turn() {
        let reg = Registry::new(vec![&CARD, &RAGNA, &OTHER7]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn (for p0)
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-044", "T-RAGNA"])); // under RagnaLoardmon
        g.players[0].battle.push(inst(2, &["EX6-044", "T-OTHER7"])); // under a non-Ragna top
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 1, true, true);
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 2, true, false);
        let under_ragna = crate::collect_modifiers(&g, &reg, 1);
        let under_other = crate::collect_modifiers(&g, &reg, 2);
        assert!(under_ragna.contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)));
        assert!(!under_other.contains(&Modifier::Immune(Immunity::ReturnByOpponentEffects)));
    }

    // §15-7-4: declining the gate pays no memory and leaves this card in hand.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &LA_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(10, &["T-LAHOST"]));
        g.players[0].hand = vec!["EX6-044".into()];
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
        assert_eq!(c.memory, 8, "no cost was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX6-044"),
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
