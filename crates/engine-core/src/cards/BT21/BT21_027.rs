//! BT21-027 Shoutmon DX（シャウトモンDX） — Digimon / Red·Yellow / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Composite]·[Xros Heart]·[Blue Flare].
//! Digivolve: (no base colour line) — [Special Digivolution Condition] [Digivolve] [ZeigGreymon]: Cost 2
//!   / Lv.5 w/[Xros Heart] trait: Cost 3.
//! [Effect]
//!   This card is also treated as [OmniShoutmon] or [ZeigGreymon] for DigiXros.
//!   ＜Security A. +1＞
//!   [On Play] [When Digivolving] Delete 1 of your opponent's lowest DP Digimon.
//!   [All Turns] When this Digimon would leave the battle area, you may place up to 4 [Xros Heart] or
//!     [Blue Flare] trait Digimon cards from its digivolution cards under 1 of your Tamers.
//! [Inherited] (none)
//! [Security] (none)
//! [Special Play Condition] DigiXros -3: [OmniShoutmon]×[ZeigGreymon]
//! (no official Q&A)
//!
//! - effect[0]/[1] `[On Play]`+`[When Digivolving]`: delete 1 of the opponent's lowest-DP Digimon
//!   (MANDATORY — no "may"; a forced pick among the tied minimum; no opponent ⇒ nothing).
//!
//! References: Q3067, Q3089, §7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_027::DELETE_PICK;
use crate::decision::prompt::catalog::bt21_027::SAVE_PICK;

