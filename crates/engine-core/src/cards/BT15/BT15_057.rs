//! BT15-057 Numemon (X Antibody)（ヌメモンX抗体） — Digimon / Black / Lv.4 / DP 2000 / play 3 /
//!   digivolve Black 2 from Lv.3 / Champion / Virus / [Mollusk]/[X Antibody].
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.4 w/[Numemon] in name w/o [X Antibody] trait: Cost 0
//! [Effect]
//!   [All Turns] While [Numemon] or [X Antibody] is in this Digimon's digivolution cards, it gains
//!     "[On Deletion] You may play 1 Digimon card with [Numemon] in its name from your trash without
//!     paying the cost."
//! [Inherited]
//!   [On Deletion] You may play 1 Digimon card with [Numemon] in its name from your trash without
//!     paying the cost.
//! [Security] (none)
//!
//! References: Q1827, Q1834, §15-8-2, §2-3-1-2, §4-3-2.

use crate::card_query::catalog::bt15_057 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_057::PLAY_GATE;

/// "a Digimon card with [Numemon] in its name" (name-contains, alias-aware).
fn numemon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
}

/// Whether `c` satisfies "[Numemon] or [X Antibody]" — a [Numemon] name or the NAME [X Antibody].
/// "[X Antibody]" is a §2-3-1-2 exact NAME reference: Q1827/Q1834 answer this exact idiom with
/// "having a card with [X Antibody] in its traits doesn't count", so the [X-Antibody] TRAIT is NOT a
/// match; BT9-109, the Option literally named [X Antibody], is.
/// BOTH brackets are bare, so BOTH are §2-3-1-2 exact names — Q1827 answers this
/// idiom as "a card whose name IS EITHER [Numemon] OR [X Antibody]", one ruling covering the
/// pair. Contrast the SDC line (名称に…を含み) and the granted play candidate (名称に…を含む), both of which stay substring reads.
fn numemon_or_x(ctx: &Ctx, c: &CardId) -> bool {
    ctx.registry
        .get(c)
        .is_some_and(|d| query::PRINTED_2.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d))
}

/// Shared `[On Deletion]` body: you may play 1 [Numemon] Digimon from your trash for free.
fn on_deletion_play_numemon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], numemon_digimon, &PLAY_GATE)
}

/// The named under-card condition applies at both the printed and added timings.
fn top_on_deletion(ctx: &ActivationCtx) -> RunResult {
    let enabled = if let Some(iid) = ctx.self_iid.clone() {
        name_in_under_cards(
            ctx,
            iid.clone(),
            &crate::card_query::catalog::bt15_057::PRINTED_2,
        ) || name_in_under_cards(
            ctx,
            iid,
            &crate::card_query::catalog::bt15_057::NAME_EXACT_X_ANTIBODY,
        )
    } else if let Some(Deletion {
        digivolution_cards, ..
    }) = ctx.event.single_deletion()
    {
        digivolution_cards.iter().any(|c| numemon_or_x(ctx, c))
    } else {
        false
    };
    if !enabled {
        return Ok(Outcome::Nothing);
    }
    on_deletion_play_numemon(ctx)
}

