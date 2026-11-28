//! ST1-13 Shadow Wing（シャドーウィング） — Red Option, play cost 1.
//! Effect: [Main] 1 of your Digimon gets +3000 DP for the turn.
//! Security: [Security] All of your Digimon gain <Security Attack +1> until the end
//!           of your next turn.
//! Inherited: (none)
//!
//! [Main]: one chosen friendly Digimon, +3000 DP `Duration::ThisTurn`.
//! [Security]: a board-wide grant — every friendly battle Digimon gets
//! `<Security Attack +1>` (`Kw::SecurityAttack(1)`) for `Duration::UntilNextTurn`.
//! A `[Security]` effect's controller is the security-stack owner (the defender), so
//! "your Digimon" = `ctx.controller`'s Digimon. `UntilNextTurn` (applied during the
//! opponent's turn) downgrades at the next turn transition and expires at the end of
//! the controller's next turn = "until the end of your next turn" (§15-12).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st1_13::BUFF_PROMPT;

pub static CARD: CardDef = CardDef {
    number: "ST1-13",
    name: "シャドーウィング",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(1),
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
                "[Main] 1 of your Digimon gets +3000 DP for the turn.",
                "【メイン】このターンの間、自分のデジモン1体のDPを+3000する。",
                "【主要】此回合內，我方1隻數碼寶貝的DP值+3000。",
                "【主要】本回合中，我方1只数码宝贝的DP+3000。",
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
                "[Security] All of your Digimon gain ＜Security Attack +1＞ (This Digimon checks 1 additional security card) until the end of your next turn.",
                "【セキュリティ】次の自分のターン終了時まで自分のデジモン全ては、≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【安全區】直到下一個我方回合結束為止，我方的數碼寶貝全體獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【安防】直到下个我方的回合结束时为止，我方的所有数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let target =
                    ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PROMPT)?;
                Ok(Outcome::Sequence(
                    target
                        .into_iter()
                        .map(|iid| Op::ModifyDp {
                            iid,
                            delta: 3000,
                            duration: Duration::ThisTurn,
                        })
                        .collect(),
                ))
            },
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    // A6 §4-3-1: "all your Digimon" includes a field Digi-Egg. `all_digimons`
                    // (chooser = controller) applies the same field-Digimon gate everywhere.
                    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
                        suspended: None,
                        recipient: None,
                        controller: ctx.controller,
                        dp: 0,
                        keyword: Some(Kw::SecurityAttack(1)),
                        requires_keyword: None,
                        attack_unsuspended_scope: None,
                        restriction: None,
                        immunity: None,
                        max_digivolution_cards: None,
                        min_level: None,
                        max_level: None,
                        required_trait: None,
                        effect: None,
                        side: AuraSide::Own,
                        duration: Duration::UntilEndOfYourNextTurn,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VAN: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smolmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A field Digi-Egg (printed DP so it's a real battle participant). §4-3-1: on the field
    // it is a Digimon, so "all your Digimon" must include it (F8 A6 sweep).
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_gives_3000_dp_for_the_turn() {
        // Use Shadow Wing as an Option ([Main]): the chosen 1000 Digimon becomes 4000
        // for the turn, so it now WINS a battle vs a 3000 attacker.
        let reg = Registry::new(vec![&CARD, &VAN, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST1-13".into()];
        g.players[0].battle.push(on_field(1, "T-SML")); // 1000, only friendly → forced
        g.memory = 10; // economy-safe: paying the use cost mustn't end the turn (which
        // would clear the ThisTurn buff before we assert it)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Only friendly Digimon (iid 1) is the forced target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(e.committed().players[0].battle[0].buffs().len(), 1); // +3000 applied
        assert_eq!(e.committed().players[0].trash, vec!["ST1-13".to_string()]); // option trashed
    }

    #[test]
    fn security_grants_security_attack_to_all_your_digimon() {
        // p1 (defender) reveals Shadow Wing while p0 checks security: its [Security]
        // grants <Security A. +1> to ALL of p1's Digimon. Verify the effective keyword.
        let reg = Registry::new(vec![&CARD, &VAN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-VAN")); // p0 attacker, 3000
        g.players[1].battle.push(on_field(2, "T-VAN")); // p1 Digimon A
        g.players[1].battle.push(on_field(3, "T-VAN")); // p1 Digimon B
        g.players[1].security = vec!["ST1-13".into()]; // Option ⇒ no Security battle
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        // both of p1's Digimon gain <Security A. +1> through the next own turn.
        for inst in &e.committed().players[1].battle {
            assert!(crate::has_keyword(
                e.committed(),
                &reg,
                inst.iid,
                Property::SecurityAttack(1)
            ));
        }
        assert_eq!(e.committed().players[1].security.len(), 0); // 1 checked → trashed
    }

    #[test]
    fn security_grant_includes_field_digi_egg() {
        // F8 / A6 §4-3-1: "all your Digimon" includes a field Digi-Egg — the [Security]
        // <Security A. +1> grant must reach a DigiEgg sitting in the defender's battle area.
        let reg = Registry::new(vec![&CARD, &VAN, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-VAN")); // p0 attacker, 3000
        g.players[1].battle.push(on_field(2, "T-EGG")); // p1 field Digi-Egg (a Digimon §4-3-1)
        g.players[1].security = vec!["ST1-13".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        // the field Digi-Egg received the <Security A. +1> grant.
        let egg = &e.committed().players[1].battle[0];
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            egg.iid,
            Property::SecurityAttack(1)
        ));
    }
}
