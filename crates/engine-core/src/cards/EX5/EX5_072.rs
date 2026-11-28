//! EX5-072 Holy Beasts Great Cardinal Positions（聖獣太極陣） — White Option, play cost 12, [Four Sovereigns].
//! [Effect]
//!   While you have a Digimon with the [Deva] or [Four Sovereigns] trait, you may ignore this card's
//!     color requirements.
//!   When this card would be used, reduce the cost by 1 for each [Deva] or [Four Sovereigns] trait
//!     card with a different name in your trash.
//!   [Main] You may play 1 Digimon card with [Fanglongmon] in its name from your hand without paying
//!     the cost.
//! [Security] Return 1 card with [Fanglongmon] in its name from your trash to the hand. Then, add this
//!   card to the hand.
//! [Inherited] (none)
//! Q&A: Q3685 — the "reduce the cost … for each … card with a different name in your trash" does NOT
//!   count THIS card itself.
//!
//! - colour waiver (A6 `color_waiver`): live while the controller controls a field Digimon whose top
//!   has the [Deva] or [Four Sovereigns] trait.
//! - `When::WouldBeUsed` (`ActiveAt::IncomingOptionUse`, the BT21-093 automatic-reduction idiom): the poll scans
//!   ONLY this used card's own off-field box (`would_be_used_on_card_responders`), so no self-card /
//!   player guard is needed. Reduction = the number of DISTINCT names among [Deva]/[Four Sovereigns]
//!   trait cards in the controller's trash, EXCLUDING this card's own name (Q3685 — "does not include
//!   this card itself"; "with a different name" = distinct names, no double-count of same-named
//!   copies). `Outcome::Prevent { cost_sequence: [], replace: Replace::ReduceUseCost(n) }`; n == 0 → no window.
//! - `[Main]` (`ActiveAt::Hand`): optional gated free play of 1 [Fanglongmon]-name Digimon from hand
//!   (`common::play_one_card_from_zones_gated`).
//! - `[Security]`: return 1 [Fanglongmon]-name card from the trash to hand (MANDATORY when a target
//!   exists — no "may"; `Op::MoveToHand{Trash}`), then `Op::ReturnThisSecurityCard` adds THIS security
//!   card to the owner's hand.

use crate::card_query::catalog::ex5_072 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_072::PLAY_GATE;
use crate::decision::prompt::catalog::ex5_072::RETURN_PICK;

/// "While you have a Digimon with the [Deva] or [Four Sovereigns] trait" (own board only).
fn deva_or_foursov_waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        crate::card_query::catalog::ex5_072::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_072::TRAIT_EXACT_2.matches(&d)
    })
}

/// A Digimon card whose name contains [Fanglongmon] (the `[Main]` play pool).
fn fanglongmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
}

/// A card whose name contains [Fanglongmon] (the `[Security]` trash-return pool — any card type).
fn fanglongmon_named(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// `When::WouldBeUsed`: −1 per DISTINCT-named [Deva]/[Four Sovereigns] card in your trash (Q3685:
/// this card's own name is excluded).
fn would_be_used(ctx: &Ctx) -> RunResult {
    let mut names: Vec<crate::NameIdentity<'static>> = Vec::new();
    for c in ctx.game.trash(ctx.controller) {
        let Some(d) = ctx.registry.get(c) else {
            continue;
        };
        if !(crate::card_query::catalog::ex5_072::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_072::TRAIT_EXACT_2.matches(&d))
        {
            continue;
        }
        if ctx.matches_source_name(&d) {
            continue; // Q3685: exclude this card itself (by name/alias).
        }
        // "different names" compared as name IDENTITIES (完全同一名称).
        let key = d.name_identity();
        if !names.contains(&key) {
            names.push(key);
        }
    }
    let n = i32::try_from(names.len()).unwrap_or(i32::MAX);
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceUseCost(n)))
}

/// `[Main]`: optionally play 1 [Fanglongmon]-name Digimon from hand for free.
fn main_play_fanglongmon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], fanglongmon_digimon, &PLAY_GATE)
}

