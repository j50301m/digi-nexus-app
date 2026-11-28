//! EX2-044 Beelzemon（ベルゼブモン） — Digimon / Purple / Lv.6 / DP 11000 / play 12 / Mega / Virus /
//!   [Demon Lord]/[Seven Great Demon Lords].
//! Digivolve: Purple Lv.5: Cost 3.
//! [Effect]
//!   When this card is trashed from your deck, you may play 1 [Impmon] from your trash without paying
//!     its memory cost.
//!   [When Digivolving][When Attacking] You may trash the top 2 cards of your deck. Then, delete 1 of
//!     your opponent's level 3 or lower Digimon. For every 10 cards in your trash, add 1 to the
//!     maximum level of the Digimon you can choose with this effect.
//! [Inherited] (none) / [Security] (none)
//! Q&A:
//!   Q3340 — the "when trashed from deck" effect fires only on a genuine mill (not a reveal / search /
//!           look-at) — the engine's `DeckTrashed` dispatch already gates this.
//!
//! - box0 `When::WhenTrashedFromDeck` (`ActiveAt::Deck` self-in-deck reactor): a gated "you may play"
//!   → play 1 [Impmon] (exact name) from the trash for free (`play_one_card_from_zones_gated`).
//! - box1 `When::WhenDigivolvingOrAttacking` (one body on both triggers): optional mill 2 (labeled
//!   yes/no gate), THEN delete 1 opponent Digimon of level ≤ `3 + floor(trash/10)`. The cap reads the
//!   trash AFTER the mill resolves. Declining the mill still reaches the mandatory delete
//!   (the "you may" governs only the mill); no target ⇒ no-op.

use crate::card_query::catalog::ex2_044 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_044::DELETE_PICK;
use crate::decision::prompt::catalog::ex2_044::MILL_GATE;
use crate::decision::prompt::catalog::ex2_044::PLAY_IMPMON_GATE;

fn is_impmon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_IMPMON.matches(&d)
}

/// `When::WhenTrashedFromDeck` (`ActiveAt::Deck`): play 1 [Impmon] from the trash for free.
fn when_milled(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], is_impmon, &PLAY_IMPMON_GATE)
}

/// `[When Digivolving][When Attacking]`: optional mill 2, then delete 1 opp Digimon of level ≤
/// `3 + floor(trash/10)`.
fn digivolving_or_attacking(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let deck = ctx.game.deck_len(p);
    if deck > 0 && ctx.pick_yesno_prompt(&MILL_GATE)? {
        return Ok(Outcome::then_sequence(
            vec![Op::TrashTopDeck {
                player: p,
                n: 2.min(deck) as u8,
            }],
            |ctx, _| delete_with_current_cap(ctx),
        ));
    }
    delete_with_current_cap(ctx)
}

