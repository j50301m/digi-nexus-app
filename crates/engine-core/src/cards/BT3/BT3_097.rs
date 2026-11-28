//! BT3-097 A Delicate Plan（緻密な戦術） — Red Option, play cost 1.
//! Effect: [Main] 1 of your Digimon gains "This Digimon doesn't activate the [Security] effects of
//!         any Option cards it checks" for the turn.
//! Inherited: (none)
//! Security: [Security] Add this card to your hand.
//!
//! - `[Main]` (NEW-1): a mandatory labeled pick of 1 of your Digimon, granted
//!   `BuffKind::SuppressCheckedOptionSecurity` for the turn via `Op::GrantSuppressCheckedOptionSecurity`
//!   (§13-1-8-2). The buff surfaces as the printed `Modifier::SuppressCheckedOptionSecurity`, which the
//!   existing `suppresses_checked_option_security` reader (ST13-05/BT1-025 path) reads with no new branch.
//!   No candidate ⇒ no-op (do-what-you-can).
//! - `[Security]`: `Op::ReturnThisSecurityCard` adds the revealed card to its owner's hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_097::GRANT_PICK;

fn a_delicate_plan(ctx: &Ctx) -> RunResult {
    // "1 of your Digimon gains …" — a mandatory pick (do-what-you-can: no candidate ⇒ no-op).
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantSuppressCheckedOptionSecurity {
            targets: vec![target],
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-097",
    name: "緻密な戦術",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to your hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】效果。」的效果。\n【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] 1 of your Digimon gains \"This Digimon doesn't activate the [Security] effects of any Option cards it checks\" for the turn.",
                "【メイン】このターンの間、自分のデジモン1体は、「このデジモンがチェックしたオプションカードの【セキュリティ】効果は発揮しない。」の効果を得る。",
                "【主要】此回合內，我方1隻數碼寶貝獲得「此數碼寶貝確認過的行動卡片不會發揮",
                "【主要】本回合中，我方的1只数码宝贝获得“此数码宝贝判定的选项卡牌不发动【安防】效果。”的效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| a_delicate_plan(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A red Lv.3 attacker (the §4-22 red source + the grant target). It checks security on attack.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A security Option that would (if checked) trash the attacker. With the grant, it is suppressed.
    static SEC_OPTION: CardDef = CardDef {
        number: "T-SECOPT",
        name: "Secoptmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    // [Security] delete the attacking Digimon (the checker). A `[Security]` run carries
                    // `Event::Attacking { iid: attacker, .. }` (security.rs).
                    let crate::LiveEvent::Attacking { iid, .. } = &ctx.event else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: iid.clone(),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main] grants the marker; the attacker then checks a security Option whose [Security] is
    // suppressed (the Option is still trashed, §13-1-8-4, but its effect does not fire — the
    // attacker survives). Revert the NEW-1 BuffKind arm / grant op and the attacker is deleted.
    #[test]
    fn grant_suppresses_checked_option_security() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &SEC_OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-ATK"]));
        g.players[0].hand = vec!["BT3-097".into()];
        g.players[1].security = vec!["T-SECOPT".into()]; // the defender's only security card
        let mut e = Engine::new(g, &reg);
        // Use the Option, granting the marker to the attacker.
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                other => panic!("unexpected {other:?}"),
            };
        }
        // Now attack the player → the attacker checks T-SECOPT, whose [Security] is suppressed.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // The attacker survived (the security Option's [Security] did NOT delete it).
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "attacker survived the suppressed [Security]"
        );
        // §13-1-8-4: the revealed Option is still trashed.
        assert!(c.players[1].trash.iter().any(|x| x == "T-SECOPT"));
    }

    // [Security] adds this card to its owner's hand (and suppresses the §13-1-8-4 trash).
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-ATK"]));
        g.players[1].security = vec!["BT3-097".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT3-097"));
        assert!(!c.players[1].trash.iter().any(|x| x == "BT3-097"));
    }
}
