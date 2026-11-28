//! BT24-073 SkullSatamon（スカルサタモン） — Digimon / Purple / Lv.5 / DP 8000 / play 8 / Ultimate / Virus /
//!   [Undead] / (Rule) Trait: Has [Fallen Angel] Type.
//! Digivolve: Purple Lv.4: Cost 3.
//! [Effect]
//!   ＜Blocker＞
//!   [When Digivolving] [On Deletion] If your opponent has 10 or fewer cards in their trash,
//!     trash the top 3 cards of both players' decks. Then, if your opponent has 10 or more cards
//!     in their trash, you may play 1 level 4 or lower [Evil] or [Fallen Angel] trait Digimon card
//!     from your trash without paying the cost.
//! [Inherited] [When Attacking] [Once Per Turn] This Digimon gains ＜Security A. +1＞ for the
//!   turn. If your opponent has 10 or fewer cards in their trash, instead trash the top 2 cards of
//!   both players' decks.
//! [Security] (none)
//! Q&A: Q5649 — opp trash 7: mill 3, THEN the after-"then" half still processes.
//!   Q5650 — opp trash 11: no mill, the after-"then" half STILL processes (independent gates).
//!   Q5651 — "instead" = the replacement processing REPLACES the standard one.
//!
//! - inherited `[When Attacking][OPT]`: an in-run "instead" branch (Q5651) — opp trash ≤ 10 ⇒
//!   ONLY the 2-card double mill; otherwise ONLY the ＜Security A. +1＞ self-grant.
//!
//! References: §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_073::PLAY_PICK;

/// "level 4 or lower [Evil] or [Fallen Angel] trait Digimon card" — the free-play candidate.
fn evil_or_fallen_angel_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt24_073::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt24_073::TRAIT_EXACT_2.matches(&d))
}

/// `[When Digivolving]`/`[On Deletion]`: conditional double mill, then the post-mill-gated free
/// play from the trash as it then stands.
fn digivolving_or_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    if ctx.game.trash_len(opp) > 10 {
        // No mill: the "then" is judged on the trash piles as they stand (Q5650 — an unmilled 11
        // still qualifies).
        return then_play_from_trash(ctx);
    }
    // "trash the top 3 cards of both players' decks." — step 1.
    Ok(Outcome::then_sequence(
        vec![
            Op::TrashTopDeck { player: opp, n: 3 },
            Op::TrashTopDeck { player: p, n: 3 },
        ],
        |ctx, _applied| then_play_from_trash(ctx),
    ))
}

/// "Then, if your opponent has 10 or more cards in their trash, you may play 1 level 4 or lower
/// [Evil]/[Fallen Angel] Digimon card from your trash without paying the cost." — both the opponent's
/// trash count (Q5649: 7 + 3 = 10 qualifies) and your own play pool are read on the piles as they
/// stand after the mill (§15-8-3-7), so a deck that ran out mid-mill contributes only what it had.
fn then_play_from_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    if ctx.game.trash_len(opp) < 10 {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(evil_or_fallen_angel_le4))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((index, _)) = ctx
        .for_play(
            p,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
        )?
        .first()
        .and_then(|&j| cands.get(j).cloned())
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: p,
        zone: Zone::Trash,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

