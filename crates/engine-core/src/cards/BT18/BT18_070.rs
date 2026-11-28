//! BT18-070 RhinoKabuterimon（ライノカブテリモン） — Digimon / Black·Yellow / Lv.5 / DP 8000 / play cost 8 / Hybrid /
//!   Variable / [Insectoid].
//! Digivolve: Black·Yellow Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Black/yellow Lv.4 w/[Hybrid] trait: Cost 3
//!         [Hand] [Main] By placing 1 [Beetlemon] and 1 [MetalKabuterimon] from your trash under 1 of
//!           your black or yellow Tamers, digivolve it into this card for a digivolution cost of 3,
//!           ignoring digivolution requirements.
//!         ＜Collision＞ (When this Digimon attacks, if there's an unsuspended opponent Digimon, this
//!           Digimon attacks that Digimon.)
//!         [All Turns] [Once Per Turn] When attack targets change, this Digimon may unsuspend.
//! Inherited: [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.
//! Security: (none)
//! Q&A: Q3009 — a {Hand} effect activates from the hand only. Q3010 — the "by" placement is all-or-none
//!   (BOTH [Beetlemon] AND [MetalKabuterimon] must be placed). Q3011-3013/Q6646-6648 — spirit-from-Tamer
//!   semantics (the Tamer is NOT treated as a Digimon; bonus draw still happens; can't attack the turn
//!   the Tamer was played; a Tamer placed under is a digivolution card).

use crate::card_query::catalog::bt18_070 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_070::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::bt18_070::HOST_PICK;
use crate::decision::prompt::catalog::bt18_070::INH_DEBUFF_PICK;
use crate::decision::prompt::catalog::bt18_070::UNSUSPEND_GATE;

/// A black OR yellow Tamer the controller controls (the `[Hand][Main]` digivolve hosts).
fn black_yellow_tamer_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                d.is_tamer() && (d.has_color(Color::Black) || d.has_color(Color::Yellow))
            })
        })
        .map(|i| i.iid())
        .collect()
}

/// The first trash index whose card is a Digimon named exactly `name`.
fn trash_idx_named(ctx: &Ctx, name: &crate::NameRef) -> Option<usize> {
    ctx.game.trash(ctx.controller).iter().position(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| d.printed_card_type() == CardType::Digimon && name.matches(&d))
    })
}

fn can_activate(ctx: &Ctx) -> bool {
    !black_yellow_tamer_hosts(ctx).is_empty()
        && trash_idx_named(
            ctx,
            &crate::card_query::catalog::bt18_070::NAME_EXACT_BEETLEMON,
        )
        .is_some()
        && trash_idx_named(
            ctx,
            &crate::card_query::catalog::bt18_070::NAME_EXACT_METALKABUTERIMON,
        )
        .is_some()
}

static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.activating_hand_idx().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
            first: CostTrashCard {
                accept: |d| {
                    d.printed_card_type() == CardType::Digimon
                        && query::NAME_EXACT_BEETLEMON.matches(&d)
                },
                prompt: &common::CARD_PLACEMENT_PICK,
                auto_single: true,
            },
            second: CostTrashCard {
                accept: |d| {
                    d.printed_card_type() == CardType::Digimon
                        && query::NAME_EXACT_METALKABUTERIMON.matches(&d)
                },
                prompt: &common::CARD_PLACEMENT_PICK,
                auto_single: true,
            },
            host: CostPlacementHost::Field {
                candidates: black_yellow_tamer_hosts,
                prompt: &HOST_PICK,
                auto_single: true,
            },
            host_first: true,
            include_self: false,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: host,
                    hand_index,
                    payment: Payment::Specified(3),
                    requirements: crate::effect_evolution::catalog::bt18_070::IGNORE_ALL.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }]))
            }
        }),
    }),
};

