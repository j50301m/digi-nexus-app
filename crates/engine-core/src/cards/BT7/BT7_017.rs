//! BT7-017 Chaosdramon（カオスドラモン） — digimon / red / Lv.6 / DP 12000 / play 12 / Mega / Virus / [Machine].
//! Digivolve: colors red·black; cost 4; level 5.
//! Effect: 自分の「ムゲンドラモン」は手札のこのカードに進化条件を無視して進化コスト1で進化できる。【進化時】自分の手札かトラッシュから、特徴に「サイボーグ型」を持つ赤か黒のLv.5のカード1枚をこのデジモンの進化元の上に置くことで、進化元の特徴に「サイボーグ型」を持つLv.5のカード1枚ごとに、DP6000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_017::DELETE_PICK;
use crate::decision::prompt::catalog::bt7_017::PLACE_GATE;
use crate::decision::prompt::catalog::bt7_017::PLACE_PICK;

/// "a red OR black level 5 card with [Cyborg] in its traits" — the placement-source filter.
fn red_or_black_lv5_cyborg(d: LiveCard<'_>) -> bool {
    d.printed_level().equal_to(5)
        && (d.printed_colors().contains(&Color::Red) || d.printed_colors().contains(&Color::Black))
        && crate::card_query::catalog::bt7_017::TRAIT_EXACT_1.matches(&d)
}

/// Count of Lv.5 [Cyborg]-trait cards currently among `me`'s digivolution cards (the under-stack).
fn lv5_cyborg_under_count(ctx: &Ctx, me: Iid) -> usize {
    ctx.game.instance(&me).map_or(0, |inst| {
        inst.under_cards(ctx.registry)
            .filter(|(_, d)| red_or_black_lv5_cyborg(*d))
            .count()
    })
}

