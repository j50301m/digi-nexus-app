//! EX11-004 Kapurimon（カプリモン） — Digi-Egg / Black / Lv.2 / In-Training / [Lesser]/[LIBERATOR].
//! Number: EX11-004 · Name: Kapurimon · Card Type: Digi-Egg · Colour: Black · Level: 2 · DP: — ·
//!   Cost: — · Attribute: — · Form: In-Training · Traits: [Lesser]/[LIBERATOR].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When face-up cards are added to your opponent's security stack,
//!     ＜Draw 1＞.
//! [Security] (none)
//! Q&A:
//!   Q5789 — this DOES trigger when an opponent's security card is FLIPPED to face up.
//!   Q5790 — this DOES trigger when a face-up card is PLACED in the opponent's security stack.
//!
//! - effect[0] inherited `[Your Turn][OPT]` (`When::CardAddedToSecurity`, `ActiveAt::Inherited`, the
//!   BT23-083 `{ player, added: SecurityAdd }` payload): the batch must be added to your OPPONENT's
//!   security stack (`player != controller`) FACE UP (`SecurityAdd::FaceUp`). Gate `[Your Turn]`; then ＜Draw 1＞
//!   (`Op::Draw`). Handles Q5790 (a face-up PLACE). No card-identity gate (any face-up card qualifies).
//! - effect[1] inherited `[Your Turn][OPT]` (NEW-11 `When::WhenSecurityFlippedFaceUp`): Q5789 — the
//!   OPPONENT's security being FLIPPED face up ALSO triggers "added ... face up" (unlike EX11-003's
//!   "placed", Q5788). `Op::FlipSecurityFaceUp` now broadcasts `Event::SecurityFlippedFaceUp { player }`,
//!   reacted to ONLY by this "added" family. Both timings share one printed allowance.

use crate::cards::prelude::*;