/// `[All Turns][Once Per Turn]` `When::TargetSwitched`: on ANY attack-target switch, this Digimon MAY
/// unsuspend (a labeled yes/no gate).
fn on_target_switched(ctx: &ActivationCtx) -> RunResult {
    let Event::TargetSwitched { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

/// inherited `[When Attacking][OPT]`: 1 opponent Digimon gets -4000 DP for the turn.
fn inherited_debuff(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &INH_DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -4000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-070",
    name: "ライノカブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // The printed cost-area line ("Digivolve Cost 1: BlackYellow 4 from Lv.4", no
        // trait gate) is a SEPARATE, wider line from the [Special Digivolution Condition] below —
        // the engine only carried the special condition, so a black/yellow Lv.4 source WITHOUT
        // the [Hybrid] trait could never digivolve here at all. Two single-colour OR lines, no trait.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // "Black/yellow Lv.4 w/[Hybrid] trait: Cost 3" = TWO single-colour OR lines (§4-24 DC
        // OR-split) — cheaper than the cost-area line above, for a source that also carries
        // [Hybrid].
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            traits: &["ハイブリッド体"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            traits: &["ハイブリッド体"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID],
    attribute: Attribute::Variable,
    properties: &[Property::Collision],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-4000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When attack targets change, this Digimon may unsuspend.",
                "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］攻擊對象變更時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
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
                "[Hand] [Main] By placing 1 [Beetlemon] and 1 [MetalKabuterimon] from your trash under 1 of your black or yellow Tamers, digivolve it into this card for a digivolution cost of 3, ignoring digivolution requirements.＜Collision＞",
                "[手札]【メイン】自分のトラッシュから、「ブリッツモン」と「ボルグモン」1枚ずつを黒/黄の自分のテイマー1体の下に置くことで、そのテイマーをこのカードに進化条件を無視して進化コスト3で進化させる。≪衝突≫",
                "［手牌］【主要】從我方廢卡區中，將「電光獸」和「雷光獸」各1張放置在我方1隻黑色/黃色馴獸師下面，該馴獸師可無視進化條件耗費進化消耗值3進化成這張卡片。《衝突》",
                "[手牌]【主要】可从我方的废弃区中，将1张“电光兽”和1张“雷光兽”置于我方1张黑色/黄色驯兽师的下方，并将该驯兽师无视进化条件支付3费用进化成此卡牌。\n《冲突》",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(can_activate)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_target_switched(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "柴山純平",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BEETLEMON: CardDef = CardDef {
        number: "T-BEE",
        name: "ブリッツモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static METAL: CardDef = CardDef {
        number: "T-MK",
        name: "ボルグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[],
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
    // A black/yellow Lv.4 [Hybrid] base for the printed trait digivolve line.
    static HYBRID4: CardDef = CardDef {
        number: "T-H4",
        name: "Hybrid4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    // A black/yellow Lv.4 source WITHOUT the [Hybrid] trait — only the base cost-area line (cost 4,
    // no trait gate) can accept it; the cheaper [Hybrid]-trait special line (cost 3) cannot.
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_collision() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT18-070"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "printed ＜Collision＞"
        );
    }

    // [Hand][Main]: place [Beetlemon] + [MetalKabuterimon] under a yellow Tamer, digivolve into
    // RhinoKabuterimon for cost 3, ignoring reqs.
    #[test]
    fn hand_main_assembles_and_digivolves() {
        let reg = Registry::new(vec![&CARD, &TAMER, &BEETLEMON, &METAL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TAM"]));
        g.players[0].hand = vec!["BT18-070".into()];
        g.players[0].trash = vec!["T-BEE".into(), "T-MK".into()];
        g.players[0].deck = vec!["T-TAM".into()]; // §8-1-3 draw
        let before = crate::memory_from(&g, 0);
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
            r = {
                let answer =
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind);
                crate::cards::common::resume_with_placement_order(&mut e, answer)
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-070"),
            "RhinoKabuterimon digivolved onto the Tamer"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before - 3,
            "paid the fixed cost 3 (Q3010)"
        );
        // Both materials placed under (the stack is Tamer + Beetlemon + MetalKabuterimon + Rhino = 4).
        assert_eq!(
            host.stack().len(),
            4,
            "both [Beetlemon] and [MetalKabuterimon] were placed under (all-or-none)"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "both materials left the trash"
        );
    }

    // Regression: "1 of your black or yellow Tamers" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made black (§2-2 gained colour, Q1728) IS a host — the
    // `[Hand][Main]` is legal and digivolves onto it. (The printed read answered "blue": no host.)
    #[test]
    fn hand_main_accepts_a_host_that_is_black_only_by_effect() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BTAM",
            name: "Bluetamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &BEETLEMON, &METAL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        let mut host = inst(1, &["T-BTAM"]); // printed BLUE
        host.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Black),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(host);
        g.players[0].hand = vec!["BT18-070".into()];
        g.players[0].trash = vec!["T-BEE".into(), "T-MK".into()];
        g.players[0].deck = vec!["T-BTAM".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Indices(vec![0, 1, 2])], // named materials and Tamer host
        );
        let host = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-070"),
            "the Tamer is black NOW ⇒ a legal host ⇒ RhinoKabuterimon digivolved onto it"
        );
    }

    // effect[1] [All Turns][OPT] (When::TargetSwitched): a Blocker redirects the attack → the
    // suspended RhinoKabuterimon (the observer) may unsuspend.
    #[test]
    fn target_switch_unsuspends() {
        static FRIEND_ATK: CardDef = CardDef {
            number: "T-FA",
            name: "Friendmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        static BLOCKER: CardDef = CardDef {
            number: "T-BLK",
            name: "Blockmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FRIEND_ATK, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 30;
        let mut observer = inst(1, &["BT18-070"]);
        observer.suspended = true;
        g.players[0].battle.push(observer);
        g.players[0].battle.push(inst(2, &["T-FA"])); // the friendly attacker
        g.players[1].battle.push(inst(10, &["T-BLK"])); // the blocker
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut r = e.answer_choice(Answer::Iids(vec![10])); // p1 blocks → target switch
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the unsuspend
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "RhinoKabuterimon unsuspended on the target switch"
        );
    }

    // Lens review: the printed BASE cost-area line ("BlackYellow 4 from Lv.4", no trait
    // gate) was missing entirely before this fix — only the cheaper [Hybrid]-trait special
    // condition existed, so a black/yellow Lv.4 source WITHOUT [Hybrid] could never digivolve here
    // at all. A non-Hybrid source now qualifies via the base line (cost 4).
    #[test]
    fn non_hybrid_source_digivolves_via_the_base_cost_area_line() {
        let reg = Registry::new(vec![&CARD, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P4"]));
        g.players[0].hand = vec!["BT18-070".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "a non-Hybrid black Lv.4 source qualifies via the base cost-area line"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "paid the base line's cost of 4 (5 − 4 = 1), not the trait line's cost of 3"
        );
    }

    // printed trait digivolve line: RhinoKabuterimon digivolves from a black/yellow Lv.4 [Hybrid].
    #[test]
    fn printed_hybrid_trait_line() {
        let reg = Registry::new(vec![&CARD, &HYBRID4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-H4"]));
        g.players[0].hand = vec!["BT18-070".into()];
        g.players[0].deck = vec!["T-H4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // HYBRID4 (Black Lv.4 [Hybrid]) now ALSO satisfies the base cost-area line
            // (cost 4, no trait) added alongside the printed trait line (cost 3) — pick the
            // cheaper (index 0 of the sorted-distinct costs [3, 4]) to keep this test's "cost 3
            // paid" assertion.
            r = match e.decision().map(|d| &d.kind) {
                Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-070"),
            "digivolved via the printed [Hybrid] trait line"
        );
        assert_eq!(c.memory, 2, "printed trait line cost 3 paid (5 → 2)");
    }

    // inherited [When Attacking][OPT]: -4000 DP to an opponent Digimon for the turn.
    #[test]
    fn inherited_debuffs_opponent_on_attack() {
        // METAL (T-MK) is the attacker's TOP — it must be in the registry or the top can't resolve
        // (an unresolved top = not a field Digimon = can't attack).
        let reg = Registry::new(vec![&CARD, &METAL, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        // A carrier (top) over RhinoKabuterimon's inherited box.
        let mut attacker = inst(1, &["BT18-070", "T-MK"]); // top T-MK; Rhino is buried → inherited live
        attacker.entered_turn = 0;
        g.players[0].battle.push(attacker);
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[1].battle[0].suspended = true;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut saw = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    saw = true;
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw, "the inherited -4000 pick was offered on attack");
        // The opponent (5000 - 4000 = 1000) loses the battle to the 7000-DP attacker → deleted.
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the -4000'd opponent was deleted in battle"
        );
    }

    // §15-7-4: declining the gate places nothing, digivolves nothing, and leaves the box offered.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &TAMER, &BEETLEMON, &METAL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TAM"]));
        g.players[0].hand = vec!["BT18-070".into()];
        g.players[0].trash = vec!["T-BEE".into(), "T-MK".into()];
        let before = crate::memory_from(&g, 0);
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
        assert_eq!(
            c.players[0].trash.len(),
            2,
            "both cost cards stayed in the trash"
        );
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
            c.players[0].hand.iter().any(|x| x == "BT18-070"),
            "the card stayed in hand"
        );
        assert_eq!(crate::memory_from(c, 0), before, "no cost was paid");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(
                    a,
                    Action::ActivateHandMain {
                        player: 0,
                        hand_idx: 0
                    }
                )),
            "the [Hand][Main] is still offered"
        );
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_bt11_010::CARD.dp, CardNumber::new(5000));
        assert!(
            crate::cards::card_bt11_010::CARD
                .properties
                .contains(&Property::Raid)
        );
        assert_eq!(CARD.level, CardNumber::new(5));
        assert_eq!(CARD.dp, CardNumber::new(8000));
        // Real Raid attackers lose in battle; no synthetic attack permission or state change is installed.
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 1;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = -3;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["BT18-070"], suspended));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST1-11"], false));
            game.players[0].security = vec![SecCard::down("ST1-11".into())];
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["BT11-010"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(10, &["BT11-010"], false));
            let mut engine = Engine::new(game, &registry);
            for (index, attacker) in [9, 10].into_iter().enumerate() {
                let target = crate::AttackTargetData::Player;
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack { attacker, target }),
                );
                let mut gates = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real Raid pause").clone();
                    let answer = if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        gates += 1;
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(decision.prompt.source.as_deref(), Some("BT18-070"));
                        assert_eq!(decision.prompt.inherited_from.as_deref(), None);
                        assert!(matches!(
                            decision.kind.selection_kind(),
                            DecisionKind::YesNo | DecisionKind::Confirm
                        ));
                        Answer::Bool(index != 0 || accept_first)
                    } else {
                        match decision.kind.selection_kind() {
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }
                            DecisionKind::ChooseDigimon { options, .. } => {
                                assert_eq!(decision.chooser, 1);
                                assert_eq!(options, &[2]);
                                Answer::Iids(vec![2])
                            }
                            other => panic!("unexpected formal Raid choice: {other:?}"),
                        }
                    };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(
                    gates,
                    if index == 0 || !accept_first { 1 } else { 0 },
                    "declining preserves the OPT; accepting spends it even when already active"
                );
                assert_eq!(engine.game().turn, 1);
                assert!(
                    !engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == attacker)
                );
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("BT18-070"));
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 2 && !instance.suspended)
                );
                assert_eq!(
                    engine.game().players[0].security.len(),
                    1,
                    "Raid or the declared Digimon battle prevents a security check"
                );
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed attack before idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }
}
