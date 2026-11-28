//! EX12-013 BetelGammamon（ベテルガンマモン） — Digimon / Red·Yellow / Lv.4 / DP 6000 / play 5 / Champion / Vaccine /
//!   [Dragonkin]/[VB].
//! Digivolve: Red·Yellow Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Gammamon]/Lv.3 w/[VB] trait: Cost 2.
//! [Effect]
//!   [Main] [Once Per Turn] You may play or use 1 card with [Gammamon] in its text or the [VB]
//!     trait from your hand with the cost reduced by 2.
//! [Inherited Effect]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!     card, it isn't deleted.)
//! [Security] (none)
//!
//! Q&A references: Q6730, Q6731.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_013::MAIN_GATE;
use crate::decision::prompt::catalog::ex12_013::MAIN_PICK;

/// "1 card with [Gammamon] in its text or the [VB] trait" (Q6730 text family ∪ trait).
fn gammamon_text_or_vb(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_013::TEXT_GAMMAMON.matches(&d)
        || crate::card_query::catalog::ex12_013::TRAIT_EXACT_1.matches(&d)
}

/// `[Main][Once Per Turn]`: optional discounted (−2) play/use from the hand.
fn main_play_or_use(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    gated_play_or_use_discounted(
        ctx,
        &mut ops,
        PlayUsePermission::PlayOrUse,
        gammamon_text_or_vb,
        2,
        &MAIN_GATE,
        &MAIN_PICK,
    )?;
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX12-013",
    name: "ベテルガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24: the printed Red·Yellow Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // SDC: bare-bracket [Gammamon] (§2-3-1-2 exact, alias-aware) …
        DigivolveReq {
            name_exact: Some("ガンマモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // … OR a Lv.3 with the [VB] trait (no colour gate).
        DigivolveReq {
            level: Some(3),
            traits: &["VB"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::VB],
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
            "[Main] [Once Per Turn] You may play or use 1 card with [Gammamon] in its text or the [VB] trait from your hand with the cost reduced by 2.",
            "【メイン】[ターン1回]自分の手札から、「ガンマモン」の記述があるか特徴「VB」を持つカード1枚を支払うコスト-2で登場/使用できる。",
            "【主要】［每回合1次］從我方手牌中，1張有記載「伽馬獸」或擁有「VB」特徵的卡片耗費消耗值-2即可登場/使用。",
            "【主要】[每回合1次]可以从我方的手牌中，以需支付的费用-2登场/使用1张记述有“伽马兽”或拥有“VB”特征的卡牌。",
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
    // [Inherited] ＜Barrier＞ — a role-scoped keyword grant.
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

    // A [VB]-trait Digimon, play cost 5 → discounted to 3.
    static VB5: CardDef = CardDef {
        number: "T-VB5",
        name: "Vbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    // A red [VB] Option, use cost 3 → discounted to 1. Its [Main] draws 1.
    static VB_OPT: CardDef = CardDef {
        number: "T-VBOPT",
        name: "Vbcast",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VB],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    #[test]
    fn printed_shape_and_inherited_barrier() {
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "2 colour lines + [Gammamon] + Lv.3 [VB]"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ガンマモン") && r.cost == 2),
            "the bare-bracket [Gammamon] SDC line"
        );
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        // Buried under a host: the inherited ＜Barrier＞ grant is live on the stack.
        g.players[0].battle.push(inst(1, &["EX12-013", "T-HOST"]));
        // On the field as the TOP: the inherited box is dormant (no printed ＜Barrier＞).
        g.players[0].battle.push(inst(2, &["EX12-013"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "inherited grant when buried"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Barrier),
            "no ＜Barrier＞ as the top"
        );
    }

    // [Main][OPT]: play a [VB] Digimon from hand at 5 − 2 = 3; a second activation the same turn
    // is a no-op (§15-14-1 single key).
    #[test]
    fn main_plays_vb_discounted_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &VB5, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-013"]));
        g.players[0].hand = vec!["T-VB5".into(), "T-VB5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.stack() == ["T-VB5"]),
            "the [VB] Digimon entered play"
        );
        assert_eq!(crate::memory_from(c, 0), 5 - 3, "paid 5 − 2 = 3");
        // Second activation: the [Once Per Turn] key is spent — no offer at all (straight Idle).
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle,
            "§15-14-1: the single OPT key blocks a second activation"
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "the second copy stays in hand");
        assert_eq!(crate::memory_from(c, 0), 5 - 3, "no second discounted play");
    }

    // [Main]: the USE route — a [VB] Option is used at 3 − 2 = 1 (colours §4-22 hold: the red
    // Option matches BetelGammamon's red).
    #[test]
    fn main_uses_vb_option_discounted() {
        let reg = Registry::new(vec![&CARD, &VB_OPT, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-013"]));
        g.players[0].hand = vec!["T-VBOPT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), 5 - 1, "used at 3 − 2 = 1");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the Option left the hand, its [Main] drew 1"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-VBOPT"),
            "used Option trashed"
        );
    }
}
