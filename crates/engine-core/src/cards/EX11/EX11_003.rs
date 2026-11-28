//! EX11-003 Puroromon（プロロモン） — Digi-Egg / Green / Lv.2 / In-Training /
//!   [Larva]/[X-Antibody]/[Royal Base]/[LIBERATOR].
//! Number: EX11-003 · Name: Puroromon · Card Type: Digi-Egg · Colour: Green · Level: 2 · DP: — ·
//!   Cost: — · Attribute: — · Form: In-Training · Traits: [Larva]/[X-Antibody]/[Royal Base]/[LIBERATOR].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When face-up [Royal Base] trait cards are placed in your security
//!     stack, ＜Draw 1＞.
//! [Security] (none)
//! Q&A: Q5788 — this does NOT trigger when a face-DOWN security card is FLIPPED to face up (even a
//!   [Royal Base] one). The wording is "PLACED": the engine emits `Event::CardAddedToSecurity` only
//!   from an actual security-ADD op (§16-6 / trash-or-field→security placement), NEVER from
//!   `Op::FlipSecurityFaceUp` (which is a reveal, not an add) — so a flip never routes through this
//!   reactor and it correctly never triggers on a flip.
//!
//! - inherited `[Your Turn][OPT]` (`When::CardAddedToSecurity`, `ActiveAt::Inherited`, the BT23-083
//!   `{ player, added: SecurityAdd }` payload — only `FaceUp` carries ids, round 4): the
//!   batch must be placed in YOUR security stack (`player == controller`), placed FACE UP
//!   (`SecurityAdd::FaceUp`), and ≥1 of the placed cards carries the [Royal Base] trait. Gate `[Your Turn]`; then ＜Draw 1＞ (`Op::Draw`).

use crate::cards::prelude::*;

/// inherited `[Your Turn][OPT]`: a face-up [Royal Base] add to YOUR security stack → ＜Draw 1＞.
fn on_royal_base_security_add(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(added) = ctx.event.security_added_to(ctx.controller) else {
        return Ok(Outcome::Nothing);
    };
    // "your security stack", placed FACE UP — only a face-up batch carries ids (
    // round 4, `SecurityAdd`).
    let Some(cards) = added.face_up_cards() else {
        return Ok(Outcome::Nothing);
    };
    // "face-up [Royal Base] trait cards" — ≥1 of the placed cards has the [Royal Base] trait.
    let has_royal_base = cards.iter().any(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| crate::card_query::catalog::ex11_003::TRAIT_EXACT_1.matches(&d))
    });
    if !has_royal_base {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-003",
    name: "プロロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LARVA,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
        crate::TypeTrait::LIBERATOR,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When face-up [Royal Base] trait cards are placed in your security stack, ＜Draw 1＞.",
            "【自分のターン】[ターンに1回]自分のセキュリティに特徴に「ローヤルベース」を持つ表向きのカードが置かれたとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］擁有「皇家基地」特徵正面朝上的卡片放置在我方安全區時，《1抽》。",
            "【我方的回合】[每回合1次]当我方安防区中放置拥有“皇家基地”特征的正面朝上的卡牌时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::CardAddedToSecurity,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_royal_base_security_add(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The host Puroromon sits under (its inherited box is live while buried).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Royal Base] card the driver places face up on p0's security.
    static RB: CardDef = CardDef {
        number: "T-RB",
        name: "RoyalBasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DRAWCARD: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawcardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p0 [Main] driver placing p0's trash[0] FACE UP on top of p0's security stack.
    static SEC_UP: CardDef = CardDef {
        number: "T-SECUP",
        name: "SecUpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ToSecurityFromTrash {
                            player: 0,
                            index: 0,
                            top: true,
                            face_up: true,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // Same driver but a FACE-DOWN placement.
    static SEC_DOWN: CardDef = CardDef {
        number: "T-SECDN",
        name: "SecDnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ToSecurityFromTrash {
                            player: 0,
                            index: 0,
                            top: true,
                            face_up: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX11-003");
        assert_eq!(CARD.card_type, CardType::DigiEgg);
        assert_eq!(CARD.level, 2);
        assert!(
            !CARD.dp.exists() && !CARD.play_cost.exists(),
            "Digi-Egg has no DP / cost"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "ローヤルベース"));
        assert!(test_base_traits(&CARD).any(|t| t == "X抗体"));
        assert_eq!(CARD.effects.len(), 1, "only the inherited box");
        assert!(matches!(CARD.effects[0].active_at, ActiveAt::Inherited));
        assert!(matches!(CARD.effects[0].when, When::CardAddedToSecurity));
        assert!((CARD.effects[0].uses_per_turn == 1), "[Once Per Turn]");
    }

    // [Your Turn]: a face-up [Royal Base] add to YOUR security → the host carrying Puroromon draws 1.
    #[test]
    fn face_up_royal_base_add_draws() {
        let reg = Registry::new(vec![&CARD, &HOST, &RB, &SEC_UP, &DRAWCARD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-003", "T-HOST"])); // Puroromon buried
        g.players[0].battle.push(inst(3, &["T-SECUP"])); // the security-add driver
        g.players[0].trash = vec!["T-RB".into()];
        g.players[0].deck = vec!["T-DRAW".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .security
                .last()
                .is_some_and(|s| s.card == "T-RB" && s.faceup),
            "the [Royal Base] landed face up on security"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "the face-up [Royal Base] add drew 1"
        );
    }

    // A FACE-DOWN [Royal Base] add never triggers ("face-up ... placed"). Revert-proof for the
    // face_up gate.
    #[test]
    fn face_down_add_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &HOST, &RB, &SEC_DOWN, &DRAWCARD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-003", "T-HOST"]));
        g.players[0].battle.push(inst(3, &["T-SECDN"]));
        g.players[0].trash = vec!["T-RB".into()];
        g.players[0].deck = vec!["T-DRAW".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before,
            "a face-down add never triggers"
        );
    }

    // A face-up NON-[Royal Base] add never triggers (identity gate). Revert-proof.
    #[test]
    fn face_up_untagged_add_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &HOST, &PLAIN, &SEC_UP, &DRAWCARD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-003", "T-HOST"]));
        g.players[0].battle.push(inst(3, &["T-SECUP"]));
        g.players[0].trash = vec!["T-PLN".into()]; // no [Royal Base] trait
        g.players[0].deck = vec!["T-DRAW".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before,
            "an untagged face-up add never triggers"
        );
    }

    // [Your Turn] gate: on the opponent's turn the inherited box stays dormant (direct-body proof).
    #[test]
    fn no_draw_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &RB]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = 0)
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-003", "T-HOST"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-003".into()),
            0,
            crate::LiveEvent::CardAddedToSecurity {
                members: vec![(0, SecurityAdd::FaceUp(vec!["T-RB".into()]))],
            },
            When::CardAddedToSecurity,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            matches!(
                on_royal_base_security_add(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no draw on the opponent's turn"
        );
    }
}
