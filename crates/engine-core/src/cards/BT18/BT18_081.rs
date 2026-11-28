//! BT18-081 Rhihimon（ライヒモン） — Digimon / Purple·Yellow / Lv.5 / DP 8000 / play cost 8 / Hybrid / Variable /
//!   [Warrior].
//! Digivolve: Purple·Yellow Lv.4: Cost 4. (Also the [Special Digivolution Condition] line below.)
//! Effect: [Special Digivolution Condition] [Digivolve] Purple/yellow Lv.4 w/[Hybrid] trait: Cost 3
//!         [Hand] [Main] By placing 1 [Loweemon] and 1 [KaiserLeomon] from your trash under 1 of your
//!           purple or yellow Tamers, digivolve it into this card for a digivolution cost of 3, ignoring
//!           digivolution requirements.
//!         ＜Jamming＞
//!         [When Digivolving] You may play 1 Tamer card with inherited effects from your trash without
//!           paying the cost.
//! Inherited: [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.
//! Security: (none)
//! Q&A: Q3038 — {Hand} = the effect triggers/activates only while the card is in your hand. Q3039 — the
//!      "by" cost is all-or-none: you must place BOTH a [Loweemon] AND a [KaiserLeomon] (not just one).
//!      Q3040-3042/Q6662-6664 — spirit-from-Tamer semantics.
//!
//! - digivolve: printed "Purple·Yellow Lv.4: Cost 4" = TWO single-colour OR lines (§4-24 DC OR-split).
//!   PLUS the [Special Digivolution Condition] "Purple/yellow Lv.4 w/[Hybrid] trait: Cost 3" = TWO more
//!   single-colour OR lines, each with `traits: &["ハイブリッド体"]`, cost 3.
//!
//! - printed ＜Jamming＞ icon (`properties`).
//!
//! References: §15-7.

use crate::card_query::catalog::bt18_081 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_081::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt18_081::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::bt18_081::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt18_081::TAMER_PICK;

/// A purple or yellow Tamer (the `[Hand][Main]` host predicate).
fn purple_or_yellow_tamer(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && (d.has_color(Color::Purple) || d.has_color(Color::Yellow))
}

/// "a Tamer card with inherited effects" (Q2717 idiom): a Tamer with an "Inherited Effect" box.
fn tamer_with_inherited(d: LiveCard<'_>) -> bool {
    d.is_tamer_card() && d.has_inherited_box()
}

/// The controller's field instances whose TOP card is a purple/yellow Tamer (the `[Hand][Main]` hosts).
fn pyr_tamer_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| purple_or_yellow_tamer(&d))
        })
        .map(|i| i.iid())
        .collect()
}

/// The first trash index of a card named exactly `name` for the controller, EXCLUDING `skip`.
fn trash_index_of(ctx: &Ctx, name: &crate::NameRef, skip: Option<usize>) -> Option<usize> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .position(|(i, c)| Some(i) != skip && ctx.registry.get(c).is_some_and(|d| name.matches(&d)))
}

fn hand_main_condition(ctx: &Ctx) -> bool {
    let Some(li) = trash_index_of(
        ctx,
        &crate::card_query::catalog::bt18_081::NAME_EXACT_LOWEEMON,
        None,
    ) else {
        return false;
    };
    // A [KaiserLeomon] in a DISTINCT trash entry (Q3039: must place BOTH).
    if trash_index_of(
        ctx,
        &crate::card_query::catalog::bt18_081::NAME_EXACT_KAISERLEOMON,
        Some(li),
    )
    .is_none()
    {
        return false;
    }
    !pyr_tamer_hosts(ctx).is_empty()
}

