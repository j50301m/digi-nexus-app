//! EX8-061 MarineDevimon（マリンデビモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Aquabeast]/[DS].
//! Digivolve: Purple Lv.4: Cost 3.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.4 w/[DS] trait: Cost 3.
//! [Effect]
//!   ＜Scapegoat＞
//!   [When Attacking] [Once Per Turn] If you have 1 or more memory, you may play 1 level 4 or lower
//!     Digimon card with the [DS], [Mollusk] or [Crustacean] trait from your trash without paying the
//!     cost.
//! [Inherited]
//!   [On Deletion] You may play 1 level 4 or lower Digimon card with the [DS], [Mollusk] or
//!     [Crustacean] trait from your trash without paying the cost.
//! [Security] (none)
//! Q&A:
//!   Q3945 — "if you have 1 or more memory" = the memory gauge is at 1 or further to YOUR (left) side.
//!   Q3946/Q3947 — the play target is 1 Lv≤4 Digimon with the [DS] OR [Mollusk] OR [Crustacean] trait.
//!
//! - digivolve: printed Purple Lv.4 cost-3 line PLUS the trait line "Lv.4 w/[DS] trait: Cost 3"
//!   (trait-scoped, no colour gate — the SDC `traits` slot).
//! - printed ＜Scapegoat＞ (§16-32): the card's OWN keyword → `Property::Scapegoat` in `properties`.
//! - effect[0] `[When Attacking][Once Per Turn]`: gate on "you have 1 or more memory" (Q3945 —
//!   `ctx.memory_for(controller) >= 1`), then the standard "you may play 1 Lv≤4 [DS]/[Mollusk]/
//!   [Crustacean] Digimon from your trash free" (`play_one_card_from_zones_gated` over `Zone::Trash`).
//! - inherited `[On Deletion]`: the same "you may play 1 Lv≤4 [DS]/[Mollusk]/[Crustacean] Digimon from
//!   your trash free" (no memory gate). Same predicate + helper.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_061::PLAY_ATK_GATE;
use crate::decision::prompt::catalog::ex8_061::PLAY_DEL_GATE;

/// A Lv≤4 Digimon card with the [DS], [Mollusk] or [Crustacean] trait (Q3946/Q3947).
fn ds_mollusk_crustacean_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::ex8_061::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex8_061::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::ex8_061::TRAIT_EXACT_3.matches(&d))
}

/// `[When Attacking][Once Per Turn]`: if you have ≥1 memory, you may play 1 Lv≤4
/// [DS]/[Mollusk]/[Crustacean] Digimon from your trash free.
fn when_attacking_play(ctx: &ActivationCtx) -> RunResult {
    if ctx.memory_for(ctx.controller) < 1 {
        return Ok(Outcome::Nothing); // "If you have 1 or more memory" (Q3945)
    }
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        ds_mollusk_crustacean_le4,
        &PLAY_ATK_GATE,
    )
}

/// Inherited `[On Deletion]`: you may play 1 Lv≤4 [DS]/[Mollusk]/[Crustacean] Digimon from trash free.
fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        ds_mollusk_crustacean_le4,
        &PLAY_DEL_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX8-061",
    name: "マリンデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[DS] trait: Cost 3 (trait-scoped, no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AQUABEAST, crate::TypeTrait::DS],
    properties: &[Property::Scapegoat],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If you have 1 or more memory, you may play 1 level 4 or lower Digimon card with the [DS], [Mollusk] or [Crustacean] trait from your trash without paying the cost.",
                "【アタック時】[ターンに1回]メモリーが1以上なら、自分のトラッシュから、特徴に「DS」/「軟体型」/「甲殻類型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】［每回合1次］若記憶體在1以上，從我方廢卡區中，1張擁有「DS」/「軟體型」/「甲殼類型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】[每回合1次]若内存值为1或更多，则可以从我方的废弃区中，不支付费用登场1张拥有“DS”/“软体型”/“甲壳类型”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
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
                "[On Deletion] You may play 1 level 4 or lower Digimon card with the [DS], [Mollusk] or [Crustacean] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「DS」/「軟体型」/「甲殻類型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「DS」/「軟體型」/「甲殼類型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“DS”/“软体型”/“甲壳类型”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 [DS] Digimon in the trash (the play target).
    static DS4: CardDef = CardDef {
        number: "T-DS4",
        name: "Ds4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A Lv.5 [DS] Digimon (level > 4 → NOT a candidate).
    static DS5: CardDef = CardDef {
        number: "T-DS5",
        name: "Ds5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A Lv.4 base MarineDevimon digivolves over (the SDC line + INHERITED live under a top).
    static DS4BASE: CardDef = CardDef {
        number: "T-DS4B",
        name: "Ds4basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A Lv.6 top so MarineDevimon's INHERITED [On Deletion] is live (under-card).
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter that deletes iid 1 (Cause::Effect → fires [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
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
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn play_predicate() {
        assert!(ds_mollusk_crustacean_le4(LiveCard::loose(&DS4)));
        assert!(
            !ds_mollusk_crustacean_le4(LiveCard::loose(&DS5)),
            "Lv.5 fails the ≤4 gate"
        );
    }

    // [When Attacking] with ≥1 memory: play a Lv≤4 [DS] from trash free. Driven through the engine.
    // Revert-sensitive: without the body the [DS] stays in trash.
    #[test]
    fn when_attacking_plays_ds4_with_memory() {
        let reg = Registry::new(vec![&CARD, &DS4, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2; // p0 has 2 memory (≥1)
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-061"]));
        g.players[0].trash = vec!["T-DS4".into()];
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DS4")),
            "the Lv≤4 [DS] was played free from the trash"
        );
    }

    // [When Attacking] with 0 memory: the "≥1 memory" gate is off → no play offered.
    #[test]
    fn no_play_without_memory() {
        let reg = Registry::new(vec![&CARD, &DS4, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0; // p0 has 0 memory
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-061"]));
        g.players[0].trash = vec!["T-DS4".into()];
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-DS4"),
            "0 memory → the [DS] stays in the trash (clause off)"
        );
    }

    // Inherited [On Deletion]: MarineDevimon (as a dv card under a top) deleted by an effect → you may
    // play a Lv≤4 [DS] from trash free.
    #[test]
    fn inherited_on_deletion_plays_ds4() {
        let reg = Registry::new(vec![&CARD, &DS4BASE, &TOP6, &DS4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn so p1 activates the deleter
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 40;
        // MarineDevimon buried under a Lv.6 top (INHERITED box live).
        g.players[0]
            .battle
            .push(inst(1, &["T-DS4B", "EX8-061", "T-TOP6"]));
        g.players[0].trash = vec!["T-DS4".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DS4")),
            "the inherited [On Deletion] played the Lv≤4 [DS] from trash for free"
        );
    }
}
