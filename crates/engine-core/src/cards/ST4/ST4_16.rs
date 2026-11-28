//! ST4-16 Electro Shocker（メガブラスター） — Green Option, play cost 5.
//! Effect: [Main] Return 1 of your opponent's suspended Digimon to its owner's hand. Trash
//!         all of the digivolution cards of that Digimon.
//! Security: [Security] Activate this card's [Main] effect.
//! Inherited: (none)
//!
//! [Main]/[Security] share the body: bounce 1 opponent **suspended** Digimon
//! (`Filter::suspended(true)`, M-F) via `Op::ReturnToHand` — the top returns to hand and
//! §4-7-8 trashes its digivolution + link cards automatically (so the printed "Trash all of
//! the digivolution cards" needs no extra op). Run from security the controller is the
//! defender, so "your opponent" = the attacker.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st4_16::BOUNCE_PICK;

fn electro_shocker(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &BOUNCE_PICK,
    )?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::ReturnToHand { iid })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST4-16",
    name: "メガブラスター",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(5),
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
                "[Main] Return 1 of your opponent's suspended Digimon to its owner's hand. Trash all of the digivolution cards of that Digimon.",
                "【メイン】レスト状態の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
                "【主要】將對方1隻休息狀態的數碼寶貝放回手牌。廢除該數碼寶貝持有的進化元卡。",
                "【主要】将对方1只处于休息状态的数码宝贝放回到其手牌中。丢弃该数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| electro_shocker(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| electro_shocker(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_SRC: CardDef = CardDef {
        number: "T-GSRC",
        name: "Gsrcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    #[test]
    fn main_bounces_a_suspended_opponent_and_trashes_its_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &GREEN_SRC, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for cost-5
        g.players[0].battle.push(on_field(1, "T-GSRC", false)); // §4-22 green source
        g.players[0].hand = vec!["ST4-16".into()];
        // a suspended opponent Digimon over an Egg (digivolution card).
        g.players[1]
            .battle
            .push(Instance::new(10, vec!["T-EGG".into(), "T-OPP".into()]).with_suspended(true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Sole suspended opponent Digimon (iid 10) is the forced bounce target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[1].battle.is_empty()); // bounced
        assert!(c.players[1].hand.iter().any(|x| x == "T-OPP")); // top → owner's hand
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG")); // §4-7-8 digivolution card trashed
    }

    // effect[1] [Security]: activates the same bounce-suspended-opponent body from security.
    #[test]
    fn security_bounces_suspended_attacker() {
        let reg = Registry::new(vec![&CARD, &OPP, &EGG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        // unsuspended: it must be, to declare the attack (declaring suspends it)
        g.players[1]
            .battle
            .push(Instance::new(1, vec!["T-EGG".into(), "T-OPP".into()]));
        g.players[0].security = vec!["ST4-16".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.is_empty(),
            "the attacker was bounced via [Security]"
        );
        assert!(c.players[1].hand.iter().any(|x| x == "T-OPP"));
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG"));
    }

    #[test]
    fn cannot_target_an_unsuspended_digimon() {
        // M-F: the only opponent Digimon is UNSUSPENDED ⇒ no legal target ⇒ nothing bounced.
        let reg = Registry::new(vec![&CARD, &GREEN_SRC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(on_field(1, "T-GSRC", false));
        g.players[0].hand = vec!["ST4-16".into()];
        g.players[1].battle.push(on_field(10, "T-OPP", false)); // NOT suspended
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10)); // still on the field
        assert_eq!(c.players[0].trash, vec!["ST4-16".to_string()]); // option still spent
    }
}
