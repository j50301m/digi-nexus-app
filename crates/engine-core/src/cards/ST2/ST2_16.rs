//! ST2-16 Cocytus Breath（コキュートスブレス） — Blue Option, play cost 7.
//! Effect: [Main] Return 1 of your opponent's Digimon to its owner's hand. (Trash all of
//!         the digivolution cards of that Digimon.)
//! Security: [Security] Activate this card's [Main] effect.
//! Inherited: (none)
//!
//! [Main]/[Security] share the body: bounce 1 opponent Digimon (`Op::ReturnToHand` — the
//! top returns to hand and §4-7-8 trashes its digivolution + link cards). When run from
//! security the controller is the defender, so "your opponent" = the attacker.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st2_16::RETURN_PROMPT;

fn cocytus_breath(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RETURN_PROMPT)?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::ReturnToHand { iid })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST2-16",
    name: "コキュートスブレス",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(7),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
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
                "[Main] Return 1 of your opponent's Digimon to its owner's hand. (Trash all of the digivolution cards of that Digimon.)",
                "【メイン】相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
                "【主要】使對方1隻數碼寶貝回到手牌中。該數碼寶貝所持有的進化元要廢除。",
                "【主要】将对方的1只数码宝贝放回到其手牌中，丢弃该数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| cocytus_breath(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| cocytus_breath(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Blumon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn one(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_bounces_opponent_top_and_trashes_its_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &BLUE, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom so the cost-7 doesn't end the turn
        g.players[0].hand = vec!["ST2-16".into()];
        g.players[0].battle.push(one(1, "T-BLU")); // §4-22 Blue colour requirement
        // top Blumon over an Egg
        g.players[1]
            .battle
            .push(Instance::new(10, vec!["T-EGG".into(), "T-BLU".into()]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Only opponent Digimon (iid 10) is the forced bounce target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[1].battle.is_empty()); // bounced
        assert!(c.players[1].hand.iter().any(|x| x == "T-BLU")); // top → owner's hand
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG")); // §4-7-8 digivolution card trashed
        assert_eq!(c.players[0].trash, vec!["ST2-16".to_string()]); // option used
    }

    // box #1 [Security]: checked on the opponent's attack, the same body bounces the ATTACKER (from
    // the defender's seat "your opponent" is the attacking player).
    #[test]
    fn security_bounces_the_attacker() {
        let reg = Registry::new(vec![&CARD, &BLUE, &EGG]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        // the attacker, over an Egg
        g.players[1]
            .battle
            .push(Instance::new(10, vec!["T-EGG".into(), "T-BLU".into()]));
        g.players[0].security = vec!["ST2-16".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.is_empty(),
            "the attacker was bounced mid-attack"
        );
        assert!(c.players[1].hand.iter().any(|x| x == "T-BLU"));
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-EGG"),
            "§4-7-8 its digivolution card was trashed"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the security card checked"
        );
    }
}
