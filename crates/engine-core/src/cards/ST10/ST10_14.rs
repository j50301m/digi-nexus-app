//! ST10-14 Chaos Degradation（カオスディグレイド） — Yellow/Purple Option, play cost 8.
//! Effect: [Main] Place 1 of your opponent's Digimon face down at the top or bottom of your
//!         opponent's security stack. If you do, trash the top card of your opponent's security
//!         stack.
//! Inherited: (none)
//! Security: [Security] You may place 1 of your opponent's Digimon face down at the top or bottom
//!           of its owner's security stack.
//!
//! New mechanism `Op::FieldToSecurity`: the chosen opponent Digimon's TOP card is placed face
//! down (§3-1-3-5) at the top or bottom (the placing player's choice) of its owner's security
//! stack; §4-7-8 trashes the digivolution + link cards under it. Since the moved Digimon is the
//! opponent's, "its owner's security stack" = the opponent's — matching the `[Main]` wording.
//! `[Main]` then trashes the top of that security stack (`Op::TrashSecurityTop`); `[Security]`
//! is the optional placement only (no trash).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st10_14::PICK_POSITION;
use crate::decision::prompt::catalog::st10_14::PICK_TARGET;
// Mode labels: index 0 = top, 1 = bottom (order preserved — index 0 maps to `top: true`).
use crate::decision::prompt::catalog::st10_14::MODE_SEC_BOTTOM;
use crate::decision::prompt::catalog::st10_14::MODE_SEC_TOP;

/// Shared body: place 1 opponent Digimon (the placing player picks top/bottom) into its owner's
/// security stack. `optional` = the `[Security]` "you may"; `trash_top` = the `[Main]` follow-up
/// trash of that owner's security top.
fn place_to_security(ctx: &Ctx, optional: bool, trash_top: bool) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), optional, &PICK_TARGET)?
    else {
        return Ok(Outcome::Nothing);
    };
    let top = ctx.pick_mode_prompt(&[&MODE_SEC_TOP, &MODE_SEC_BOTTOM], &PICK_POSITION)? == 0;
    let first = vec![Op::FieldToSecurity {
        iid: target,
        top,
        face_up: false,
    }];
    if !trash_top {
        return Ok(Outcome::Sequence(first));
    }
    let opponent = 1 - ctx.controller;
    Ok(Outcome::then_sequence(first, move |_, applied| {
        // One placing operation: token/Digi-Egg destination exceptions still count as placed.
        Ok(if applied.took_effect(0) {
            Outcome::Sequence(vec![Op::TrashSecurityTop {
                player: opponent,
                n: 1,
            }])
        } else {
            Outcome::Nothing
        })
    }))
}

fn main_effect(ctx: &Ctx) -> RunResult {
    place_to_security(ctx, false, true)
}

fn security_effect(ctx: &Ctx) -> RunResult {
    place_to_security(ctx, true, false)
}