/// `[Security]`: return 1 [Fanglongmon]-name card from the trash to hand, then add this card to hand.
fn security(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    {
        let cands: Vec<(usize, CardId)> = ctx
            .game
            .trash(ctx.controller)
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(fanglongmon_named))
            .map(|(i, c)| (i, c.clone()))
            .collect();
        if !cands.is_empty() {
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            if let Some(&(idx, _)) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
                .first()
                .and_then(|&j| cands.get(j))
            {
                ops.push(Op::MoveToHand {
                    player: ctx.controller,
                    zone: CardZone::Trash,
                    indices: vec![idx],
                });
            }
        }
    }
    // "Then, add this card to the hand." (the security card itself → owner's hand).
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-072",
    name: "聖獣太極陣",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(12),
    traits: &[crate::TypeTrait::FOUR_SOVEREIGNS],
    color_waiver: Some(deva_or_foursov_waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may play 1 Digimon card with [Fanglongmon] in its name from your hand without paying the cost.",
                "【メイン】自分の手札から、名称に「ファンロンモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "【主要】從我方手牌中，1張名稱包含「黃龍獸」的數碼寶貝卡不需耗費消耗值即可登場。",
                "【主要】可以从我方的手牌中，不支付费用登场1张名称中包含“黄龙兽”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be used, reduce the cost by 1 for each [Deva] or [Four Sovereigns] trait card with a different name in your trash.",
                "このカードを使用するとき、自分のトラッシュの特徴に「デーヴァ」/「四聖獣」を持つ、名称の異なるカード1枚ごとに、支払う使用コスト-1。",
                "使用此張卡片時，我方廢卡區中每有1張擁有「十二神將」/「四聖獸」特徵、名稱不同的卡片，耗費消耗值-1。",
                "当将要使用此卡牌时，我方废弃区中每有1张拥有“十二神将”/“四圣兽”特征且名称不同的卡牌，需支付的费用-1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Return 1 card with [Fanglongmon] in its name from your trash to the hand. Then, add this card to the hand.",
                "【セキュリティ】自分のトラッシュから、名称に「ファンロンモン」を含むカード1枚を手札に戻す。その後、このカードを手札に加える。",
                "【安全區】從我方廢卡區中，將1張名稱包含「黃龍獸」的卡片放回手牌。之後，將這張卡片加入手牌。",
                "【安防】从我方的废弃区中，将1张名称中包含“黄龙兽”的卡牌放回到手牌中。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::incoming_option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_be_used(ctx),
        }),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_play_fanglongmon(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static INDRAMON: CardDef = CardDef {
        number: "T-INDRA",
        name: "インダラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
        ..CardDef::EMPTY
    };
    static SANDIRAMON: CardDef = CardDef {
        number: "T-SANDI",
        name: "サンティラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
        ..CardDef::EMPTY
    };
    static BAIHUMON: CardDef = CardDef {
        number: "T-BAIHU",
        name: "バイフーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(7),
        traits: &[
            crate::TypeTrait::HOLY_BEAST,
            crate::TypeTrait::FOUR_SOVEREIGNS,
        ],
        ..CardDef::EMPTY
    };
    static FANGLONG: CardDef = CardDef {
        number: "T-FANG",
        name: "ファンロンモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        traits: &[crate::TypeTrait::GOD_BEAST],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The use cost drops by the count of DISTINCT-named [Deva]/[Four Sov] cards in the trash: 2
    // Indramon + 1 Sandiramon + 1 Baihumon (Four Sov) → 3 distinct names → cost 12 − 3 = 9. The
    // colour waiver (a [Four Sovereigns] Baihumon on the field) lets the White use through, and the
    // [Main] plays the Fanglongmon from hand for free.
    #[test]
    fn use_cost_reduced_by_distinct_trait_names_then_plays_fanglongmon() {
        let reg = Registry::new(vec![
            &CARD,
            &INDRAMON,
            &SANDIRAMON,
            &BAIHUMON,
            &FANGLONG,
            &PLAIN,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BAIHU"])); // Four Sov → enables the waiver + a distinct name
        g.players[0].hand = vec!["EX5-072".into(), "T-FANG".into()];
        // trash: Indramon×2, Sandiramon×1, Baihumon×1 → distinct = {Indramon, Sandiramon, Baihumon} = 3.
        g.players[0].trash = vec![
            "T-INDRA".into(),
            "T-INDRA".into(),
            "T-SANDI".into(),
            "T-BAIHU".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play the Fanglongmon
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 9, "cost 12 − 3 distinct names = 9 paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-FANG".to_string()]),
            "the [Fanglongmon] Digimon entered for free"
        );
    }

    // Q3685 / distinctness: a trashed copy of THIS card's own name does NOT contribute, and same-named
    // copies count once. Driven pure to assert the exact reduction.
    #[test]
    fn distinct_count_excludes_self_and_dedups_q3685() {
        let reg = Registry::new(vec![&CARD, &INDRAMON, &SANDIRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        // trash has a copy of THIS card (Four Sov, excluded by Q3685) + 2 Indramon (1 distinct) +
        // 1 Sandiramon → reduction = 2.
        g.players[0].trash = vec![
            "EX5-072".into(),
            "T-INDRA".into(),
            "T-INDRA".into(),
            "T-SANDI".into(),
        ];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX5-072".into()),
            0,
            crate::LiveEvent::WouldBeUsed {
                player: 0,
                card: "EX5-072".into(),
            },
            When::WouldBeUsed,
            None,
            None,
            None,
            &[],
            0,
        )
        .test_with_rules_source(CARD.number);
        match would_be_used(&ctx).expect("no pause") {
            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                cost_sequence: cost,
                replace,
            }) => {
                assert!(cost.is_empty(), "no cost to pay");
                assert!(
                    matches!(replace, crate::ReplaceData::ReduceUseCost(2)),
                    "2 distinct names (self-copy excluded, Indramon deduped), got {replace:?}"
                );
            }
            other => panic!("expected a reduction, got {other:?}"),
        }
    }

    // [Security]: return 1 [Fanglongmon]-name card from the trash to hand, then add this card to hand.
    #[test]
    fn security_returns_fanglongmon_and_adds_self() {
        let reg = Registry::new(vec![&CARD, &FANGLONG, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-PLAIN"])); // p0 attacks p1's security
        g.players[1].trash = vec!["T-PLAIN".into(), "T-FANG".into()]; // a [Fanglongmon] to return
        g.players[1].security = vec!["EX5-072".into()]; // face-down; the check reveals it
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-FANG"),
            "the [Fanglongmon] returned to hand"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "EX5-072"),
            "this card was added to hand (not trashed)"
        );
        assert!(
            !c.players[1].trash.iter().any(|x| x == "EX5-072"),
            "…so it is not in the trash"
        );
    }

    // 完全同一名称 (PDF-02): two cards printing 「ハックモン」 are DIFFERENT names when one has the
    // 特徴「アプモン」 and the other does not, so "different names" counts them twice. Keying the
    // set by `def.name` counts them once.
    #[test]
    fn two_families_of_one_collision_name_are_two_different_names() {
        static HUCK_PLAIN: CardDef = CardDef {
            number: "T-HKP",
            name: "ハックモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::DEVA],
            ..CardDef::EMPTY
        };
        static HUCK_APPMON: CardDef = CardDef {
            number: "T-HKA",
            name: "ハックモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::DEVA, crate::TypeTrait::APPMON],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HUCK_PLAIN, &HUCK_APPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        g.players[0].trash = vec!["T-HKP".into(), "T-HKA".into()];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX5-072".into()),
            0,
            crate::LiveEvent::WouldBeUsed {
                player: 0,
                card: "EX5-072".into(),
            },
            When::WouldBeUsed,
            None,
            None,
            None,
            &[],
            0,
        )
        .test_with_rules_source(CARD.number);
        match would_be_used(&ctx).expect("no pause") {
            crate::OutcomeData::Prevent(crate::PendingReplacementData { replace, .. }) => assert!(
                matches!(replace, crate::ReplaceData::ReduceUseCost(2)),
                "the [Appmon] and non-[Appmon] 「ハックモン」 are two different names, got {replace:?}"
            ),
            other => panic!("expected a reduction, got {other:?}"),
        }
    }

    // §2-3-1-4 / Q3824: an ACE card's name IS the name without the ACE, so 「スーツェーモン」
    // (BT8-019) and 「スーツェーモンACE」 (EX5-013) are ONE name and the reduction counts them
    // once. Keying the set on `def.name` counts two.
    #[test]
    fn an_ace_copy_and_its_base_are_one_name() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt8_019::CARD,
            &crate::cards::card_ex5_013::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        g.players[0].trash = vec!["BT8-019".into(), "EX5-013".into()];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX5-072".into()),
            0,
            crate::LiveEvent::WouldBeUsed {
                player: 0,
                card: "EX5-072".into(),
            },
            When::WouldBeUsed,
            None,
            None,
            None,
            &[],
            0,
        )
        .test_with_rules_source(CARD.number);
        match would_be_used(&ctx).expect("no pause") {
            crate::OutcomeData::Prevent(crate::PendingReplacementData { replace, .. }) => assert!(
                matches!(replace, crate::ReplaceData::ReduceUseCost(1)),
                "the ACE copy shares its base name, got {replace:?}"
            ),
            other => panic!("expected a reduction, got {other:?}"),
        }
    }
}
