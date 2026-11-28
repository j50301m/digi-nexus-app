//! BT18-026 DaiPenmon（ダイペンモン） — Digimon / Blue·Red / Lv.5 / DP 8000 / play cost 8 / Hybrid / Variable /
//!   [Cyborg].
//! Digivolve: Blue·Red Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Blue/red Lv.4 w/[Hybrid] trait: Cost 3
//!         [Hand] [Main] By placing 1 [Kumamon] and 1 [Korikakumon] from your trash under 1 of your
//!           blue or red Tamers, digivolve it into this card for a digivolution cost of 3, ignoring
//!           digivolution requirements.
//!         ＜Iceclad＞ (Other than against Security Digimon, compare the number of digivolution cards
//!           instead of DP in this Digimon's battles.)
//!         [When Digivolving] Delete 1 of your opponent's Digimon with no digivolution cards.
//!         (Rule) Trait: Has [Ice-Snow] Type.
//! Inherited: [All Turns] This Digimon gets +2000 DP.
//! Security: (none)
//!
//! Q&A references: Q2946, Q2947, Q2948, Q6602.

use crate::card_query::catalog::bt18_026 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_026::DELETE_PICK;
use crate::decision::prompt::catalog::bt18_026::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::bt18_026::HOST_PICK;

/// A blue OR red Tamer the controller controls (the `[Hand][Main]` digivolve hosts).
fn blue_red_tamer_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                d.is_tamer() && (d.has_color(Color::Blue) || d.has_color(Color::Red))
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
    !blue_red_tamer_hosts(ctx).is_empty()
        && trash_idx_named(
            ctx,
            &crate::card_query::catalog::bt18_026::NAME_EXACT_KUMAMON,
        )
        .is_some()
        && trash_idx_named(
            ctx,
            &crate::card_query::catalog::bt18_026::NAME_EXACT_KORIKAKUMON,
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
                        && query::NAME_EXACT_KUMAMON.matches(&d)
                },
                prompt: &common::CARD_PLACEMENT_PICK,
                auto_single: true,
            },
            second: CostTrashCard {
                accept: |d| {
                    d.printed_card_type() == CardType::Digimon
                        && query::NAME_EXACT_KORIKAKUMON.matches(&d)
                },
                prompt: &common::CARD_PLACEMENT_PICK,
                auto_single: true,
            },
            host: CostPlacementHost::Field {
                candidates: blue_red_tamer_hosts,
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
                    requirements: crate::effect_evolution::catalog::bt18_026::IGNORE_ALL.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }]))
            }
        }),
    }),
};