pub static CARD: CardDef = CardDef {
    number: "ST10-14",
    name: "カオスディグレイド",
    card_type: CardType::Option,
    colors: &[Color::Yellow, Color::Purple],
    play_cost: CardNumber::new(8),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Place 1 of your opponent's Digimon face down at the top or bottom of your opponent's security stack. If you do, trash the top card of your opponent's security stack.",
                "【メイン】相手のデジモン1体を相手のセキュリティの上か下に裏向きで置く。そうしたとき、相手のセキュリティを上から1枚破棄する。",
                "【主要】將對方1隻數碼寶貝背面朝上放置在對方安全區的上面或下面。同時，從對方安全區最上面廢除1張卡片。",
                "【主要】将对方的1只数码宝贝正面朝下置于对方安防区最上方或最下方。那样做时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may place 1 of your opponent's Digimon face down at the top or bottom of its owner's security stack.",
                "【セキュリティ】相手のデジモン1体を相手のセキュリティの上か下に裏向きで置ける。",
                "【安全區】可以將對方1隻數碼寶貝背面朝上放置在對方安全區的上面或下面。",
                "【安防】可以将对方的1只数码宝贝正面朝下置于对方安防区最上方或最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PUR: CardDef = CardDef {
        number: "T-PUR",
        name: "Purmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A stacked opponent Digimon (top + a digivolution card) to verify §4-7-8 trashing.
    static OPPTOP: CardDef = CardDef {
        number: "T-OPPTOP",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPPUNDER: CardDef = CardDef {
        number: "T-OPPUNDER",
        name: "OppUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &YEL, &PUR, &OPPTOP, &OPPUNDER, &SEC])
    }

    #[test]
    fn blocked_placement_does_not_trash_security() {
        static LOCK: CardDef = CardDef {
            number: "T-LOCK",
            name: "Lock",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::SetOpponentCantAddSecurityByEffect { player: 0 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YEL, &PUR, &OPPTOP, &SEC, &LOCK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle = vec![
            stack_of(1, &["T-YEL"]),
            stack_of(2, &["T-PUR"]),
            stack_of(3, &["T-LOCK"]),
        ];
        g.players[0].hand = vec!["ST10-14".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPPTOP"]));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&action)
        );
        act_scripted(&mut e, action, &[Answer::Iids(vec![10]), Answer::Number(0)]);
        assert_eq!(e.committed().players[1].security, vec!["T-SEC".to_string()]);
        assert_eq!(
            e.committed().players[1].battle[0].stack(),
            &["T-OPPTOP".to_string()]
        );
        assert!(e.committed().players[1].trash.is_empty());
    }

    #[test]
    fn main_places_to_bottom_then_trashes_security_top() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8;
        // p0 needs a yellow AND purple field card for the §4-22 use-cost color requirement.
        g.players[0].battle.push(stack_of(1, &["T-YEL"]));
        g.players[0].battle.push(stack_of(2, &["T-PUR"]));
        g.players[0].hand = vec!["ST10-14".into()];
        // p1's Digimon to push into security: a stack (top + 1 digivolution card).
        g.players[1]
            .battle
            .push(stack_of(10, &["T-OPPUNDER", "T-OPPTOP"]));
        g.players[1].security = vec!["T-SEC".into()]; // the existing top (tail) to be trashed
        let mut e = Engine::new(g, &reg);
        // Sole opponent Digimon ⇒ the target is confirmed via a forced single-option prompt
        // then the top/bottom choice pauses.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle); // 1 = bottom
        let c = e.committed();
        // p1's Digimon left the field; its under card (T-OPPUNDER) went to trash (§4-7-8).
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(c.players[1].trash.iter().any(|x| x == "T-OPPUNDER"));
        // Placed T-OPPTOP at the bottom (index 0); the original top (T-SEC) was trashed.
        assert_eq!(c.players[1].security, vec!["T-OPPTOP".to_string()]);
        assert!(c.players[1].trash.iter().any(|x| x == "T-SEC"));
        assert!(c.players[0].trash.iter().any(|x| x == "ST10-14")); // option trashed after use
    }

    #[test]
    fn main_placing_to_top_then_trashes_that_same_card() {
        // Placing at the TOP then trashing the security top trashes the just-placed Digimon.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8;
        g.players[0].battle.push(stack_of(1, &["T-YEL"]));
        g.players[0].battle.push(stack_of(2, &["T-PUR"]));
        g.players[0].hand = vec!["ST10-14".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPPTOP"]));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        // Sole opponent Digimon ⇒ the target is confirmed via a forced single-option prompt
        // then the top/bottom choice pauses.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle); // 0 = top
        let c = e.committed();
        // T-OPPTOP placed on top (tail) then trashed; T-SEC remains the security.
        assert_eq!(c.players[1].security, vec!["T-SEC".to_string()]);
        assert!(c.players[1].trash.iter().any(|x| x == "T-OPPTOP"));
    }

    #[test]
    fn security_optionally_places_no_trash() {
        // p0 attacks the player; p1's revealed [Security] may push p0's attacker into p0's
        // security stack (its owner = p0). No follow-up trash.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-OPPTOP"])); // p0 attacker
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].security = vec!["ST10-14".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("decision");
        assert_eq!(d.chooser, 1); // the security owner (p1) chooses whether/where to place
        // Choose the attacker (p0's iid 1), then bottom of p0's security.
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle); // bottom
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // attacker left the field
        // Placed at the bottom of p0's (its owner's) security; nothing trashed from security.
        assert_eq!(
            c.players[0].security,
            vec!["T-OPPTOP".to_string(), "T-SEC".to_string()]
        );
    }

    #[test]
    fn security_may_decline() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-OPPTOP"]));
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].security = vec!["ST10-14".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // Decline the optional placement (empty choice) → attacker stays, security untouched.
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
    }
}