fn delete_with_current_cap(ctx: &Ctx) -> RunResult {
    let cap = (3 + ctx.game.trash_len(ctx.controller) / 10).min(u8::MAX as usize) as u8;
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(cap),
        false,
        &DELETE_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX2-044",
    name: "ベルゼブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving][When Attacking] You may trash the top 2 cards of your deck. Then, delete 1 of your opponent's level 3 or lower Digimon. For every 10 cards in your trash, add 1 to the maximum level of the Digimon you can choose with this effect.",
                "【進化時】【アタック時】自分のデッキの上から2枚破棄できる。その後、Lv.3以下の相手のデジモン1体を消滅させる。自分のトラッシュ10枚ごとに、この効果で選べるLv.を+1する。",
                "【進化時】【攻擊時】可以從我方卡組最上面廢除2張卡片。之後，消滅對方1隻Lv.3以下的數碼寶貝。我方廢卡區每有10張卡片，使用此效果可以選擇的Lv.+1。",
                "【进化时】【攻击时】可以丢弃我方卡组最上方的2张卡牌。此后，消灭对方1只等级不高于Lv.3的数码宝贝。我方的废弃区中每有10张卡牌，通过此效果可以选择的Lv.+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from your deck, you may play 1 [Impmon] from your trash without paying its memory cost.",
                "このカードがデッキから破棄されたとき、自分のトラッシュから、「インプモン」1枚をコストを支払わずに登場できる。",
                "此張卡片從卡組中被廢除時，從我方廢卡區中，1張「小妖獸」不需耗費消耗值即可登場。",
                "当此卡牌从卡组中被丢弃时，可以从我方的废弃区中，不支付费用登场1张“小妖兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Deck,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_milled(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| digivolving_or_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static IMPMON: CardDef = CardDef {
        number: "T-IMP",
        name: "インプモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-F4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: base cap 3 deletes a Lv.3 but not a Lv.4 (under 10 trash).
    #[test]
    fn digivolving_deletes_lv3_not_lv4_base_cap() {
        let reg = Registry::new(vec![&CARD, &BASE5, &FOE3, &FOE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE5"])); // digivolve source
        g.players[0].hand = vec!["EX2-044".into()];
        g.players[0].deck = vec!["T-BASE5".into(); 4]; // §8-1-3 draw + mill fodder
        g.players[1].battle.push(inst(10, &["T-F3"]));
        g.players[1].battle.push(inst(11, &["T-F4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the mill
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "cap 3 excludes Lv.4"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 deleted"
        );
    }

    // With 10+ trash the cap rises to 4 → a Lv.4 becomes deletable (via [When Attacking]).
    #[test]
    fn attacking_cap_rises_with_ten_trash() {
        let reg = Registry::new(vec![&CARD, &FOE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-044"])); // Beelzemon attacking
        g.players[0].trash = vec!["T-F4".into(); 10]; // 10 → cap 4
        g.players[0].deck = vec!["T-F4".into()];
        g.players[1].battle.push(inst(11, &["T-F4"]));
        g.players[1].security = vec!["T-F4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.4 deletable with 10 trash"
        );
    }

    #[test]
    fn delete_pick_reads_actual_mill_before_pending_reactions_and_handles_empty_deck() {
        for has_deck in [true, false] {
            let reg = Registry::new(vec![&CARD, &IMPMON, &FOE3, &FOE4]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["EX2-044"]));
            g.players[0].trash = vec!["T-IMP".into(); 9];
            if has_deck {
                g.players[0].deck = vec!["EX2-044".into()];
            }
            g.players[1].battle.push(inst(10, &["T-F3"]));
            g.players[1].battle.push(inst(11, &["T-F4"]));
            g.players[1].security = vec!["T-F3".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut saw_mill = false;
            let mut saw_delete = false;
            let mut saw_reaction = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let d = e.decision().expect("decision").clone();
                if crate::card_test_choices::has_offered_selection(&e)
                    && (d.prompt.processing_label.as_ref().or(d
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref()))
                        == Some(&MILL_GATE))
                {
                    saw_mill = true;
                    assert_eq!(e.game().players[0].trash.len(), 9);
                    assert_eq!(e.game().players[0].deck.len(), 1);
                }
                if e.decision()
                    .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                    && (d.prompt.processing_label.as_ref().or(d
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref()))
                        == Some(&PLAY_IMPMON_GATE))
                {
                    saw_reaction = true;
                    assert!(
                        saw_delete,
                        "mill reactions wait until the original effect finishes"
                    );
                    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 11));
                    r = e.resume(Answer::Optional(None));
                    continue;
                }
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo
                        if d.prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(&MILL_GATE) =>
                    {
                        saw_mill = true;
                        assert_eq!(e.game().players[0].trash.len(), 9);
                        assert_eq!(e.game().players[0].deck.len(), 1);
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { options, .. }
                        if d.prompt.label.as_ref() == Some(&DELETE_PICK) =>
                    {
                        saw_delete = true;
                        assert_eq!(
                            e.game().players[0].trash.len(),
                            if has_deck { 10 } else { 9 }
                        );
                        assert!(e.game().players[0].deck.is_empty());
                        assert_eq!(
                            e.game().players[0].battle.len(),
                            1,
                            "milled reaction has not played Impmon"
                        );
                        assert!(options.contains(&10));
                        assert_eq!(
                            options.contains(&11),
                            has_deck,
                            "only actual tenth trash card unlocks Lv.4"
                        );
                        assert_eq!(
                            e.game().players[1].battle.len(),
                            2,
                            "deletion still awaits selection"
                        );
                        e.answer_choice(Answer::Iids(vec![if has_deck { 11 } else { 10 }]))
                    }
                    DecisionKind::YesNo
                        if d.prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(&PLAY_IMPMON_GATE) =>
                    {
                        saw_reaction = true;
                        assert!(
                            saw_delete,
                            "mill reactions wait until the original effect finishes"
                        );
                        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 11));
                        e.answer_choice(Answer::Bool(false))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(saw_mill, has_deck);
            assert!(saw_delete);
            assert_eq!(saw_reaction, has_deck);
            let remaining = &e.committed().players[1].battle;
            assert_eq!(remaining.len(), 1);
            assert_eq!(remaining[0].iid, if has_deck { 10 } else { 11 });
        }
    }

    // When milled: play an [Impmon] from the trash for free.
    #[test]
    fn milled_plays_impmon_from_trash() {
        fn mill_one(ctx: &Ctx) -> RunResult {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::TrashTopDeck {
                    player: ctx.controller,
                    n: 1,
                },
            ]))
        }
        static MILLER: CardDef = CardDef {
            number: "T-MILLER",
            name: "Miller",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| mill_one(ctx),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MILLER, &IMPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-MILLER"]));
        g.players[0].trash = vec!["T-IMP".into()]; // an Impmon to recur
        g.players[0].deck = vec!["EX2-044".into()]; // milled → self reactor
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        // gate yes
        let mut r = e.answer_choice(Answer::Indices(vec![0])); // pick the Impmon
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-IMP".to_string()]),
            "Impmon played from trash"
        );
    }
}