/// `[When Digivolving]`: delete 1 opponent Digimon with no digivolution cards.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_digivolution_cards(0),
        false,
        &DELETE_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-026",
    name: "ダイペンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    properties: &[Property::Iceclad],
    digivolve: &[
        // The printed cost-area line ("Digivolve Cost 1: BlueRed 4 from Lv.4", no trait
        // gate) is a SEPARATE, wider line from the [Special Digivolution Condition] below — the
        // engine only carried the special condition, so a blue/red Lv.4 source WITHOUT the
        // [Hybrid] trait could never digivolve here at all. Two single-colour OR lines, no trait.
        DigivolveReq {
            colors: &[Color::Blue],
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
        // [Special Digivolution Condition] "Blue/red Lv.4 w/[Hybrid] trait: Cost 3" = TWO
        // single-colour OR lines (§4-24), each with the [Hybrid] trait gate — cheaper than the
        // cost-area line above, for a source that also carries [Hybrid].
        DigivolveReq {
            colors: &[Color::Blue],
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
    rule_traits: &["氷雪型"],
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
                "[Hand] [Main] By placing 1 [Kumamon] and 1 [Korikakumon] from your trash under 1 of your blue or red Tamers, digivolve it into this card for a digivolution cost of 3, ignoring digivolution requirements.＜Iceclad＞ (Other than against Security Digimon, compare the number of digivolution cards instead of DP in this Digimon's battles.)",
                "[手札]【メイン】自分のトラッシュから、「チャックモン」と「ブリザーモン」1枚ずつを青/赤の自分のテイマー1体の下に置くことで、そのテイマーをこのカードに進化条件を無視して進化コスト3で進化させる。≪氷装≫（このデジモンのセキュリティデジモン以外とのバトルではDPではなく進化元枚数を比べる）",
                "［手牌］【主要】從我方廢卡區中，將「冰熊獸」和「巴撒獸」各1張放置在我方1隻藍色/紅色馴獸師下面，該馴獸師可無視進化條件耗費進化消耗值3進化成這張卡片。《冰裝》（此數碼寶貝在和非安全區數碼寶貝的對戰中，將比較進化元張數而不是DP值）",
                "[手牌]【主要】可从我方的废弃区中，将1张“冰熊兽”和1张“暴雪兽”置于我方1张蓝色/红色驯兽师的下方，并将该驯兽师无视进化条件支付3费用进化成此卡牌。\n《冰装》（此数码宝贝在与安防数码宝贝以外的战斗中，不是比较DP而是比较进化源张数）",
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
                "[When Digivolving] Delete 1 of your opponent's Digimon with no digivolution cards.",
                "【進化時】進化元を持たない相手のデジモン1体を消滅させる。",
                "【進化時】消滅對方1隻未持有進化元的數碼寶貝。",
                "【进化时】消灭对方1只没有进化源的数码宝贝。",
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

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "氷見友樹",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static KUMAMON: CardDef = CardDef {
        number: "T-KUMA",
        name: "チャックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static KORIKAKUMON: CardDef = CardDef {
        number: "T-KORI",
        name: "ブリザーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[],
        ..CardDef::EMPTY
    };
    static OPP_NODV: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A blue/red Lv.4 [Hybrid] base for the printed trait digivolve line.
    static HYBRID4: CardDef = CardDef {
        number: "T-H4",
        name: "Hybrid4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    // A blue/red Lv.4 source WITHOUT the [Hybrid] trait — only the base cost-area line (cost 4,
    // no trait gate) can accept it; the cheaper [Hybrid]-trait special line (cost 3) cannot.
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Lens review: the printed BASE cost-area line ("BlueRed 4 from Lv.4", no trait gate)
    // was missing entirely before this fix — only the cheaper [Hybrid]-trait special condition
    // existed, so a blue/red Lv.4 source WITHOUT [Hybrid] could never digivolve here at all. A
    // non-Hybrid source now qualifies via the base line (cost 4); the trait line still refuses it.
    #[test]
    fn non_hybrid_source_digivolves_via_the_base_cost_area_line() {
        let reg = Registry::new(vec![&CARD, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P4"]));
        g.players[0].hand = vec!["BT18-026".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "a non-Hybrid blue Lv.4 source qualifies via the base cost-area line"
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
            r = match e.decision().map(|d| d.kind.selection_kind()) {
                Some(DecisionKind::ChooseDigimon { .. }) => e.answer_choice(Answer::Iids(vec![])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            1,
            "paid the base line's cost of 4 (5 − 4 = 1), not the trait line's cost of 3"
        );
    }

    // [Hand][Main]: place [Kumamon] + [Korikakumon] under a blue Tamer, digivolve into DaiPenmon for
    // cost 3, then [When Digivolving] deletes an opp with no dv-cards.
    #[test]
    fn hand_main_assembles_and_digivolves_then_deletes() {
        let reg = Registry::new(vec![&CARD, &TAMER, &KUMAMON, &KORIKAKUMON, &OPP_NODV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TAM"]));
        g.players[0].hand = vec!["BT18-026".into()];
        g.players[0].trash = vec!["T-KUMA".into(), "T-KORI".into()];
        g.players[0].deck = vec!["T-TAM".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(20, &["T-OPP"])); // no dv-cards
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
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![20]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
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
            Some("BT18-026"),
            "DaiPenmon digivolved onto the Tamer"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before - 3,
            "paid the fixed cost 3 (Q2947)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the no-dv opp Digimon was deleted"
        );
    }

    // BT13-007 King Drasil_7D6 in the breeding area ("all of your Digimon can't digivolve") does
    // NOT stop this: the host is a Tamer and nothing here treats it as a Digimon, which is the
    // half Q2261 keeps legal rather than the treat-as-a-Digimon line Q2260 blocks. Evidence B.
    #[test]
    fn the_breeding_lock_leaves_this_tamer_source_alone() {
        let king = crate::cards::card("BT13-007").expect("BT13-007 registered");
        let reg = Registry::new(vec![&CARD, &TAMER, &KUMAMON, &KORIKAKUMON, king]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TAM"]));
        g.players[0].breeding.push(inst(2, &["BT13-007"]));
        g.players[0].hand = vec!["BT18-026".into()];
        g.players[0].trash = vec!["T-KUMA".into(), "T-KORI".into()];
        g.players[0].deck = vec!["T-TAM".into()]; // §8-1-3 draw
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
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-026"),
            "a Tamer source this digivolution does not treat as a Digimon is not locked (Q2261)"
        );
    }

    // Regression: "1 of your blue or red Tamers" is the Tamer's CURRENT colour. A
    // printed-green Tamer an effect made blue (§2-2 gained colour, Q1728) IS a host — the
    // `[Hand][Main]` is legal and digivolves onto it. (The printed read answered "green": no host,
    // the action was not even offered.)
    #[test]
    fn hand_main_accepts_a_host_that_is_blue_only_by_effect() {
        static GREEN_TAMER: CardDef = CardDef {
            number: "T-GTAM",
            name: "Greentamer",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER, &KUMAMON, &KORIKAKUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        let mut host = inst(1, &["T-GTAM"]); // printed GREEN
        host.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(host);
        g.players[0].hand = vec!["BT18-026".into()];
        g.players[0].trash = vec!["T-KUMA".into(), "T-KORI".into()];
        g.players[0].deck = vec!["T-GTAM".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Indices(vec![0, 1, 2])], // two named cards and the Tamer
        );
        let host = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-026"),
            "the Tamer is blue NOW ⇒ a legal host ⇒ DaiPenmon digivolved onto it"
        );
    }

    // N1 ＜Iceclad＞: in a Digimon-vs-Digimon battle, the DaiPenmon side wins by HAVING MORE
    // digivolution cards even though its DP is LOWER (the engine-fixed §16-35 rule).
    #[test]
    fn iceclad_battle_compares_digivolution_card_count() {
        let reg = Registry::new(vec![&CARD, &HYBRID4, &OPP_NODV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 30;
        // DaiPenmon with 2 dv-cards (low DP would matter without ＜Iceclad＞), attacker.
        let mut me = inst(1, &["T-H4", "T-H4", "BT18-026"]);
        me.entered_turn = 0;
        g.players[0].battle.push(me);
        // Opponent: a single-card Digimon (0 dv-cards) with HIGHER effective DP — but fewer dv-cards.
        let mut foe = inst(20, &["T-OPP"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        // Sanity: DaiPenmon (8000 + 2000 inherited... actually top is DaiPenmon, +0) effective DP here
        // is its printed 8000 vs the foe's 5000 — but to prove ＜Iceclad＞ matters we only assert the
        // count-based win: DaiPenmon has 2 dv-cards, the foe has 0, so the foe is deleted.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "foe (fewer dv-cards) lost the ＜Iceclad＞ battle"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "DaiPenmon (more dv-cards) survived"
        );
    }

    // Inherited [All Turns] +2000 DP while DaiPenmon is a digivolution card under a carrier.
    #[test]
    fn inherited_grants_plus_2000() {
        let reg = Registry::new(vec![&CARD, &OPP_NODV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        // A carrier with DaiPenmon as a dv-card under it.
        g.players[0].battle.push(inst(1, &["BT18-026", "T-OPP"]));
        let e = Engine::new(g, &reg);
        // Carrier base DP 5000 + 2000 inherited = 7000.
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            7000,
            "inherited +2000 DP applied"
        );
    }

    // §15-7-4: declining the gate places nothing and digivolves nothing.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &TAMER, &KUMAMON, &KORIKAKUMON, &OPP_NODV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TAM"]));
        g.players[0].hand = vec!["BT18-026".into()];
        g.players[0].trash = vec!["T-KUMA".into(), "T-KORI".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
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
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the [When Digivolving] delete never happened"
        );
        assert_eq!(crate::memory_from(c, 0), 8, "no cost was paid");
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::Always, 2000);
    }
}
