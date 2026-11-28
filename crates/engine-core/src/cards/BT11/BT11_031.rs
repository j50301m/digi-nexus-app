//! BT11-031 ZeigGreymon（ジークグレイモン） — Blue Digimon, Lv.6, DP 11000, play cost 11, Mega, Virus,
//! [Cyborg]/[Blue Flare].
//! Digivolve: Blue/Red Lv.5: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 2 from [MetalGreymon]
//!         [When Digivolving] Unsuspend this Digimon. Then, if a card with [Blue Flare] or
//!           [Xros Heart] in its traits is in this Digimon's digivolution cards and your opponent has
//!           2 or more Digimon in play, gain 2 memory.
//!         [On Deletion] ＜Save＞. (You may place this card under one of your Tamers.) Then, place 1
//!           blue [Greymon] and 1 blue [MailBirdramon] from your trash under 1 of your Tamers with
//!           [General] in its traits.
//! Inherited: [Opponent's Turn] While this Digimon has [Blue Flare] in its traits, it gains
//!           ＜Blocker＞.
//! Security: (none)

use crate::card_query::catalog::bt11_031 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_031::GENERAL_TAMER_PICK;
use crate::decision::prompt::catalog::bt11_031::GREYMON_PICK;
use crate::decision::prompt::catalog::bt11_031::MAILBIRD_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: me.clone() }],
        move |ctx, _| {
            let mut ops = Vec::new();
            // "if a [Blue Flare] OR [Xros Heart] card is in this Digimon's digivolution cards AND the
            // opponent has ≥2 Digimon in play, gain 2 memory."
            let has_trait_under = ctx.game.instance(&me).is_some_and(|inst| {
                inst.under_cards(ctx.registry).map(|(_, d)| d).any(|d| {
                    crate::card_query::catalog::bt11_031::TRAIT_EXACT_1.matches(&d)
                        || crate::card_query::catalog::bt11_031::TRAIT_EXACT_2.matches(&d)
                })
            });
            let opp_digimon = ctx.all_digimons(Filter::opponent_digimon()).len();
            if has_trait_under && opp_digimon >= 2 {
                ops.push(Op::GainMemory {
                    player: ctx.controller,
                    delta: 2,
                });
            }
            Ok(Outcome::Sequence(ops))
        },
    ))
}

/// "1 blue [Greymon]" — a blue Digimon named [Greymon] (alias-aware).
fn blue_greymon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Blue)
        && query::NAME_EXACT_GREYMON.matches(&d)
}
/// "1 blue [MailBirdramon]".
fn blue_mailbirdramon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Blue)
        && query::NAME_EXACT_MAILBIRDRAMON.matches(&d)
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    match save_on_deletion_step(ctx)? {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| place_roles(ctx))),
        None => place_roles(ctx),
    }
}

fn place_roles(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // "Then, place 1 blue [Greymon] AND 1 blue [MailBirdramon] from your trash under 1 of your Tamers
    // with [General] in its traits." Each is one mandatory pick over the trash; a [General] Tamer is
    // required. Trash indices are selected after Save has finished.
    let general_tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                d.is_tamer() && crate::card_query::catalog::bt11_031::TRAIT_EXACT_3.matches(&d)
            })
        })
        .map(|i| i.iid())
        .collect();
    let greymon_idxs: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(blue_greymon))
        .map(|(i, _)| i)
        .collect();
    let mailbird_idxs: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(blue_mailbirdramon))
        .map(|(i, _)| i)
        .collect();
    // Need a [General] Tamer AND at least one of the named trash cards for the placement to do
    // anything. Each named card is independently optional-by-availability (place "as many as
    // available", like the analogous ＜Save＞-then-place chains).
    if !general_tamers.is_empty() && (!greymon_idxs.is_empty() || !mailbird_idxs.is_empty()) {
        // Pick exactly one named card from each available group (exact [Greymon] / [MailBirdramon] —
        // `CardFilter` only knows name-CONTAINS, which would over-match Metal/Zeig-Greymon, so the
        // candidates are built here with `name_is` and presented as a card pick mapped back to trash
        // indices).
        let mut picked: Vec<usize> = Vec::new();
        let pick_one =
            |idxs: &[usize], prompt: &PromptRef| -> Result<Option<usize>, NeedDecision> {
                if idxs.is_empty() {
                    return Ok(None);
                }
                let cards: Vec<CardId> = idxs
                    .iter()
                    .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                    .collect();
                let pos = ctx.pick_from_cards_prompt(cards, 1, 1, prompt)?;
                Ok(pos.first().and_then(|&j| idxs.get(j).copied()))
            };
        if let Some(i) = pick_one(&greymon_idxs, &GREYMON_PICK)? {
            picked.push(i);
        }
        if let Some(i) = pick_one(&mailbird_idxs, &MAILBIRD_PICK)? {
            picked.push(i);
        }
        if !picked.is_empty() {
            let tamer = match general_tamers.as_slice() {
                [only] => Some(only.clone()),
                _ => ctx
                    .pick_from_iids_prompt(general_tamers, 1, 1, &GENERAL_TAMER_PICK)?
                    .into_iter()
                    .next(),
            };
            let Some(tamer) = tamer else {
                return Ok(Outcome::Nothing);
            };
            ops.push(Op::PlaceTrashCardsUnder {
                order: PlacementOrder::Choose,
                player: p,
                host: tamer,
                indices: picked,
                below_top: false, // bottom of the Tamer's stack (§4-4-2)
            });
        }
    }
    if ops.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(ops))
}

