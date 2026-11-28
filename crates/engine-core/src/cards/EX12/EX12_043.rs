//! EX12-043 Hakubamon（ハクバモン） — Digimon / Yellow / Lv.4 / DP 6000 / play 5 / Champion / Vaccine /
//!   [Holy Beast]/[Shambala]/[SW].
//! Digivolve: Yellow Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Shambala] trait: Cost 2.
//! [Effect]
//!   [Main] [Once Per Turn] You may play or use 1 card with the [SW] trait from your hand with
//!     the cost reduced by 2.
//! [Inherited Effect]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!     card, it isn't deleted.)
//! [Security] (none)
//! Q&A:
//!   Q6805 — two copies can't stack their [Main] discounts on one play/use (inherent: each
//!     activation plays/uses at most one card; effects never merge).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_043::PLAY_USE_GATE;
use crate::decision::prompt::catalog::ex12_043::PLAY_USE_PICK;

/// "1 card with the [SW] trait".
fn has_sw(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_043::TRAIT_EXACT_1.matches(&d)
}

/// `[Main]` `[Once Per Turn]`: the discounted play/use. Empty ops ⇒ `Nothing` (OPT not spent).
fn main_play_or_use(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    gated_play_or_use_discounted(
        ctx,
        &mut ops,
        PlayUsePermission::PlayOrUse,
        has_sw,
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

pub static CARD: CardDef = CardDef {
    number: "EX12-043",
    name: "ハクバモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[Shambala] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["シャンバラ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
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
            "[Main] [Once Per Turn] You may play or use 1 card with the [SW] trait from your hand with the cost reduced by 2.",
            "【メイン】[ターン1回]自分の手札から、特徴「SW」を持つカード1枚を支払うコスト-2で登場/使用できる。",
            "【主要】［每回合1次］從我方手牌中，1張擁有「SW」特徵的卡片耗費消耗值-2即可登場/使用。",
            "【主要】[每回合1次]可以从我方的手牌中，以需支付的费用-2登场/使用1张拥有“SW”特征的卡牌。",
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
    // [Inherited] ＜Barrier＞ — a role-scoped grant of the §16-25 keyword (BT13-043 idiom).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [SW]-trait Digimon (play cost 5) — the [Main] discounted-play candidate.
    static SW5: CardDef = CardDef {
        number: "T-SW5",
        name: "Swordmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SW],
        ..CardDef::EMPTY
    };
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

    // [Main][Once Per Turn]: plays an [SW] hand Digimon with the cost reduced by 2 (5 − 2 = 3).
    #[test]
    fn main_plays_sw_card_discounted() {
        let reg = Registry::new(vec![&CARD, &SW5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-043"]));
        g.players[0].hand = vec!["T-SW5".into(), "T-SW5".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SW5")),
            "the [SW] card was played"
        );
        assert_eq!(c.memory, 5 - 3, "paid 5 − 2 = 3");
    }

    // [Once Per Turn]: a second activation the same turn is a no-op even with candidates left.
    #[test]
    fn main_once_per_turn_blocks_second_activation() {
        let reg = Registry::new(vec![&CARD, &SW5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-043"]));
        g.players[0].hand = vec!["T-SW5".into(), "T-SW5".into()];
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
        let after_first = e.committed().memory;
        assert_eq!(after_first, 5 - 3, "first activation paid 3");
        // Second activation: the OPT key is spent — no gate, no play, no memory change.
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.memory, after_first, "no second discounted play this turn");
        assert_eq!(c.players[0].hand.len(), 1, "the second copy stayed in hand");
    }

    // Inherited ＜Barrier＞ is granted to the carrier only while Hakubamon is BURIED.
    #[test]
    fn inherited_barrier_granted_when_buried() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX12-043", "T-HOST"])); // buried under the host
        g.players[0].battle.push(inst(2, &["EX12-043"])); // as the top card — no inherited
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "buried grant is live"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Barrier),
            "no self-grant on top"
        );
    }
    #[test]
    fn real_sw_option_keeps_its_use_authority_and_discount() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["EX12-043".into()]));
        g.players[0].hand = vec!["EX12-071".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );

        let DecisionKind::ChooseCards { options, .. } = e.decision().unwrap().kind.selection_kind()
        else {
            panic!("card pick");
        };
        assert_eq!(options, &["EX12-071"]);
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(e.committed().memory, 9);
        assert!(e.committed().players[0].hand.is_empty());
        assert_eq!(e.committed().players[0].trash, ["EX12-071"]);
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