/// Inherited `[When Attacking][Once Per Turn]`: ＜Security A. +1＞ for the turn — but at opp-trash
/// ≤ 10, INSTEAD mill the top 2 of both decks (Q5651 replacement).
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    let opp_trash = ctx.game.trash_len(opp);
    if opp_trash <= 10 {
        return Ok(Outcome::Sequence(vec![
            Op::TrashTopDeck { player: opp, n: 2 },
            Op::TrashTopDeck { player: p, n: 2 },
        ]));
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-073",
    name: "スカルサタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNDEAD],
    rule_traits: &["堕天使型"],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [On Deletion]",
                "【進化時】【消滅時】",
                "【進化時】【消滅時】",
                "【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [On Deletion] If your opponent has 10 or fewer cards in their trash, trash the top 3 cards of both players' decks. Then, if your opponent has 10 or more cards in their trash, you may play 1 level 4 or lower [Evil] or [Fallen Angel] trait Digimon card from your trash without paying the cost.",
                "【進化時】【消滅時】相手のトラッシュが10枚以下なら、お互いのデッキの上から3枚破棄する。その後、相手のトラッシュが10枚以上なら、自分のトラッシュから、特徴に「小悪魔型」/「堕天使型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】【消滅時】若對方廢卡區的卡片10張以下，從雙方卡組最上面廢除3張卡片。之後，若對方廢卡區的卡片10張以上，從我方廢卡區中，1張擁有「小惡魔型」/「墮天使型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】【消灭时】若对方废弃区中的卡牌不多于10张，则丢弃双方卡组最上方的3张卡牌。此后，若对方废弃区中有10张或更多的卡牌，则可以从我方的废弃区中，不支付费用登场1张拥有“小恶魔型”/“堕天使型”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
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
                "[When Attacking] [Once Per Turn] This Digimon gains ＜Security A. +1＞ for the turn. If your opponent has 10 or fewer cards in their trash, instead trash the top 2 cards of both players' decks.",
                "【アタック時】[ターンに1回]ターン終了まで、このデジモンは≪Sアタック+1≫を得る。相手のトラッシュが10枚以下なら、代わりにお互いのデッキの上から2枚破棄する。",
                "【攻擊時】［每回合1次］在回合結束前，此數碼寶貝獲得《S攻擊+1》。若對方廢卡區的卡片10張以下，則替換成從雙方卡組最上面廢除2張卡片。",
                "【攻击时】[每回合1次]直到回合结束为止，此数码宝贝获得《安防攻击+1》效果。若对方废弃区中的卡牌不多于10张，则改为丢弃双方卡组最上方的2张卡牌。",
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
                run: |ctx| digivolving_or_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| digivolving_or_deletion(ctx),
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

    static P4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EVIL4: CardDef = CardDef {
        number: "T-EVIL4",
        name: "Evil4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::EVIL],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A p1 [Main] driver deleting the fixed iid 1 by effect (the [On Deletion] driver).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert_eq!(CARD.rule_traits, ["堕天使型"], "(Rule) trait");
    }

    // Q5649: opp trash 8 → mill 3 (both) → 11 ≥ 10 → the free play is offered and resolves.
    #[test]
    fn digivolving_mills_then_post_mill_gate_plays() {
        let reg = Registry::new(vec![&CARD, &P4, &EVIL4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-P4"]));
        g.players[0].hand = vec!["BT24-073".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5]; // §8-1-3 draw + own 3-mill
        g.players[0].trash = vec!["T-EVIL4".into()];
        g.players[1].trash = vec!["T-FILL".into(); 8];
        g.players[1].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, vec!["T-EVIL4".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[1].trash.len(), 8 + 3, "opponent milled 3");
        assert_eq!(c.players[1].deck.len(), 2);
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-EVIL4")),
            "the [Evil] Lv.4 was played from the trash for free"
        );
    }

    // Q5650: opp trash 11 → NO mill, but the after-"then" half still processes.
    #[test]
    fn digivolving_no_mill_above_ten_still_offers_play() {
        let reg = Registry::new(vec![&CARD, &P4, &EVIL4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-P4"]));
        g.players[0].hand = vec!["BT24-073".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[0].trash = vec!["T-EVIL4".into()];
        g.players[1].trash = vec!["T-FILL".into(); 11];
        g.players[1].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[1].trash.len(), 11, "no mill at 11 (> 10)");
        assert_eq!(c.players[1].deck.len(), 5);
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-EVIL4")),
            "the play half is independently gated (Q5650)"
        );
    }

    // Inherited "instead" (Q5651): opp trash ≤ 10 → ONLY the 2-card double mill (no ＜Sec A.＞);
    // opp trash ≥ 11 → ONLY the ＜Security A. +1＞ grant.
    #[test]
    fn inherited_instead_branches() {
        let reg = Registry::new(vec![&CARD, &TOP6, &FILLER]);
        // Branch 1: ≤ 10 → the replacement mill.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-073", "T-TOP6"]));
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].deck = vec!["T-FILL".into(); 4];
        g.players[1].trash = vec!["T-FILL".into(); 5];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "own deck milled 2 (instead-branch)"
        );
        assert_eq!(c.players[1].deck.len(), 2, "opponent deck milled 2");

        // Branch 2: ≥ 11 → the ＜Security A. +1＞ grant (checks 2 security cards in one attack).
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-073", "T-TOP6"]));
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].deck = vec!["T-FILL".into(); 4];
        g.players[1].trash = vec!["T-FILL".into(); 11];
        g.players[1].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 4, "no mill on the keyword branch");
        assert_eq!(
            c.players[1].security.len(),
            1,
            "＜Security A. +1＞ → 2 security cards checked in one attack"
        );
    }

    // Box coverage: [On Deletion] (effect[1], same body as [When Digivolving]) — deleting
    // SkullSatamon at opp-trash 8 mills 3 (both), then the post-mill gate (11 ≥ 10) offers the
    // free play from the (still-present) trash [Evil] card.
    #[test]
    fn on_deletion_mills_then_post_mill_gate_plays() {
        let reg = Registry::new(vec![&CARD, &EVIL4, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-073"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].trash = vec!["T-EVIL4".into()];
        g.players[1].battle.push(inst(20, &["T-FILL"])); // §4-22 red source
        g.players[1].hand = vec!["T-DEL".into()];
        g.players[1].trash = vec!["T-FILL".into(); 8];
        g.players[1].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        // 8 pre-existing + 1 (the used DELETER Option itself, §7) + 3 (the mill) = 12.
        assert_eq!(c.players[1].trash.len(), 8 + 1 + 3, "opponent milled 3");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-EVIL4")),
            "the [Evil] Lv.4 was played from the trash for free"
        );
    }
}