fn inherited_blue_flare_blocker_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt11_031::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-031",
    prints_save: true,
    name: "ジークグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        // "BlueRed 3 from Lv.5" — a Lv.5 source of EITHER colour (§8-1-2-1 OR).
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 2 from [MetalGreymon] — bare-bracket name line.
        DigivolveReq {
            name_exact: Some("メタルグレイモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::BLUE_FLARE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Unsuspend this Digimon. Then, if a card with [Blue Flare] or [Xros Heart] in its traits is in this Digimon's digivolution cards and your opponent has 2 or more Digimon in play, gain 2 memory.",
                "【進化時】このデジモンをアクティブにする。その後、このデジモンの進化元に特徴に「ブルーフレア」か「クロスハート」を持つカードがあり、相手のデジモンが2体以上いるとき、メモリー+2。",
                "【進化時】將此數碼寶貝置為活動狀態。之後，此數碼寶貝的進化元中擁有「Xros Heart」或「Blue Flare」特徵的卡片，且場上存在對方的數碼寶貝2隻以上時，記憶體+2。",
                "【进化时】将此数码宝贝转换为活跃状态。此后，当此数码宝贝的进化源中存在拥有“蓝色闪耀”或“Xros Heart”特征的卡牌，且对方的场上存在2只或更多数码宝贝时，内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞. (You may place this card under one of your Tamers.) Then, place 1 blue [Greymon] and 1 blue [MailBirdramon] from your trash under 1 of your Tamers with [General] in its traits.",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）。その後、自分のトラッシュから、青の「グレイモン」と「メイルバードラモン」1枚ずつを特徴に「ジェネラル」を持つ自分のテイマー1体の下に置く。",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）。之後，從我方廢卡區中，將藍色的「暴龍獸」和「鎧甲巴多拉獸」各1張放置在我方1隻擁有「指揮官」特徵的馴獸師下面。",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）。此后，从我方的废弃区中，将1张蓝色“暴龙兽”和1张“铠甲鸟龙兽”置于我方1张拥有“指挥官”特征的驯兽师下方。",
            ),
        },
    ],
    effects: &[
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_blue_flare_blocker_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static METALGREYMON: CardDef = CardDef {
        number: "T-MG",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static GREYMON: CardDef = CardDef {
        number: "T-GR",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static MAILBIRD: CardDef = CardDef {
        number: "T-MB",
        name: "メイルバードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GENERAL_TAMER: CardDef = CardDef {
        number: "T-GEN",
        name: "Taiki",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GENERAL],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn digivolve_lines_present() {
        assert_eq!(CARD.digivolve.len(), 3);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Blue]);
        assert_eq!(CARD.digivolve[1].colors, &[Color::Red]);
        assert_eq!(CARD.digivolve[2].name_exact, Some("メタルグレイモン"));
        assert_eq!(CARD.digivolve[2].cost, 2);
    }

    // [When Digivolving]: unsuspend self; with a [Blue Flare] under-card and ≥2 opponent Digimon, +2.
    #[test]
    fn digivolving_unsuspends_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &METALGREYMON, &GREYMON, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // MetalGreymon (has [Blue Flare]) as a Lv.5 base, currently SUSPENDED — digivolve into ZeigGreymon.
        g.players[0].battle.push(inst(1, &["T-MG"], true));
        g.players[0].hand = vec!["BT11-031".into()];
        g.players[0].deck = vec!["T-GR".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // The digivolve line choice (Blue Lv.5 cost 3 vs [MetalGreymon] cost 2) is a ChooseMode;
            // distinct costs are sorted ascending, so index 0 = the cheapest (cost-2 [MetalGreymon]) line.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "unsuspended"
        );
        // digivolve cost 2 (from MetalGreymon) paid +1 draw bonus aside; +2 from the effect.
        assert!(
            crate::memory_from(c, 0) >= 5,
            "gained 2 memory (≥2 opponent Digimon + [Blue Flare])"
        );
    }

    // [On Deletion]: ＜Save＞ + place a blue [Greymon] and a blue [MailBirdramon] from trash under a
    // [General] Tamer.
    #[test]
    fn on_deletion_saves_and_places_trash_under_general() {
        for save in [true, false] {
            let mut g = Game::new();
            g.turn = 1; // opponent's turn (a deletion can happen any time)
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 0;
            g.next_iid = 50;
            // ZeigGreymon on the field (iid 1) about to be deleted by a 0-DP effect.
            g.players[0].battle.push(inst(1, &["BT11-031"], false));
            g.players[0].battle.push(inst(2, &["T-GEN"], false)); // a [General] Tamer
            g.players[0].trash = vec!["T-GR".into(), "T-MB".into()];
            // a p1 [Main] Digimon that deletes iid 1.
            static DELETER: CardDef = CardDef {
                number: "T-DEL",
                name: "Delmon",
                card_type: CardType::Digimon,
                colors: &[Color::Red],
                level: CardNumber::new(4),
                dp: CardNumber::new(5000),
                play_cost: CardNumber::new(0),
                effects: &[Effect::new(
                    When::Main,
                    EffectBox {
                        turn: TurnScope::Unmarked,
                        active_at: EffectLocation::Top,
                        uses_per_turn: 0,
                        condition: None,
                        run: |ctx| {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                iid: ctx.game.test_reference(1),
                            }]))
                        },
                    },
                )],
                ..CardDef::EMPTY
            };
            let reg = Registry::new(vec![
                &CARD,
                &GREYMON,
                &MAILBIRD,
                &GENERAL_TAMER,
                &FOE,
                &DELETER,
            ]);
            g.players[1].battle.push(inst(20, &["T-DEL"], false));
            let mut e = Engine::new(g, &reg);
            let mut r = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::ActivateMain { iid: 20 },
            );
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Bool(save),
                        )
                    }
                    DecisionKind::ChooseCards { .. } => {
                        let tamer = e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 2)
                            .unwrap();
                        assert_eq!(
                            tamer.stack().iter().any(|c| c == "BT11-031"),
                            save,
                            "Save must finish before choosing either role"
                        );
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Indices(vec![0]),
                        )
                    }
                    DecisionKind::ChooseDigimon { min, .. } => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(if min == 0 && !save { vec![] } else { vec![2] }),
                        )
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Number(options.len() as i32),
                        )
                    }
                    _ => crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Bool(false),
                    ),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            // The [General] Tamer now carries the Greymon + MailBirdramon (plus possibly the Saved ZeigGreymon).
            let tamer = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
            assert!(
                tamer.stack().iter().any(|x| x == "T-GR"),
                "blue [Greymon] placed under the Tamer"
            );
            assert!(
                tamer.stack().iter().any(|x| x == "T-MB"),
                "blue [MailBirdramon] placed under the Tamer"
            );
        }
    }

    // inherited [Opponent's Turn]: a buried ZeigGreymon (top has [Blue Flare]) → carrier gains Blocker.
    #[test]
    fn inherited_grants_blocker_on_opponent_turn() {
        // carrier top must itself have [Blue Flare] for "this Digimon has [Blue Flare]".
        let reg = Registry::new(vec![&CARD, &METALGREYMON]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        // a MetalGreymon ([Blue Flare]) top over a buried ZeigGreymon (inherited box).
        g.players[0]
            .battle
            .push(inst(1, &["BT11-031", "T-MG"], false));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "inherited ＜Blocker＞ on opp turn"
        );
        // on YOUR turn the [Opponent's Turn] persistent is off.
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "off on your turn"
        );
    }
}
