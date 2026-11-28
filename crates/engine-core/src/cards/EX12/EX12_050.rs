//! EX12-050 SymbareAngoramon（ジンバーアンゴラモン） — Digimon / Green/Black / Lv.4 / DP 6000 / play cost 5 / Champion /
//!   Vaccine / [Beastkin]/[NSp].
//! Digivolve: Green/Black Lv.3: Cost 3.
//! [Special Digivolution Condition] [Digivolve] [Angoramon]/Lv.3 w/[NSp] trait: Cost 2.
//! [Effect]
//!   [Main] [Once Per Turn] You may play or use 1 card with [Angoramon] in its text or the [NSp]
//!     trait from your hand with the cost reduced by 2.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//! Q&A: Q6825 ("in its text" definition → `has_angoramon_in_text`); Q6826 (two copies
//!   can't stack the discount on one play/use — inherent single-effect activation); Q6827/Q6828
//!   cached blank (dump truncation — no ruling invented).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_050::PLAY_USE_GATE;
use crate::decision::prompt::catalog::ex12_050::PLAY_USE_PICK;

/// A card with [Angoramon] in its text OR the [NSp] trait (the [Main] box's candidate filter).
fn angoramon_text_or_nsp(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_050::TEXT_ANGORAMON.matches(&d)
        || crate::card_query::catalog::ex12_050::TRAIT_EXACT_1.matches(&d)
}

/// `[Main][Once Per Turn]`: you may play or use 1 matching hand card with the cost reduced by 2.
fn main_play_or_use(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    gated_play_or_use_discounted(
        ctx,
        &mut ops,
        PlayUsePermission::PlayOrUse,
        angoramon_text_or_nsp,
        2,
        &PLAY_USE_GATE,
        &PLAY_USE_PICK,
    )?;
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX12-050",
    name: "ジンバーアンゴラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24: the printed Green/Black Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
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
        // [Special Digivolution Condition] [Digivolve] [Angoramon]/Lv.3 w/[NSp] trait: Cost 2.
        DigivolveReq {
            name_exact: Some("アンゴラモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::NSP],
    effect_texts: &[EffectText {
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
            "[Main] [Once Per Turn] You may play or use 1 card with [Angoramon] in its text or the [NSp] trait from your hand with the cost reduced by 2.",
            "【メイン】[ターン1回]自分の手札から、「アンゴラモン」の記述があるか特徴「NSp」を持つカード1枚を支払うコスト-2で登場/使用できる。",
            "【主要】［每回合1次］從我方手牌中，1張有記載「安哥拉獸」或擁有「NSp」特徵的卡片耗費消耗值-2即可登場/使用。",
            "【主要】[每回合1次]可以从我方的手牌中，以需支付的费用-2登场/使用1张记述有“安哥拉兽”或拥有“NSp”特征的卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| main_play_or_use(ctx),
        },
    )],
    // Inherited [All Turns] +1000 DP.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [NSp]-trait Digimon in hand — the discounted-play candidate (play cost 5 → pays 3).
    static NSP5: CardDef = CardDef {
        number: "T-NSP",
        name: "Nspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    // Neither [Angoramon] in text nor [NSp] — never a candidate.
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.3 carrier top for the inherited +1000.
    static CARR: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.colors, [Color::Green, Color::Black]);
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.dp, 6000);
        assert_eq!(CARD.play_cost, 5);
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "2 colour lines + name line + trait line"
        );
        assert!(
            (CARD.effects[0].uses_per_turn == 1),
            "[Main] is [Once Per Turn]"
        );
    }

    // [Main]: plays the [NSp] hand card with the cost reduced by 2 (5 → 3).
    #[test]
    fn main_plays_nsp_card_discounted() {
        let reg = Registry::new(vec![&CARD, &NSP5, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX12-050"]));
        g.players[0].hand = vec!["T-NSP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NSP")),
            "the [NSp] card was played"
        );
        assert_eq!(crate::memory_from(c, 0), 5 - 3, "paid 5 - 2 = 3 memory");
    }

    // [Main] with no matching hand card: silently skipped (nothing played, no memory spent).
    #[test]
    fn main_without_candidates_is_noop() {
        let reg = Registry::new(vec![&CARD, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX12-050"]));
        g.players[0].hand = vec!["T-VAN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.players[0].battle.len(), 1, "nothing was played");
        assert_eq!(c.players[0].hand.len(), 1, "the hand is untouched");
        assert_eq!(crate::memory_from(c, 0), 5, "no memory spent");
    }

    // Inherited [All Turns] +1000 DP while buried under a host.
    #[test]
    fn inherited_grants_1000_dp() {
        let reg = Registry::new(vec![&CARD, &CARR]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX12-050", "T-CARR"]));
        g.players[0].battle.push(inst(2, &["T-CARR"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 8000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "7000 + 1000 inherited"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            7000,
            "no grant without the source"
        );
    }
}
