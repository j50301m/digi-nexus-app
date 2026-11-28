//! BT18-053 JetSilphymon（ジェットシルフィーモン） — Digimon / Green·Red / Lv.5 / DP 8000 / play cost 8 / Hybrid / Variable /
//!   [Cyborg].
//! Digivolve: Green·Red Lv.4: Cost 4.
//! [Effect] [Special Digivolution Condition] [Digivolve] Green/red Lv.4 w/[Hybrid] trait: Cost 3
//!   [Hand] [Main] By placing 1 [Kazemon] and 1 [Zephyrmon] from your trash under 1 of your green or
//!     red Tamers, digivolve it into this card for a digivolution cost of 3, ignoring digivolution
//!     requirements.
//!   ＜Raid＞
//!   [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. It can't unsuspend until the
//!     end of their turn.
//! [Inherited] [All Turns] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A: Q2983 {Hand} effects only activate from the hand. Q2984 — the "by placing 1 [Kazemon] AND 1
//!   [Zephyrmon]" cost is ALL-OR-NONE (you can't place just one). Q2985-2987/Q6630-6632 — spirit-from-
//!   Tamer semantics (the Tamer digivolves as-is, not treated as a Digimon; bonus draw still happens;
//!   can't attack the turn the Tamer was played; a Tamer under a Digimon is a digivolution card whose
//!   INHERITED — not security — effects the Digimon gains).

use crate::card_query::catalog::bt18_053 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_053::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::bt18_053::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt18_053::TAMER_PICK;

/// A green or red Tamer (the `[Hand][Main]` host predicate).
fn green_or_red_tamer(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && (d.has_color(Color::Green) || d.has_color(Color::Red))
}

fn is_digimon_or_tamer(d: &FieldCard<'_>) -> bool {
    d.is_digimon() || d.is_tamer()
}

/// The controller's field instances whose TOP card is a green or red Tamer (the `[Hand][Main]` hosts).
/// Built by iterating the battle area directly — `Filter`/`all_digimons` gates on `is_field_digimon`,
/// so a Tamer-top instance never appears there.
fn green_red_tamer_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| green_or_red_tamer(&d))
        })
        .map(|i| i.iid())
        .collect()
}

/// The first trash index of a card named exactly `name` for `player`, or `None`.
fn trash_index_of(ctx: &Ctx, player: Pid, name: &crate::NameRef) -> Option<usize> {
    ctx.game
        .trash(player)
        .iter()
        .position(|c| ctx.registry.get(c).is_some_and(|d| name.matches(&d)))
}

/// `[Hand][Main]` legality: a [Kazemon] AND a [Zephyrmon] in trash (Q2984 all-or-none) AND a green or
/// red Tamer in play.
fn hand_main_condition(ctx: &Ctx) -> bool {
    let p = ctx.controller;
    let Some(ki) = trash_index_of(
        ctx,
        p,
        &crate::card_query::catalog::bt18_053::NAME_EXACT_KAZEMON,
    ) else {
        return false;
    };
    let Some(zi) = trash_index_of(ctx, p, &crate::card_query::catalog::bt18_053::NAME_EXACT_2)
    else {
        return false;
    };
    // The two cost cards must be DISTINCT trash entries.
    if ki == zi {
        return false;
    }
    !green_red_tamer_hosts(ctx).is_empty()
}

static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.activating_hand_idx().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
            first: CostTrashCard {
                accept: |d| query::NAME_EXACT_KAZEMON.matches(&d),
                prompt: &common::CARD_PLACEMENT_PICK,
                auto_single: true,
            },
            second: CostTrashCard {
                accept: |d| query::NAME_EXACT_2.matches(&d),
                prompt: &common::CARD_PLACEMENT_PICK,
                auto_single: true,
            },
            host: CostPlacementHost::Field {
                candidates: green_red_tamer_hosts,
                prompt: &TAMER_PICK,
                auto_single: false,
            },
            host_first: true,
            include_self: false,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(tamer_iid) = input.paid().and_then(|paid| paid.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::Sequence(vec![
                    // "digivolve it [the Tamer] into this card for a digivolution cost of 3, ignoring requirements."
                    Op::EffectDigivolveFromHand {
                        controller: ctx.controller,
                        target: tamer_iid,
                        hand_index,
                        payment: Payment::Specified(3),
                        requirements: crate::effect_evolution::catalog::bt18_053::IGNORE_ALL.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                ]))
            }
        }),
    }),
};

