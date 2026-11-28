//! EX12-041 Thundermon（サンダーボールモン） — Digimon / Yellow·Black / Lv.4 / DP 6000 / play 5 / Champion / Data /
//!   [Mutant]/[ME].
//! Digivolve: Yellow·Black Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[ME] trait: Cost 2.
//! [Effect]
//!   [Main] [Once Per Turn] You may play or use 1 card with the [Mutant] or [ME] trait from your
//!     hand with the cost reduced by 2.
//!   (Rule) Name: Treated as including [Mamemon].
//! [Inherited Effect]
//!   [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A:
//!   Q6801 — two copies can't stack their [Main] discounts on one play/use (inherent: each
//!     activation plays/uses at most one card; effects never merge).
//!
//! - the (Rule) name line = `also_having: &["マメモン"]` (§2-3-4-4 including-form): "[Mamemon] in
//!   name" contains-reads hit this card; bare-bracket exact [Mamemon] reads do NOT (Q1848 family).
//! - effect[0] `[Main]` `[Once Per Turn]` (`When::Main`, the ST23-04 idiom):
//!   `common::gated_play_or_use_discounted` (discount 2), candidates = hand cards with the
//!   [Mutant] or [ME] trait. Declined / no candidate ⇒ `Outcome::Nothing` (OPT not spent).
//! - inherited `[When Attacking]` `[Once Per Turn]`: a MANDATORY pick of 1 opponent Digimon →
//!   -2000 DP `Duration::ThisTurn` (the EX12-038 sibling body).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_041::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex12_041::PLAY_USE_GATE;
use crate::decision::prompt::catalog::ex12_041::PLAY_USE_PICK;

/// "1 card with the [Mutant] or [ME] trait".
fn mutant_or_me(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_041::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex12_041::TRAIT_EXACT_2.matches(&d)
}

/// `[Main]` `[Once Per Turn]`: the discounted play/use. Empty ops ⇒ `Nothing` (OPT not spent).
fn main_play_or_use(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    gated_play_or_use_discounted(
        ctx,
        &mut ops,
        PlayUsePermission::PlayOrUse,
        mutant_or_me,
        2,
        &PLAY_USE_GATE,
        &PLAY_USE_PICK,
    )?;
    if ops.is_empty() {
        Ok(Outcome::Nothing)
    } else {
        Ok(Outcome::Sequence(ops))
    }
}

/// Inherited `[When Attacking]` `[Once Per Turn]`: 1 opponent Digimon gets -2000 DP for the turn.
fn inherited_debuff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon — nothing to debuff
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-041",
    name: "サンダーボールモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24: the printed Yellow·Black Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[ME] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ME"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT, crate::TypeTrait::ME],
    // (Rule) Name: Treated as including [Mamemon] (§A7 alias).
    also_having: &["マメモン"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターン1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターン1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] You may play or use 1 card with the [Mutant] or [ME] trait from your hand with the cost reduced by 2.",
                "【メイン】[ターン1回]自分の手札から、特徴「突然変異型」/「ME」を持つカード1枚を支払うコスト-2で登場/使用できる。",
                "【主要】［每回合1次］從我方手牌中，1張擁有「突然變異型」/「ME」特徵的卡片耗費消耗值-2即可登場/使用。",
                "【主要】[每回合1次]可以从我方的手牌中，以需支付的费用-2登场/使用1张拥有“突然变异型”/“ME”特征的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| main_play_or_use(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [ME]-trait Digimon (play cost 5) — the [Main] discounted-play candidate.
    static ME5: CardDef = CardDef {
        number: "T-ME5",
        name: "Memon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ME],
        ..CardDef::EMPTY
    };
    // A Lv.5 host so the INHERITED box is live (Thundermon buried).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_entered_turn(1)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // (Rule) Name: the §2-3-4-4 including-form — in-name reads hit this card, exact-name reads do not.
    #[test]
    fn rule_name_alias_mamemon() {
        assert_eq!(CARD.also_having, &["マメモン"]);
        assert!(
            !crate::test_name_is(&CARD, "マメモン"),
            "\u{a7}2-3-4-4: including-form never matches a bare-bracket read"
        );
        assert!(
            crate::test_name_contains(&CARD, "マメモン"),
            "\"Mamemon in name\" reference matches"
        );
        assert!(
            !crate::test_name_is(&CARD, "メタルマメモン"),
            "the alias is exactly [Mamemon]"
        );
    }

    // [Main][Once Per Turn]: plays an [ME] hand Digimon with the cost reduced by 2 (5 − 2 = 3).
    #[test]
    fn main_plays_me_card_discounted() {
        let reg = Registry::new(vec![&CARD, &ME5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-041"]));
        g.players[0].hand = vec!["T-ME5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ME5")),
            "the [ME] card was played"
        );
        assert_eq!(c.memory, 5 - 3, "paid 5 − 2 = 3");
    }

    // Inherited [When Attacking]: the HOST's attack debuffs 1 opponent Digimon by -2000 for the turn.
    #[test]
    fn inherited_debuff_on_attack() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-041", "T-HOST"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            4000 - 2000,
            "the picked opponent Digimon got -2000 for the turn"
        );
    }
}