/// N10 pred: "Lv.4 … w/o [X Antibody] trait" — the level + NEGATIVE-trait half of the special line
/// (the name half rides `from_name_contains`). Canonical trait spelling is HYPHENATED "X-Antibody".
fn lv4_without_x_antibody(d: &LiveCard<'_>) -> bool {
    d.is_level(4) && !crate::card_query::catalog::bt15_057::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "BT15-057",
    name: "ヌメモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: Some("ヌメモン"),
        from_pred: Some(lv4_without_x_antibody),
        cost: 0,
        condition: |_| true,
    }],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 Digimon card with [Numemon] in its name from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、名称に「ヌメモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張名稱包含「鼻涕獸」的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张名称中包含“鼻涕兽”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] While [Numemon] or [X Antibody] is in this Digimon's digivolution cards, it gains \"[On Deletion] You may play 1 Digimon card with [Numemon] in its name from your trash without paying the cost.\"",
                "【お互いのターン】このデジモンの進化元に「ヌメモン」/「X抗体」がある間、このデジモンは「【消滅時】自分のトラッシュから、名称に「ヌメモン」を含むデジモンカード1枚をコストを支払わずに登場できる。」の効果を得る。",
                "【雙方回合】在此數碼寶貝的進化元中有「鼻涕獸」/「X抗體」時，此數碼寶貝獲得「【消滅時】從我方廢卡區中，1張名稱包含「鼻涕獸」的數碼寶貝卡不需耗費消耗值即可登場。」的效果。",
                "【双方的回合】此数码宝贝的进化源中存在“鼻涕兽”/“X抗体”的期间，此数码宝贝获得“【消灭时】可以从我方的废弃区中，不支付费用登场1张名称中包含“鼻涕兽”的数码宝贝卡牌。”效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| top_on_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_numemon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NUMEMON: CardDef = CardDef {
        number: "T-NUM",
        name: "ヌメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // p0's deleter (deletes iid 5).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(5),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A [Numemon] digivolution card under Numemon (X) → the gained [On Deletion] is live: when
    // deleted, may play a [Numemon] from trash for free.
    #[test]
    fn gained_on_deletion_plays_numemon_from_trash() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &BASE3, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-DEL"])); // p0 deleter (targets iid 5)
        g.players[0].battle.push(inst(5, &["T-NUM", "BT15-057"])); // [Numemon] under the top
        g.players[0].trash = vec!["T-NUM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NUM")),
            "the [On Deletion] played a [Numemon] from the trash for free"
        );
    }

    // 「名称に「ヌメモン」を含む」 (§2-3-1-3): PlatinumNumemon is a candidate for the granted play.
    #[test]
    fn gained_on_deletion_plays_a_name_that_contains_numemon() {
        static PLATINUM: CardDef = CardDef {
            number: "T-PNUM",
            name: "プラチナヌメモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NUMEMON, &PLATINUM, &BASE3, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].battle.push(inst(5, &["T-NUM", "BT15-057"]));
        g.players[0].trash = vec!["T-PNUM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PNUM")),
            "a name containing [Numemon] is a candidate (§2-3-1-3)"
        );
    }

    // BT9-109's shape: an Option NAMED [X Antibody] with no [X-Antibody] trait (Q1827).
    static XAB_OPTION: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // The inverse fixture: the [X-Antibody] TRAIT under a name matching NEITHER bracket.
    static XTRAIT3: CardDef = CardDef {
        number: "T-XT3",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    // §2-3-1-2 / Q1827: a digivolution card NAMED [X Antibody] satisfies the gate.
    #[test]
    fn gained_on_deletion_fires_with_named_x_antibody_under() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &XAB_OPTION, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].battle.push(inst(5, &["T-XAB", "BT15-057"]));
        g.players[0].trash = vec!["T-NUM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NUM")),
            "a digivolution card NAMED [X Antibody] → the gained [On Deletion] fired"
        );
    }

    // Q1827/Q1834: a digivolution card with only the [X-Antibody] TRAIT does NOT satisfy the gate,
    // and neither does the dying top card itself (§4-3-2) — so nothing is played.
    #[test]
    fn gained_on_deletion_skipped_for_x_antibody_trait_only_under() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &XTRAIT3, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].battle.push(inst(5, &["T-XT3", "BT15-057"])); // TRAIT only, name "Traitmon"
        g.players[0].trash = vec!["T-NUM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        // The deletion did happen — so the [On Deletion] window really opened.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "Numemon (X) was deleted"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NUM")),
            "the [X-Antibody] TRAIT is not the NAME [X Antibody] → nothing played"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-NUM"),
            "the [Numemon] stayed in the trash"
        );
    }

    // Own-name half: "[Numemon]" in the GATE is printed BARE, so it is a §2-3-1-2 EXACT
    // name (unlike the SDC line and the granted play candidate, which print 名称に…を含む and stay
    // substring reads). A buried copy of THIS card is named "Numemon (X Antibody)" — it CONTAINS
    // [Numemon] without being named it, so it satisfies neither bracket.
    #[test]
    fn gained_on_deletion_skipped_for_a_buried_lookalike_name() {
        // A card whose name merely CONTAINS [Numemon], with no §2-3-1-4 alias of its own.
        // (This card's own `also_named: ["ヌメモン"]` is deliberately NOT used here — see the
        // pool-wide alias question raised in review; this test pins the predicate, not that field.)
        static LOOKALIKE: CardDef = CardDef {
            number: "T-NUMX",
            name: "ヌメモン X",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NUMEMON, &LOOKALIKE, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        // The lookalike is the DIGIVOLUTION card under the dying top.
        g.players[0].battle.push(inst(5, &["T-NUMX", "BT15-057"]));
        g.players[0].trash = vec!["T-NUM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the run drained");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the host was deleted — so the [On Deletion] window really opened"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-NUM"),
            "a buried name that merely CONTAINS [Numemon] is not named it → nothing played"
        );
    }

    static HOST: CardDef = CardDef {
        number: "T-HOST57",
        name: "Hostmon57",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // p0's deleter (deletes iid 5, the HOST carrier).
    static DELETER2: CardDef = CardDef {
        number: "T-DEL2",
        name: "Deletermon2",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(5),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Inherited `[On Deletion]`: Numemon (X) BURIED under a host — its unconditional gained-effect
    // still fires when the HOST is deleted (whole-stack deletion).
    #[test]
    fn inherited_on_deletion_plays_numemon_from_trash() {
        let reg = Registry::new(vec![&CARD, &NUMEMON, &HOST, &DELETER2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-DEL2"]));
        g.players[0].battle.push(inst(5, &["BT15-057", "T-HOST57"]));
        g.players[0].trash = vec!["T-NUM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NUM")),
            "the inherited [On Deletion] played a [Numemon] from the trash for free"
        );
    }

    // digivolve shape: the printed Black Lv.3 cost-2 line, plus the special Lv.4 [Numemon] cost-0
    // line — which lives in `conditional_digivolve_from` because `DigivolveReq` only ANDs criteria
    // and cannot express "w/o [X Antibody] trait".
    #[test]
    fn digivolve_lines() {
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        let c = &CARD.conditional_digivolve_from[0];
        assert_eq!((c.from_name_contains, c.cost), (Some("ヌメモン"), 0));
        assert!(
            c.from_pred.is_some(),
            "the X-Antibody exclusion rides from_pred"
        );
        // canonical trait is the hyphen form.
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
        // The printed face carries no 〈ルール〉名称:「Numemon」としても扱う line, so the
        // "(X Antibody)" suffix does NOT make this card also named [Numemon] — §2-3-1-4 covers
        // only ACE. The two reads stay split, which is exactly why this card's own special
        // digivolution line has to exclude the X-Antibody form by TRAIT: a name-CONTAINS
        // read still catches it.
        assert!(!crate::test_name_is(&CARD, "ヌメモン"));
        assert!(crate::test_name_contains(&CARD, "ヌメモン"));
    }
    /// The special line prints "w/o [X Antibody] trait", and the FIRST card that clause
    /// excludes is this one — same level, a [Numemon] name, and it carries [X-Antibody] itself. It had been
    /// written as `DigivolveReq { name, level }` on the claim that no printed source would ever
    /// fall in the gap; a second copy of this very card always did.
    ///
    /// Both fixtures are off-colour/off-level for the printed line, so only the special line can
    /// accept them.
    #[test]
    fn its_own_x_antibody_form_cannot_use_the_no_x_antibody_line() {
        static PLAIN: CardDef = CardDef {
            number: "T-P394",
            name: "Chromeヌメモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            traits: &[crate::TypeTrait::MOLLUSK],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT15-057"])); // a second copy of THIS card
        g.players[0].battle.push(inst(2, &["T-P394"])); // the same shape without [X-Antibody]
        g.players[0].hand = vec!["BT15-057".into()];
        g.players[0].deck = vec!["T-P394".into(), "T-P394".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "the source WITHOUT the [X-Antibody] trait satisfies the special line"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "this card's own [X Antibody] form is exactly what \"w/o [X Antibody] trait\" excludes"
        );
        // Drive it: the special line is not just legal, it RESOLVES — the digivolution completes at
        // the printed cost with the non-[X Antibody] source.
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT15-057"),
            "the special line completed the digivolution"
        );
        assert_eq!(before - c.memory, 0, "at the special line's printed cost");
    }
}
