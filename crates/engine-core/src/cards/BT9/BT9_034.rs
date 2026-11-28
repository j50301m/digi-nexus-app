//! BT9-034 Salamon (X Antibody)（プロットモンX抗体） — Yellow Digimon, Lv.3, DP 3000, play cost 3, Rookie,
//! [Mammal]/[X Antibody], Vaccine.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Salamon]
//!         [When Digivolving] Look at the top card of your security stack, and you may add it to
//!         your hand. If you do, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of
//!         your security stack.)
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: printed "Yellow Lv.2 cost 0" + the [Special Digivolution Condition] "[Digivolve] 0
//!   from [Salamon]" (a bare-bracket EXACT name, colour/level-agnostic — `name_exact`).
//! - `[When Digivolving]` (BT3-034 security-peek idiom): "look at the top card of your security
//!   stack, and you MAY add it to your hand" — private inspection and ACK, then a may gate.
//!   On yes, the top security card
//!   moves to hand (`Op::MoveToHand{Security, [top]}`) AND ＜Recovery +1 (Deck)＞
//!   (`Op::ToSecurityFromDeck{n:1}` — place the top deck card on top of security). Q1833: declining
//!   leaves that card on top of the stack face down (no state change → no op). Empty security ⇒
//!   nothing to look at ⇒ skip (no prompt, §1-3-2 do-what-you-can).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_034::ADD_GATE;

use crate::decision::prompt::catalog::bt9_034::LOOK;

fn when_digivolving_peek_security(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::InspectOwnTop {
            zone: CardZone::Security,
            prompt: LOOK.clone(),
        }],
        |ctx, _| add_after_look(ctx),
    ))
}

fn add_after_look(ctx: &Ctx) -> RunResult {
    let Some(top) = ctx.game.security_len(ctx.controller).checked_sub(1) else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.pick_yesno_prompt(&ADD_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Security,
            indices: vec![top],
        }],
        |ctx, applied| {
            Ok(if applied.count(0) > 0 {
                Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                    player: ctx.controller,
                    n: 1,
                }])
            } else {
                Outcome::Nothing
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-034",
    name: "プロットモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Salamon] — bare-bracket exact name.
        DigivolveReq {
            cost: 0,
            name_exact: Some("プロットモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Look at the top card of your security stack, and you may add it to your hand. If you do, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
            "【進化時】自分のセキュリティを上から1枚確認して、そのカードを手札に加えられる。加えたとき、≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）。",
            "【進化時】從我方安全區最上面確認1張卡片後，可以將該張卡片加入手牌。加入時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
            "【进化时】确认我方安防区最上方的1张卡牌，可以将该卡牌加入手牌。当加入时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_peek_security(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SALAMON: CardDef = CardDef {
        number: "T-SALA",
        name: "プロットモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red], // off-colour so ONLY the exact-name line satisfies
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DECKCARD: CardDef = CardDef {
        number: "T-DECK",
        name: "Deckmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Digivolve] 0 from [Salamon] (X-evo): the bare-name line lets an off-colour Salamon source up.
    // Then [When Digivolving] yes-gate adds the top security to hand AND Recovery +1 from the deck.
    #[test]
    fn x_evo_peek_adds_security_and_recovers() {
        let reg = Registry::new(vec![&CARD, &SALAMON, &SEC, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SALA"])); // Salamon source (off-colour)
        g.players[0].hand = vec!["BT9-034".into()];
        g.players[0].security = vec!["T-SEC".into()];
        // §8-1-3 digivolve draw (1) then Recovery +1 (1) — seed 2.
        g.players[0].deck = vec!["T-DECK".into(), "T-DECK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let inspection = e
            .decision()
            .unwrap()
            .prompt
            .inspection
            .as_ref()
            .expect("private look before choice");
        assert_eq!(inspection.cards[0].card, SEC.number);
        assert_eq!(e.game().players[0].security, vec![SEC.number.to_string()]);
        r = e.answer_choice(Answer::Indices(vec![]));
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Bool(true));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SEC"),
            "security card added to hand"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "Recovery +1 refilled the security top"
        );
        assert!(
            c.players[0].security.iter().any(|x| x == "T-DECK"),
            "the deck top is the new security card"
        );
    }

    // Declining the gate (Q1833): the security card stays, deck untouched.
    #[test]
    fn declining_keeps_security() {
        let reg = Registry::new(vec![&CARD, &SALAMON, &SEC, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SALA"]));
        g.players[0].hand = vec!["BT9-034".into()];
        g.players[0].security = vec!["T-SEC".into()];
        g.players[0].deck = vec!["T-DECK".into(), "T-DECK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let inspection = e
            .decision()
            .unwrap()
            .prompt
            .inspection
            .as_ref()
            .expect("private look before choice");
        assert_eq!(inspection.cards[0].card, SEC.number);
        assert_eq!(e.game().players[0].security, vec![SEC.number.to_string()]);
        r = e.answer_choice(Answer::Indices(vec![]));
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Bool(false));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security,
            vec!["T-SEC".to_string()],
            "security unchanged on decline"
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-SEC"));
    }
    #[test]
    fn empty_deck_does_not_remove_the_optional_security_add() {
        let reg = Registry::new(vec![&CARD, &SALAMON, &SEC]);
        for security in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 5;
            game.players[0].battle.push(inst(1, &[SALAMON.number]));
            game.players[0].hand = vec![CARD.number.into()];
            if security {
                game.players[0].security.push(SEC.number.into());
            }
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(
                crate::legal_actions(&game, &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut engine = Engine::new(game, &reg);
            let result = engine.act(action);
            if security {
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(
                    engine
                        .decision()
                        .unwrap()
                        .prompt
                        .inspection
                        .as_ref()
                        .unwrap()
                        .cards[0]
                        .card,
                    SEC.number
                );
                assert_eq!(
                    engine.answer_choice(Answer::Indices(vec![])),
                    StepResult::AwaitDecision
                );
                engine = Engine::restore(engine.snapshot(), &reg);
                assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
                assert_eq!(engine.committed().players[0].hand, [SEC.number]);
            } else {
                assert_eq!(result, StepResult::Idle);
                assert!(engine.committed().players[0].hand.is_empty());
            }
            assert!(engine.committed().players[0].security.is_empty());
            assert!(engine.committed().players[0].deck.is_empty());
        }
    }
}