static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: red_or_black_lv5_cyborg,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Top,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        {
            // "for each level 5 [Cyborg]-trait card in this Digimon's digivolution cards" — counted
            // on the board the placement left, so the placed card is already in it.
            let count = lv5_cyborg_under_count(ctx, me);
            let targets = ctx.all_digimons(
                Filter::opponent_digimon()
                    .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
            );
            if count == 0 || targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // "delete 1 … for each" = up to `count`, capped by how many legal targets exist.
            let max = count.min(targets.len()) as u8;
            Ok(ops_or_nothing(
                Simultaneous::Delete {
                    targets: ctx.pick_from_iids_prompt(targets, max, max, &DELETE_PICK)?,
                }
                .into_ops(),
            ))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT7-017",
    name: "カオスドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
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
        DigivolveReq {
            colors: &[Color::Black],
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
    ],
    traits: &[crate::TypeTrait::MACHINE],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::EffectBox,
        from_name: Some("ムゲンドラモン"), // bare "[Machinedramon]" — name-exact (alias-aware)
        from_name_contains: None,
        from_pred: None,
        cost: 1,
        condition: |_| true, // unconditional
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may place 1 red or black level 5 card with [Cyborg] in its traits from your hand or trash on top of this card's digivolution cards to delete 1 of your opponent's Digimon with 6000 DP or less for each level 5 card with [Cyborg] in its traits in this Digimon's digivolution cards.",
            "【進化時】自分の手札かトラッシュから、特徴に「サイボーグ型」を持つ赤か黒のLv.5のカード1枚をこのデジモンの進化元の上に置くことで、進化元の特徴に「サイボーグ型」を持つLv.5のカード1枚ごとに、DP6000以下の相手のデジモン1体を消滅させる。",
            "【進化時】從我方的手牌或廢卡區中，將1張擁有「生化型」特徵的紅色或黑色Lv.5卡片放置在此數碼寶貝的進化元上，進化元每有1張擁有「生化型」特徵的Lv.5卡片，消滅對方1隻DP值6000以下的數碼寶貝。",
            "【进化时】可从我方的手牌或废弃区中，将1张拥有“改造型”特征的Lv.5的红色或黑色卡牌置于此数码宝贝进化源的最上方，进化源中每存在1张拥有“改造型”特征的Lv.5卡牌，消灭对方1只DP不高于6000的数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_DIGIVOLVING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A name-exact [Machinedramon] (Lv.5) — the conditional digivolve SOURCE.
    static MACHINEDRAMON: CardDef = CardDef {
        number: "T-MACH",
        name: "ムゲンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A red Lv.5 [Cyborg] card to place from hand/trash.
    static CYBORG5: CardDef = CardDef {
        number: "T-CYB5",
        name: "Cyborg5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-FOE6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000), // ≤ 6000 → deletable
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE_BIG: CardDef = CardDef {
        number: "T-FBIG",
        name: "Bigfoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000), // > 6000 → not deletable
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // N6: [Machinedramon] digivolves into Chaosdramon for cost 1 (ignoring the RedBlack requirement).
    // Then [When Digivolving]: place a Lv.5 [Cyborg] from hand on top of the digivolution cards →
    // count = 1 (the placed card; the Machinedramon base is itself a Lv.5 Cyborg → count = 2) → delete
    // up to 2 opponent ≤6000-DP Digimon.
    #[test]
    fn machinedramon_digivolves_for_one_places_then_deletes_per_cyborg() {
        let reg = Registry::new(vec![
            &CARD,
            &MACHINEDRAMON,
            &CYBORG5,
            &FOE6,
            &FOE_BIG,
            &FILL,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 20;
        // The Machinedramon source (a Lv.5 Cyborg itself → it becomes a digivolution card under
        // Chaosdramon, so it ALSO counts toward the Lv.5 [Cyborg] tally).
        g.players[0].battle.push(inst(1, &["T-MACH"]));
        g.players[0].hand = vec!["BT7-017".into(), "T-CYB5".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        // Opp: a 6000-DP target and an 11000-DP non-target.
        g.players[1].battle.push(inst(10, &["T-FOE6"]));
        g.players[1].battle.push(inst(11, &["T-FBIG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ), // place the Cyborg
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // T-CYB5
                DecisionKind::ChooseDigimon { options, .. } => {
                    // count is 2 (Machinedramon base + placed Cyborg) but only ONE ≤6000 target exists.
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤6000 targetable"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5 - 1, "the conditional cost-1 line was paid");
        let chaos = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("chaos");
        assert_eq!(chaos.stack_top().map(String::as_str), Some("BT7-017"));
        // The placed Cyborg is among Chaosdramon's digivolution cards.
        assert!(
            chaos.stack().contains(&"T-CYB5".to_string()),
            "Cyborg placed under Chaosdramon"
        );
        // The ≤6000 foe was deleted; the 11000 one survives.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤6000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "11000 foe survives"
        );
    }

    // Q1520: the placement is allowed even with NO ≤6000 opponent Digimon (then nothing is deleted).
    #[test]
    fn can_place_even_with_no_legal_delete_target() {
        let reg = Registry::new(vec![&CARD, &MACHINEDRAMON, &CYBORG5, &FOE_BIG, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-MACH"]));
        g.players[0].hand = vec!["BT7-017".into(), "T-CYB5".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(11, &["T-FBIG"])); // only an 11000-DP foe (no ≤6000 target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ), // place
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let chaos = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("chaos");
        assert!(
            chaos.stack().contains(&"T-CYB5".to_string()),
            "placement allowed with no delete target"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "nothing deleted"
        );
    }

    // Declining the placement: count = the Machinedramon base alone (a Lv.5 Cyborg) = 1 → delete up
    // ja「置くことで…消滅させる」 is a §15-7 cost: with no card to place, the placement is not
    // executed and nothing is deleted (§15-7-2).
    #[test]
    fn no_card_to_place_deletes_nothing() {
        let reg = Registry::new(vec![&CARD, &MACHINEDRAMON, &FOE6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-MACH"]));
        g.players[0].hand = vec!["BT7-017".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // No placement candidate in hand/trash → no placement gate; only the delete pick.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "an unpaid placement buys no deletion"
        );
    }
}