/// inherited `[Your Turn][OPT]`: a face-up add to your OPPONENT's security stack → ＜Draw 1＞.
fn on_opponent_face_up_security_add(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(added) = ctx.event.security_added_to(1 - ctx.controller) else {
        return Ok(Outcome::Nothing);
    };
    // "your OPPONENT's security stack", added FACE UP (the ids are the opponent's to keep
    // private either way; this box only asks the facing).
    if !matches!(added, SecurityAdd::FaceUp(_)) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

/// NEW-11 inherited `[Your Turn][OPT]` (Q5789): the OPPONENT's security being FLIPPED face up counts
/// as "added ... face up" → ＜Draw 1＞. Gated the same as the add box (your turn, opponent's security).
fn on_opponent_security_flip(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityFlippedFaceUp { player } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player == ctx.controller {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

static REACTION: EffectBox = EffectBox {
    turn: TurnScope::YourTurn,
    active_at: EffectLocation::Inherited,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| match &ctx.event {
        Event::SecurityFlippedFaceUp { .. } => on_opponent_security_flip(ctx),
        _ => on_opponent_face_up_security_add(ctx),
    },
};

pub static CARD: CardDef = CardDef {
    number: "EX11-004",
    name: "カプリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0, 1],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When face-up cards are added to your opponent's security stack, ＜Draw 1＞.",
            "【自分のターン】[ターンに1回]相手の表向きのセキュリティが増えたとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］對方正面朝上的安全區卡片增加時，《1抽》。",
            "【我方的回合】[每回合1次]当对方正面朝上的安防卡牌增加时，《抽1张卡》。",
        ),
    }],
    effects: &[
        REACTION.at(When::CardAddedToSecurity),
        REACTION.at(When::WhenSecurityFlippedFaceUp),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SECCARD: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DRAWCARD: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawcardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p0 [Main] driver placing p1's (the OPPONENT's) trash[0] FACE UP on top of p1's security.
    static OPP_SEC_UP: CardDef = CardDef {
        number: "T-OSECUP",
        name: "OppSecUpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
                            player: 1, // the OPPONENT's security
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
    // Same driver but a FACE-DOWN placement onto the opponent's security.
    static OPP_SEC_DOWN: CardDef = CardDef {
        number: "T-OSECDN",
        name: "OppSecDnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
                            player: 1,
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
        assert_eq!(CARD.number, "EX11-004");
        assert_eq!(CARD.card_type, CardType::DigiEgg);
        assert_eq!(CARD.level, 2);
        assert!(
            !CARD.dp.exists() && !CARD.play_cost.exists(),
            "Digi-Egg has no DP / cost"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "レッサー型"));
        assert_eq!(CARD.effects.len(), 2, "the add box + the NEW-11 flip box");
        assert!(
            CARD.effects
                .iter()
                .all(|e| matches!(e.active_at, ActiveAt::Inherited))
        );
        assert!(matches!(CARD.effects[0].when, When::CardAddedToSecurity));
        assert!(matches!(
            CARD.effects[1].when,
            When::WhenSecurityFlippedFaceUp
        ));
        assert!(
            CARD.effects.iter().all(|e| e.uses_per_turn == 1),
            "[Once Per Turn]"
        );
    }

    // Q5789 (NEW-11): the OPPONENT's security being FLIPPED face up draws 1. Revert-proof: without the
    // flip effect / the `Op::FlipSecurityFaceUp` broadcast, the box never fires on a flip.
    #[test]
    fn opponent_security_flip_draws() {
        // A p0 [Main] driver that flips the OPPONENT's (p1's) top face-down security card face up.
        static OPP_FLIP: CardDef = CardDef {
            number: "T-OFLIP",
            name: "OppFlipmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
                            crate::OpData::FlipSecurityFaceUp { player: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &SECCARD, &OPP_FLIP, &DRAWCARD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-004", "T-HOST"])); // Kapurimon buried
        g.players[0].battle.push(inst(3, &["T-OFLIP"]));
        g.players[1].security = vec![SecCard::down("T-SEC".into())]; // face-down opponent security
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
            c.players[1]
                .security
                .iter()
                .any(|s| s.card == "T-SEC" && s.faceup),
            "the opponent's security card was flipped face up"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "flipping the opponent's security face up drew 1 (Q5789)"
        );
    }

    // Q5790: a face-up add to the OPPONENT's security → the host carrying Kapurimon draws 1.
    #[test]
    fn face_up_add_to_opponent_security_draws() {
        let reg = Registry::new(vec![&CARD, &HOST, &SECCARD, &OPP_SEC_UP, &DRAWCARD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-004", "T-HOST"])); // Kapurimon buried
        g.players[0].battle.push(inst(3, &["T-OSECUP"])); // the opponent-security-add driver
        g.players[1].trash = vec!["T-SEC".into()]; // the opponent's card to place
        g.players[0].deck = vec!["T-DRAW".into()]; // a card to draw for p0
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
            c.players[1]
                .security
                .last()
                .is_some_and(|s| s.card == "T-SEC" && s.faceup),
            "the card landed face up on the opponent's security"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "the face-up add to the opponent's security drew 1"
        );
    }

    // A FACE-DOWN add to the opponent's security never triggers ("face-up ... added"). Revert-proof.
    #[test]
    fn face_down_add_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &HOST, &SECCARD, &OPP_SEC_DOWN, &DRAWCARD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-004", "T-HOST"]));
        g.players[0].battle.push(inst(3, &["T-OSECDN"]));
        g.players[1].trash = vec!["T-SEC".into()];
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

    // A face-up add to YOUR OWN security never triggers ("your OPPONENT's" gate). Direct-body proof.
    #[test]
    fn own_security_add_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-004", "T-HOST"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-004".into()),
            0,
            crate::LiveEvent::CardAddedToSecurity {
                members: vec![(0, SecurityAdd::FaceUp(vec!["T-SEC".into()]))],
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
                on_opponent_face_up_security_add(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a face-up add to your OWN security is not 'your opponent's' → no draw"
        );
    }

    // [Your Turn] gate: on the opponent's turn the inherited box stays dormant. Direct-body proof.
    #[test]
    fn no_draw_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = 0)
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-004", "T-HOST"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-004".into()),
            0,
            crate::LiveEvent::CardAddedToSecurity {
                members: vec![(1, SecurityAdd::FaceUp(vec!["T-SEC".into()]))],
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
                on_opponent_face_up_security_add(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no draw on the opponent's turn"
        );
    }
}
