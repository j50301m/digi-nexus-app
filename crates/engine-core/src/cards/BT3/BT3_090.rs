//! BT3-090 Mastemon（マスティモン） — Purple Digimon, Lv.6, DP 12000, play cost 12, Mega, [Angel], Vaccine.
//! Digivolve: Purple/Yellow Lv.5: Cost 4.
//! Effect: [When Digivolving] Trash 1 card from the top of both players' security stacks. Then,
//!           you may play 1 purple or yellow Digimon card with a level of 4 or less from your trash without
//!           paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the dr line carries colours `[purple, yellow]` → TWO alternative `DigivolveReq`
//!   lines (one Purple-Lv.5, one Yellow-Lv.5), both cost 4 (`digivolve_line_ok` matches a single
//!   `Option<Color>` per line; ST9 dual-colour precedent).
//! - `[When Digivolving]`: trash both security tops, then read the actual trash and optionally play.
//!   JA 「登場できる」 takes precedence over the English mandatory wording. Q1115 keeps this
//!   independent play available even when neither player has security to trash.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_090::PLAY_PICK;

/// "1 purple or yellow Digimon card with a level of 4 or less" — the trash play-candidate predicate.
fn purple_or_yellow_digimon_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Purple)
            || d.printed_colors().contains(&Color::Yellow))
        && d.printed_level().matches(|l| l <= 4)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![
            Op::TrashSecurityTop { player: me, n: 1 },
            Op::TrashSecurityTop {
                player: 1 - me,
                n: 1,
            },
        ],
        |ctx, _trashed| play_from_actual_trash(ctx),
    ))
}

fn play_from_actual_trash(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let mut ops = Vec::new();
    // "Then, play 1 … from your trash" — build the purple-OR-yellow Digimon Lv.≤4 candidate list.
    let trash = &ctx.game.trash(me);
    let cands: Vec<(usize, CardId)> = trash
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(purple_or_yellow_digimon_le4)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let pick = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
        )?;
        if let Some(&j) = pick.first()
            && let Some((index, _)) = cands.get(j)
        {
            ops.push(Op::PlayCardFromZone {
                player: me,
                zone: Zone::Trash,
                index: *index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-090",
    name: "マスティモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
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
            colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::ANGEL],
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
            "[When Digivolving] Trash 1 card from the top of both players' security stacks. Then, play 1 purple or yellow Digimon card with a level of 4 or less from your trash without paying its memory cost.",
            "【進化時】お互いのセキュリティを上から1枚破棄する。その後、自分のトラッシュから、紫か黄のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
            "【進化時】雙方從安全區最上面廢除1張卡片。之後，從我方廢卡區中，1張紫色或黃色的Lv.4以下數碼寶貝卡不需耗費消耗值即可登場。",
            "【进化时】丢弃双方安防区最上方的1张卡牌。此后，可以从我方的废弃区中，不支付费用登场1张紫色或黄色等级不高于Lv.4的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The purple Lv.5 base Mastemon digivolves from.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A yellow Lv.4 in the trash — an eligible recovery target (covers the OR colour).
    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellowfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A purple Lv.5 in the trash — NOT eligible (level > 4).
    static P5: CardDef = CardDef {
        number: "T-P5",
        name: "Purplefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: trash the top of BOTH security stacks, then play the yellow Lv.4 from the
    // trash for free; the purple Lv.5 is not offered.
    #[test]
    fn digivolving_mills_both_security_then_plays_le4_from_trash() {
        let reg = Registry::new(vec![&CARD, &BASE, &Y4, &P5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE"])); // the digivolve base
        g.players[0].hand = vec!["BT3-090".into()];
        g.players[0].trash = vec!["T-Y4".into(), "T-P5".into()];
        // §8-1-3 bonus draw eats the deck top first; give it a filler.
        g.players[0].deck = vec!["T-BASE".into()];
        g.players[0].security = vec!["T-P5".into(), "T-BASE".into()]; // bottom, top
        g.players[1].security = vec!["T-Y4".into(), "T-P5".into()]; // bottom, top
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            target: 1,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert!(
            e.game().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "T-BASE")
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        // The play pick offers ONLY the yellow Lv.4 (purple Lv.5 is out of range).
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-Y4".to_string()],
                    "only the Lv.≤4 is a candidate"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        // Both security stacks lost their TOP card.
        assert_eq!(
            c.players[0].security,
            vec!["T-P5".to_string()],
            "your top trashed"
        );
        assert_eq!(
            c.players[1].security,
            vec!["T-Y4".to_string()],
            "opponent top trashed"
        );
        // The yellow Lv.4 entered the field; the purple Lv.5 stays in the trash.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-Y4".to_string()])
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-P5"));
        assert!(!c.players[0].trash.iter().any(|x| x == "T-Y4"));
    }

    // No eligible trash target: the security mill on both sides still happens, no play.
    #[test]
    fn digivolving_with_no_le4_target_only_mills() {
        let reg = Registry::new(vec![&CARD, &BASE, &P5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT3-090".into()];
        g.players[0].trash = vec!["T-P5".into()]; // Lv.5 only — no eligible target
        g.players[0].deck = vec!["T-BASE".into()];
        g.players[0].security = vec!["T-BASE".into()];
        g.players[1].security = vec!["T-P5".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            target: 1,
            hand_idx: 0,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no play pick (no candidate) → resolves straight through"
        );
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "your sole security trashed"
        );
        assert!(
            c.players[1].security.is_empty(),
            "opponent sole security trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-P5"),
            "the Lv.5 stayed in trash"
        );
    }
    #[test]
    fn real_security_trash_precedes_optional_fresh_play() {
        let reg = Registry::new(
            ["BT3-090", "ST3-09", "ST3-02", "ST1-02"]
                .into_iter()
                .map(|n| crate::cards::card(n).unwrap())
                .collect(),
        );
        for had_security in [true, false] {
            for play in [false, true] {
                let mut g = Game::new();
                g.turn = 0;
                g.phase = Phase::Main;
                g.turn_count = 4;
                g.memory = 10;
                g.next_iid = 30;
                g.players[0].battle.push(inst(1, &["ST3-09"]));
                g.players[0].hand = vec!["BT3-090".into()];
                g.players[0].deck = vec!["ST1-02".into(); 4];
                if had_security {
                    g.players[0].security = vec!["ST3-02".into()];
                    g.players[1].security = vec!["ST1-02".into()];
                } else {
                    g.players[0].trash = vec!["ST3-02".into()];
                }
                let mut e = Engine::new(g, &reg);
                let action = Action::Digivolve {
                    player: 0,
                    target: 1,
                    hand_idx: 0,
                };
                assert!(
                    crate::legal_actions(e.committed(), &reg)
                        .expect("board query settles")
                        .contains(&action)
                );
                assert_eq!(e.act(action), StepResult::AwaitDecision);
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::ChooseCards { min: 0, .. }
                ));
                assert!(e.game().players.iter().all(|p| p.security.is_empty()));
                assert_eq!(e.game().players[0].trash, ["ST3-02"]);
                assert_eq!(e.game().players[1].trash.len(), usize::from(had_security));
                if play {
                    assert!(
                        matches!(&e.decision().unwrap().kind, DecisionKind::ChooseCards { options, min: 0, max: 1, .. } if options == &["ST3-02"])
                    );
                    assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
                } else {
                    assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
                }
                assert_eq!(
                    e.committed().players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack() == ["ST3-02"]),
                    play
                );
                assert_eq!(e.committed().players[0].trash.is_empty(), play);
                assert!(e.committed().players.iter().all(|p| p.security.is_empty()));
            }
        }
    }
}