/// "a Digimon card with the [Xros Heart] or [Blue Flare] trait" (a digivolution-card printed def).
fn xros_heart_or_blue_flare(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_027::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_027::TRAIT_EXACT_2.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: MANDATORY delete of the opponent's lowest-DP Digimon.
fn delete_lowest(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    if opps.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Ruling 57 invariant A (§2-5-3 / Q6480 / Q6267): a DP-LESS Digimon has no DP, so it
    // neither sets nor ties the extreme — and with no DP-bearing opponent there is no
    // lowest DP at all, so nothing is deleted. `unwrap_or(0)` was a sentinel for that
    // case, not a DP.
    let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
    if !min_dp.exists() {
        return Ok(Outcome::Nothing);
    }
    let lowest: Vec<Iid> = opps
        .into_iter()
        .filter(|iid| ctx.dp(iid) == min_dp)
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(lowest, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// `[All Turns]` `When::WouldLeaveSelf`: place up to 4 [Xros Heart]/[Blue Flare] Digimon digivolution
/// cards under 1 of your Tamers.
fn would_leave_save(ctx: &Ctx) -> RunResult {
    let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // The [Xros Heart]/[Blue Flare] Digimon digivolution cards (strictly below the active top).
    let mut matching: Vec<(usize, CardId)> = Vec::new();
    for (i, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
        if xros_heart_or_blue_flare(d) {
            matching.push((i, source_id.to_string()));
        }
    }
    let tamers: Vec<Iid> = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if matching.is_empty() || tamers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "up to 4" — label-only mass pick (min 0 = decline).
    let cap = 4usize.min(matching.len()) as u8;
    let locations = matching
        .iter()
        .map(|&(position, _)| (me.clone(), position))
        .collect::<Vec<_>>();
    let Some((selected, tamer)) = ctx.for_ordered_placement(
        ctx.choose_under_transfer_prompt(
            &locations,
            (1, cap),
            true,
            &tamers,
            &SAVE_PICK,
            &MATERIAL_SAVE_TAMER_PROMPT,
        ),
        &[CardZone::Battle],
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::SaveDigivolutionCardsUnderTamer {
            order: PlacementOrder::Selected,
            from: me,
            tamer,
            cards: UnderCardSet::Chosen(selected),
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-027",
    name: "シャウトモンDX",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // [Special Digivolution Condition] [Digivolve] [ZeigGreymon]: Cost 2.
        DigivolveReq {
            name_exact: Some("ジークグレイモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[Xros Heart] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::COMPOSITE,
        crate::TypeTrait::XROS_HEART,
        crate::TypeTrait::BLUE_FLARE,
    ],
    // "also treated as [OmniShoutmon] or [ZeigGreymon] FOR DIGIXROS" — scoped, see the header.
    xros_also_named: &["オメガシャウトモン", "ジークグレイモン"],
    properties: &[Property::SecurityAttack(1)],
    // [Special Play Condition] DigiXros -3: [OmniShoutmon] × [ZeigGreymon].
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["オメガシャウトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ジークグレイモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 3,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's lowest DP Digimon.",
                "【登場時】【進化時】最もDPの低い相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻DP值最低的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只DP最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, you may place up to 4 [Xros Heart] or [Blue Flare] trait Digimon cards from its digivolution cards under 1 of your Tamers.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元から、特徴に「クロスハート」/「ブルーフレア」を持つデジモンカード4枚までを自分のテイマー1体の下に置ける。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，可將至多4張擁有「Xros Heart」/「Blue Flare」特徵的數碼寶貝卡放置在我方1隻馴獸師下面。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，可以从此数码宝贝的进化源中，将最多4张拥有“Xros Heart”/“蓝色闪耀”特征的数码宝贝卡牌置于我方1张驯兽师的下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lowest(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lowest(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_save(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XH: CardDef = CardDef {
        number: "T-XH",
        name: "XrosHeartmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static BF: CardDef = CardDef {
        number: "T-BF",
        name: "Blueフレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "工藤タイキ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A Lv.5 [Xros Heart] source for the special digivolve line.
    static SRC_XH5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: delete the lowest-DP opponent (the 2000, not the 11000) — separate effect slot from
    // [When Digivolving]'s identical body.
    #[test]
    fn on_play_deletes_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-027".into()];
        g.players[1].battle.push(inst(10, &["T-LOW"], false)); // 2000
        g.players[1].battle.push(inst(11, &["T-HIGH"], false)); // 11000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 2000-DP (lowest) was deleted on play"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000 survives"
        );
    }

    // [When Digivolving]: delete the lowest-DP opponent (the 2000, not the 11000).
    #[test]
    fn when_digivolving_deletes_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &SRC_XH5, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"], false)); // Lv.5 [Xros Heart] source
        g.players[0].hand = vec!["BT21-027".into()];
        g.players[0].deck = vec!["T-S5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-LOW"], false)); // 2000
        g.players[1].battle.push(inst(11, &["T-HIGH"], false)); // 11000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 2000-DP (lowest) was deleted"
        );
    }

    // [All Turns] WouldLeaveSelf: when DX is deleted, save up to 4 [Xros Heart]/[Blue Flare] under-cards.
    #[test]
    fn would_leave_saves_xh_bf_under_cards() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
                        Ok(
                            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                                Some(iid) => {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: ctx.game.test_reference(iid),
                                    }])
                                }
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &XH, &BF, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 acts
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 40;
        // DX over [Xros Heart] + [Blue Flare] under-cards + a Tamer in play (p0).
        g.players[0]
            .battle
            .push(inst(1, &["T-XH", "T-BF", "BT21-027"], false));
        g.players[0].battle.push(inst(2, &["T-TM"], false));
        g.players[1].battle.push(inst(3, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseMaterials { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2]),
                    )
                }
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "DX left (deleted)"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-XH"),
            "[Xros Heart] saved under the Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "T-BF"),
            "[Blue Flare] saved under the Tamer"
        );
    }
    /// "also treated as [OmniShoutmon] or [ZeigGreymon] FOR DIGIXROS" — scoped, so a §7-2
    /// slot takes this card while its own `[Digivolve] [ZeigGreymon]: Cost 2` line (and BT9-013's
    /// `0 from [OmniShoutmon]`, BT5-019's count …) sees only the printed name.
    #[test]
    fn xros_aliases_apply_only_to_digixros() {
        static XROS_HOST: CardDef = CardDef {
            number: "T-XH394",
            name: "Xroshostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(7),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(13),
            digixros: &[XrosReq {
                materials: &[XrosMaterialSpec {
                    card_type: Some(CardType::Digimon),
                    name: crate::NameRequirement::Exact(&["オメガシャウトモン"]),
                    ..XrosMaterialSpec::EMPTY
                }],
                cost_reduction: 3,
                distinct_numbers: false,
                distinct_names: false,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &XROS_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT21-027"], false));
        g.players[0].hand = vec!["T-XH394".into(), "BT21-027".into()];
        g.players[0].deck = vec!["BT21-027".into(), "BT21-027".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: Vec::new(),
            }),
            "a §7-2 [OmniShoutmon] material slot still accepts this card"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 1,
                target: 1,
            }),
            "this card is not a [ZeigGreymon] outside DigiXros, so it cannot be its own \
             `[ZeigGreymon]: Cost 2` source"
        );
        assert!(!crate::test_name_is(&CARD, "オメガシャウトモン"));
        assert!(!crate::test_name_is(&CARD, "ジークグレイモン"));
        assert!(crate::test_name_is(&CARD, "シャウトモンDX"), "printed name");
    }
}