static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.activating_hand_idx().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
            first: CostTrashCard {
                accept: |d| query::NAME_EXACT_LOWEEMON.matches(&d),
                prompt: &common::CARD_PLACEMENT_PICK,
                auto_single: true,
            },
            second: CostTrashCard {
                accept: |d| query::NAME_EXACT_KAISERLEOMON.matches(&d),
                prompt: &common::CARD_PLACEMENT_PICK,
                auto_single: true,
            },
            host: CostPlacementHost::Field {
                candidates: pyr_tamer_hosts,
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
                    // "digivolve it [the Tamer] into this card for cost 3, ignoring requirements."
                    Op::EffectDigivolveFromHand {
                        controller: ctx.controller,
                        target: tamer_iid,
                        hand_index,
                        payment: Payment::Specified(3),
                        requirements: crate::effect_evolution::catalog::bt18_081::IGNORE_ALL.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                ]))
            }
        }),
    }),
};

/// `[When Digivolving]`: optionally play 1 Tamer-with-inherited from trash for free (＜Jamming＞ rider).
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], tamer_with_inherited, &PLAY_TAMER_GATE)
}

/// Inherited `[When Attacking][OPT]`: 1 opponent Digimon gets -4000 DP for the turn.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *iid != me {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: -4000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-081",
    name: "ライヒモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // Printed Purple·Yellow Lv.4 cost-4 = TWO single-colour OR lines (§4-24 DC OR-split).
        DigivolveReq {
            colors: &[Color::Purple],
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
        // [Special Digivolution Condition] "Purple/yellow Lv.4 w/[Hybrid]: Cost 3" = TWO OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::WARRIOR],
    attribute: Attribute::Variable,
    properties: &[Property::Jamming],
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
                "[Hand] [Main] By placing 1 [Loweemon] and 1 [KaiserLeomon] from your trash under 1 of your purple or yellow Tamers, digivolve it into this card for a digivolution cost of 3, ignoring digivolution requirements.＜Jamming＞",
                "[手札]【メイン】自分のトラッシュから、「レーベモン」と「カイザーレオモン」1枚ずつを紫/黄の自分のテイマー1体の下に置くことで、そのテイマーをこのカードに進化条件を無視して進化コスト3で進化させる。≪ジャミング≫",
                "［手牌］【主要】從我方廢卡區中，將「黑獅獸」和「凱撒獅子獸」各1張放置在我方1隻紫色/黃色馴獸師下面，該馴獸師可無視進化條件耗費進化消耗值3進化成這張卡片。《干擾》",
                "[手牌]【主要】可从我方的废弃区中，将1张“黑狮兽”和1张“恺撒狮子兽”置于我方1张紫色/黄色驯兽师的下方，并将该驯兽师无视进化条件支付3费用进化成此卡牌。\n《干扰》",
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
                "[When Digivolving] You may play 1 Tamer card with inherited effects from your trash without paying the cost.",
                "【進化時】自分のトラッシュから、進化元効果を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方廢卡區中，1張持有進化元效果的馴獸師卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的废弃区中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。",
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LOWEEMON: CardDef = CardDef {
        number: "T-LOW",
        name: "レーベモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        ..CardDef::EMPTY
    };
    static KAISERLEOMON: CardDef = CardDef {
        number: "T-KL",
        name: "カイザーレオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::Hybrid,
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[],
        ..CardDef::EMPTY
    };
    static PURPLE_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "木村輝一",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Tamer-with-inherited (＜Jamming＞ play target).
    static INH_TAMER: CardDef = CardDef {
        number: "T-IT",
        name: "Inhtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_colour_digivolve_is_or_not_and() {
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.colors.len() <= 1)
        );
        assert!(CARD.properties.contains(&Property::Jamming));
        // 4 colour lines total (2 printed cost-4 + 2 [Hybrid] cost-3).
        assert_eq!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .count(),
            4
        );
    }

    // [Hand][Main]: place [Loweemon] + [KaiserLeomon] under a purple Tamer, digivolve it into Rhihimon.
    #[test]
    fn hand_main_places_pair_and_digivolves_tamer() {
        let reg = Registry::new(vec![
            &CARD,
            &LOWEEMON,
            &KAISERLEOMON,
            &PURPLE_TAMER,
            &INH_TAMER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PT"])); // a purple Tamer host
        g.players[0].hand = vec!["BT18-081".into()];
        g.players[0].trash = vec!["T-LOW".into(), "T-KL".into()]; // the cost pair
        g.players[0].deck = vec!["T-LOW".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        // The [Hand][Main] action is offered for the hand card at index 0.
        assert!(
            crate::legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "a [Hand][Main] action is offered"
        );
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                // The activation gate is the run's FIRST question; the later yes/no is the
                // ＜Jamming＞ rider's own gate, which this test declines.
                DecisionKind::YesNo if !saw_gate => {
                    saw_gate = true;
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseMaterials { .. } => {
                    saw_gate = true;
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2]),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        // The Tamer instance now has Rhihimon on top with [Loweemon]/[KaiserLeomon] underneath.
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-081"),
            "Rhihimon digivolved onto the Tamer"
        );
        assert!(
            host.stack().iter().any(|x| x == "T-LOW"),
            "[Loweemon] is now a digivolution card"
        );
        assert!(
            host.stack().iter().any(|x| x == "T-KL"),
            "[KaiserLeomon] is now a digivolution card"
        );
    }

    // Regression: "1 of your purple or yellow Tamers" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made purple (§2-2 gained colour, Q1728) IS a host — the
    // `[Hand][Main]` is legal and digivolves onto it. (The printed read answered "blue": no host.)
    #[test]
    fn hand_main_accepts_a_host_that_is_purple_only_by_effect() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BTAM",
            name: "Bluetamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LOWEEMON, &KAISERLEOMON, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        let mut host = inst(1, &["T-BTAM"]); // printed BLUE
        host.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Purple),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(host);
        g.players[0].hand = vec!["BT18-081".into()];
        g.players[0].trash = vec!["T-LOW".into(), "T-KL".into()];
        g.players[0].deck = vec!["T-LOW".into(); 2];
        let mut e = Engine::new(g, &reg);
        // The [When Digivolving] "play a Tamer with inherited effects from trash" finds no
        // candidate (the trash holds only the placed pair), so no question follows the digivolve.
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
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-081"),
            "the Tamer is purple NOW ⇒ a legal host ⇒ Rhihimon digivolved onto it"
        );
    }

    // effect[1] [When Digivolving]: after the [Hand][Main] digivolve, accept the ＜Jamming＞ rider and
    // play a Tamer-with-inherited from the trash for free.
    #[test]
    fn when_digivolving_plays_inherited_tamer_from_trash() {
        let reg = Registry::new(vec![
            &CARD,
            &LOWEEMON,
            &KAISERLEOMON,
            &PURPLE_TAMER,
            &INH_TAMER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PT"])); // a purple Tamer host
        g.players[0].hand = vec!["BT18-081".into()];
        g.players[0].trash = vec!["T-LOW".into(), "T-KL".into(), "T-IT".into()]; // pair + rider target
        g.players[0].deck = vec!["T-LOW".into(); 2]; // §8-1-3 draw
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
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                } // accept the ＜Jamming＞ rider
                DecisionKind::ChooseCards { options, .. } => {
                    let pos = options
                        .iter()
                        .position(|c| c == "T-IT")
                        .map(|p| vec![p])
                        .unwrap_or_default();
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(pos))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseMaterials { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2]),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IT")),
            "the Tamer-with-inherited was played from the trash for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-IT"),
            "it left the trash"
        );
    }

    // Inherited [When Attacking]: 1 opponent Digimon gets -4000 DP for the turn.
    #[test]
    fn inherited_debuffs_opponent_4000() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-081", "T-CAR"])); // carrier holds Rhihimon
        g.players[1].battle.push(inst(10, &["T-OPP"])); // 9000 DP opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            9000 - 4000,
            "-4000 DP for the turn"
        );
    }

    // §15-7-4: declining the gate places nothing and digivolves nothing.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &LOWEEMON, &KAISERLEOMON, &PURPLE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PT"]));
        g.players[0].hand = vec!["BT18-081".into()];
        g.players[0].trash = vec!["T-LOW".into(), "T-KL".into()];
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
            c.players[0].hand.iter().any(|x| x == "BT18-081"),
            "the card stayed in hand"
        );
        assert_eq!(crate::memory_from(c, 0), 8, "no cost was paid");
    }
}
