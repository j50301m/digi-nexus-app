//! BT17-072 Ornismon（オニスモン） — Digimon / Purple / Lv.6 / DP 13000 / play 13 / Mega / Virus / [Ancient Bird].
//! Digivolve: Purple/Yellow Lv.5: Cost 5.
//! Effect: [On Play] [When Digivolving] Delete 1 of your opponent's unsuspended Digimon.
//!         [All Turns] While you have another level 6 Digimon, this Digimon gets +2000 DP and gains
//!           ＜Security A. +1＞.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_072::DELETE_PICK;

fn delete_unsuspended(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().suspended(false),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// "While you have ANOTHER level 6 Digimon, +2000 DP and ＜Security A. +1＞."
fn another_lv6_buff_condition(pctx: &PersistentCtx) -> bool {
    let me = pctx.self_iid.as_ref();
    pctx.game.battle(pctx.controller).any(|i| {
        Some(&i.iid()) != me
            && top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| d.is_level(6))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT17-072",
    name: "オニスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // "Purple/Yellow Lv.5" is a §4-24 OR colour line = two single-colour lines
        // (`digivolve_line_ok` ANDs `req.colors`; BT9-083 convention).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_BIRD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Delete 1 of your opponent's unsuspended Digimon.",
            "【登場時】【進化時】アクティブ状態の相手のデジモン1体を消滅させる。",
            "【登場時】【進化時】消滅對方1隻活動狀態的數碼寶貝。",
            "【登场时】【进化时】消灭对方1只活跃状态的数码宝贝。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_unsuspended(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_unsuspended(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: another_lv6_buff_condition,
            grants: &[
                Modifier::Dp(2000),
                Modifier::Keyword(Property::SecurityAttack(1)),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // [On Play]: deletes an UNSUSPENDED opponent Digimon; a suspended one is not a target.
    #[test]
    fn on_play_deletes_unsuspended_only() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = game();
        g.players[0].hand = vec!["BT17-072".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // unsuspended → target
        g.players[1].battle.push(inst(11, &["T-FOE"], true)); // suspended → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the unsuspended"
                    );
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
            "unsuspended deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "suspended survives"
        );
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): deletes an UNSUSPENDED opponent
    // Digimon via a real digivolve.
    #[test]
    fn when_digivolving_deletes_unsuspended_only() {
        // A dual-colour (Purple+Yellow) source — satisfies the OR line via either colour.
        static SRC5: CardDef = CardDef {
            number: "T-S5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple, Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-S5"], false));
        g.players[0].hand = vec!["BT17-072".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // unsuspended → target
        g.players[1].battle.push(inst(11, &["T-FOE"], true)); // suspended → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the unsuspended"
                    );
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
            "unsuspended deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "suspended survives"
        );
    }

    // §4-24: "Purple/Yellow Lv.5" is an OR line — a mono-Purple or mono-Yellow Lv.5 source
    // qualifies on its own (a single `&[Purple, Yellow]` req would wrongly demand both).
    #[test]
    fn digivolves_from_mono_purple_or_mono_yellow_lv5() {
        static P5: CardDef = CardDef {
            number: "T-P5",
            name: "P5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static Y5: CardDef = CardDef {
            number: "T-Y5",
            name: "Y5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        for src in [&P5, &Y5] {
            assert!(
                CARD.digivolve
                    .iter()
                    .any(|r| crate::sim::digivolve_line_ok(r, &crate::LiveCard::loose(src))),
                "mono {:?} Lv.5 must satisfy the Purple/Yellow OR line",
                src.colors
            );
        }
        // A red Lv.5 still does not qualify.
        static R5: CardDef = CardDef {
            number: "T-R5",
            name: "R5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        assert!(
            !CARD
                .digivolve
                .iter()
                .any(|r| crate::sim::digivolve_line_ok(r, &crate::LiveCard::loose(&R5))),
            "a red Lv.5 must not qualify"
        );
    }

    // [All Turns]: another Lv6 Digimon on your board → +2000 DP and ＜Security A. +1＞.
    #[test]
    fn another_lv6_grants_dp_and_seca() {
        let reg = Registry::new(vec![&CARD, &LV6]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-072"], false));
        // no other Lv6 yet → base DP, no SecA.
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 13000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000);
        assert!(!crate::has_keyword(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
        // add another Lv6 → +2000 + SecA+1.
        g.players[0].battle.push(inst(2, &["T-L6"], false));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 15000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            15000,
            "+2000 from another Lv6"
        );
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "gains ＜Security A. +1＞"
        );
    }
}