/// `[When Digivolving]`: suspend 1 opponent Digimon OR Tamer, then lock it from unsuspending until the
/// end of their turn.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let cands: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| is_digimon_or_tamer(&d))
        })
        .map(|i| i.iid())
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Suspend {
            iid: target.clone(),
        },
        Op::Restrict {
            iid: target,
            restriction: Restriction::Unsuspend,
            duration: dur,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-053",
    name: "ジェットシルフィーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // Printed Green·Red Lv.4 cost-4 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "Green/red Lv.4 w/[Hybrid]: Cost 3" = TWO OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            traits: &["ハイブリッド体"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            traits: &["ハイブリッド体"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    properties: &[Property::Raid],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Main]",
                "[手札]【メイン】",
                "［手牌］【主要】",
                "[手牌]【主要】",
            )),
            text: PromptText::new(
                "[Hand] [Main] By placing 1 [Kazemon] and 1 [Zephyrmon] from your trash under 1 of your green or red Tamers, digivolve it into this card for a digivolution cost of 3, ignoring digivolution requirements.＜Raid＞",
                "[手札]【メイン】自分のトラッシュから、「フェアリモン」と「シューツモン」1枚ずつを緑/赤の自分のテイマー1体の下に置くことで、そのテイマーをこのカードに進化条件を無視して進化コスト3で進化させる。≪突進≫",
                "［手牌］【主要】從我方廢卡區中，將「仙女獸」和「和風獸」各1張放置在我方1隻綠色/紅色馴獸師下面，該馴獸師可無視進化條件耗費進化消耗值3進化成這張卡片。《突進》",
                "[手牌]【主要】可从我方的废弃区中，将1张“仙女兽”和1张“和风兽”置于我方1张绿色/红色驯兽师的下方，并将该驯兽师无视进化条件支付3费用进化成此卡牌。\n《突进》",
            ),
        },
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
                "[When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. It can't unsuspend until the end of their turn.",
                "【進化時】相手のデジモン/テイマー1体をレストさせる。相手のターン終了まで、そのデジモン/テイマーはアクティブにならない。",
                "【進化時】使對方1隻數碼寶貝/馴獸師休息。在對方回合結束前，該數碼寶貝/馴獸師無法為活動狀態。",
                "【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。直到对方的回合结束为止，该数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(hand_main_condition)),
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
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

    static KAZEMON: CardDef = CardDef {
        number: "T-KZ",
        name: "フェアリモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        ..CardDef::EMPTY
    };
    static ZEPHYRMON: CardDef = CardDef {
        number: "T-ZP",
        name: "シューツモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        form: Form::Hybrid,
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "織本泉",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Hand][Main]: place Kazemon+Zephyrmon from trash under the Tamer, digivolve the Tamer into
    // JetSilphymon (cost 3), then suspend + lock an opponent.
    #[test]
    fn hand_main_digivolves_tamer_into_jetsilphymon() {
        let reg = Registry::new(vec![&CARD, &KAZEMON, &ZEPHYRMON, &TAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT18-053".into()];
        g.players[0].trash = vec!["T-KZ".into(), "T-ZP".into()];
        g.players[0].battle.push(inst(1, &["T-TAM"])); // a green Tamer
        g.players[0].deck = vec!["T-OPP".into(); 3]; // §8-1-3 draw source
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1])) // the Tamer host
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    ) // the suspend target
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseMaterials {
                    constraints,
                    locations,
                    min,
                    ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .expect("selected Tamer or Digimon host");
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[host], min)
                            .expect("named pair and selected host"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Tamer instance");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-053"),
            "JetSilphymon digivolved onto the Tamer"
        );
        assert!(
            host.stack().contains(&"T-KZ".to_string())
                && host.stack().contains(&"T-ZP".to_string()),
            "Kazemon+Zephyrmon are under it"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "the opponent was suspended"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the suspended opponent can't unsuspend until end of their turn"
        );
    }

    // Regression: "1 of your green or red Tamers" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made green (§2-2 gained colour, Q1728) IS a host — the
    // `[Hand][Main]` is legal and digivolves onto it. (The printed read answered "blue": no host.)
    #[test]
    fn hand_main_accepts_a_host_that_is_green_only_by_effect() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BTAM",
            name: "Bluetamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KAZEMON, &ZEPHYRMON, &BLUE_TAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT18-053".into()];
        g.players[0].trash = vec!["T-KZ".into(), "T-ZP".into()];
        let mut host = inst(1, &["T-BTAM"]); // printed BLUE
        host.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(host);
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            },
            &[
                Answer::Indices(vec![0, 1, 2]), // named materials and Tamer host
            ],
        );
        let host = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Tamer instance");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-053"),
            "the Tamer is green NOW ⇒ a legal host ⇒ JetSilphymon digivolved onto it"
        );
    }

    // [Hand][Main] is illegal without BOTH a [Kazemon] and a [Zephyrmon] in trash (Q2984 all-or-none).
    #[test]
    fn hand_main_illegal_with_only_one_cost_card() {
        let reg = Registry::new(vec![&CARD, &KAZEMON, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT18-053".into()];
        g.players[0].trash = vec!["T-KZ".into()]; // only Kazemon, no Zephyrmon
        g.players[0].battle.push(inst(1, &["T-TAM"]));
        let legal = crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::ActivateHandMain { hand_idx: 0, .. }));
        assert!(
            !legal,
            "the [Hand][Main] is not legal without both cost cards"
        );
    }

    // Inherited [All Turns] +2000 DP.
    #[test]
    fn inherited_grants_plus_2000() {
        let reg = Registry::new(vec![&CARD, &KAZEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        // Kazemon (4000) with JetSilphymon under it → +2000 → 6000.
        g.players[0].battle.push(inst(1, &["BT18-053", "T-KZ"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000, "inherited +2000 DP");
    }

    // §15-7-4: declining the gate places nothing and digivolves nothing.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &KAZEMON, &ZEPHYRMON, &TAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT18-053".into()];
        g.players[0].trash = vec!["T-KZ".into(), "T-ZP".into()];
        g.players[0].battle.push(inst(1, &["T-TAM"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 2, "the cost pair stayed in trash");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "nothing was placed under the Tamer"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && i.suspended),
            "the [When Digivolving] suspend never happened"
        );
        assert_eq!(c.memory, 6, "no cost was paid");
    }
}
