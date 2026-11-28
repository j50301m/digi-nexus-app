//! EX12-042 Gatomon（テイルモン） — Digimon / Yellow·Green / Lv.4 / DP 4000 / play 4 / Champion / Vaccine /
//!   [Holy Beast]/[NSp]/[VB].
//! Digivolve: Yellow·Green Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Salamon]/Lv.3 w/[NSp]/[VB] trait: Cost 2.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Attacking] [Once Per Turn] Add your top security card to the hand. Then,
//!     ＜Recovery +1＞.
//! [Inherited Effect]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!     card, it isn't deleted.)
//! [Security] (none)
//! Q&A:
//!   Q6804 — with 0 security cards the effect is still activatable: the add half fizzles
//!     ("do what you can") and the ＜Recovery +1＞ still happens.

use crate::cards::prelude::*;

/// `[On Play][When Attacking][Once Per Turn]`: add the top security card to the hand, then
/// ＜Recovery +1＞. Mandatory and decision-free; Q6804 — 0 security skips only the add half.
fn add_top_security_then_recovery(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // "Add your top security card to the hand." — top = tail (face-up or face-down alike).
    if let Some(top) = ctx.game.security_len(p).checked_sub(1) {
        ops.push(Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![top],
        });
    }
    // "Then, ＜Recovery +1＞." — always (Q6804), even when the add fizzled.
    ops.push(Op::ToSecurityFromDeck { player: p, n: 1 });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-042",
    name: "テイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // §4-24: the printed Yellow·Green Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Salamon]/Lv.3 w/[NSp]/[VB] trait: Cost 2.
        DigivolveReq {
            name_exact: Some("プロットモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["VB"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::NSP,
        crate::TypeTrait::VB,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Attacking] [Once Per Turn]",
            "【登場時】【アタック時】[ターン1回]",
            "【登場時】【攻擊時】［每回合1次］",
            "【登场时】【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[On Play] [When Attacking] [Once Per Turn] Add your top security card to the hand. Then, ＜Recovery +1＞.",
            "【登場時】【アタック時】[ターン1回]自分のセキュリティを上から1枚手札に加える。その後、≪リカバリー+1≫。",
            "【登場時】【攻擊時】［每回合1次］從我方安全區最上面將1張卡片加入手牌。之後，《復活+1》。",
            "【登场时】【攻击时】[每回合1次]将我方安防区最上方的1张卡牌加入手牌。此后，《恢复+1》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayedOrAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| add_top_security_then_recovery(ctx),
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

    static A: CardDef = CardDef {
        number: "T-A",
        name: "Amon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static B: CardDef = CardDef {
        number: "T-B",
        name: "Bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static C: CardDef = CardDef {
        number: "T-C",
        name: "Cmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static D: CardDef = CardDef {
        number: "T-D",
        name: "Dmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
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

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-042");
        assert_eq!(CARD.digivolve.len(), 5, "2 standard + 3 SDC lines");
        assert_eq!(CARD.digivolve[2].name_exact, Some("プロットモン"));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(matches!(CARD.effects[0].when, When::WhenPlayedOrAttacking));
        assert!((CARD.effects[0].uses_per_turn == 1));
    }

    // [On Play]: the TOP security card (tail) goes to the hand, then Recovery restacks the deck
    // top — security count unchanged, hand +1 (net of the played card), deck −1.
    #[test]
    fn on_play_adds_top_security_then_recovers() {
        let reg = Registry::new(vec![&CARD, &A, &B, &C, &D]);
        let mut g = base();
        g.players[0].hand = vec!["EX12-042".into()];
        g.players[0].security = vec![SecCard::down("T-A".into()), SecCard::down("T-B".into())]; // top = T-B
        g.players[0].deck = vec!["T-C".into(), "T-D".into()]; // deck top = T-D
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-B"),
            "the TOP security card was added"
        );
        assert_eq!(c.players[0].security.len(), 2, "add −1 then Recovery +1");
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-D"),
            "＜Recovery +1＞ placed the deck top on security top"
        );
        assert!(
            c.players[0].security.last().is_some_and(|s| !s.faceup),
            "recovered face-down"
        );
        assert_eq!(c.players[0].deck.len(), 1, "1 card recovered from the deck");
        assert_eq!(c.memory, 5 - 4, "paid the printed play cost");
    }

    // Q6804: with 0 security the add fizzles but ＜Recovery +1＞ still happens.
    #[test]
    fn q6804_zero_security_still_recovers() {
        let reg = Registry::new(vec![&CARD, &C]);
        let mut g = base();
        g.players[0].hand = vec!["EX12-042".into()];
        g.players[0].security = vec![]; // 0 security
        g.players[0].deck = vec!["T-C".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "Q6804: Recovery still resolved"
        );
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-C")
        );
        assert!(
            c.players[0].hand.is_empty(),
            "nothing was added to the hand"
        );
    }

    // [When Attacking]: the same box fires on the attack declaration (the union When).
    #[test]
    fn when_attacking_adds_and_recovers() {
        let reg = Registry::new(vec![&CARD, &A, &C, &D]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX12-042"]));
        g.players[0].security = vec![SecCard::down("T-A".into())];
        g.players[0].deck = vec!["T-C".into()];
        g.players[1].security = vec![SecCard::down("T-D".into())]; // the attacked security
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-A"),
            "own top security added on attack"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "Recovery refilled the stack"
        );
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-C")
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
