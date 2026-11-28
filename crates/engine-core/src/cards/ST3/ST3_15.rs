//! ST3-15 Holy Flame（ホーリーフレイム） — Yellow Option, play cost 2.
//! Effect: [Main] 1 of your opponent's Digimon gains <Security Attack -3> (This Digimon
//!         checks 3 fewer security cards) until the end of your opponent's next turn.
//! Inherited: (none)
//! Security: [Security] All of your opponent's Digimon gain <Security Attack -1> (This
//!           Digimon checks 1 fewer security card) for the turn.
//!
//! Both are `Op::GrantKeyword` with a NEGATIVE `Kw::SecurityAttack` (§16-4: a negative
//! result floors the actual check count at 0). [Main] grants -3 to one chosen opponent
//! Digimon until the end of the opponent's next turn (`Duration::UntilEndOfOpponentsNext
//! Turn`); [Security] grants -1 to ALL the controller's opponents for the turn.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st3_15::SA_MINUS3_PROMPT;

/// [Main]: grant <Security Attack -3> to 1 opponent Digimon until end of opponent's next turn.
fn main_grant(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SA_MINUS3_PROMPT)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::SecurityAttack(-3),
                duration: Duration::UntilEndOfOpponentsNextTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// [Security]: grant <Security Attack -1> to ALL opponent Digimon for the turn.
fn sec_grant(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: Some(Kw::SecurityAttack(-1)),
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Opponent,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST3-15",
    name: "ホーリーフレイム",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(2),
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
                "[Main] 1 of your opponent's Digimon gains ＜Security Attack -3＞ (This Digimon checks 3 fewer security cards) until the end of your opponent's next turn.",
                "【メイン】次の相手のターン終了時まで、相手のデジモン1体に≪セキュリティアタック-3≫（このデジモンがチェックするセキュリティの枚数-3）を与える。",
                "【主要】在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-3》（此數碼寶貝進行確認安全區的張數-3）。",
                "【主要】直到下个对方的回合结束时为止，给与对方的1只数码宝贝《安防攻击-3》（此数码宝贝判定安防卡牌的张数-3）效果。",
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
                "[Security] All of your opponent's Digimon gain ＜Security Attack -1＞ (This Digimon checks 1 fewer security card) for the turn.",
                "【セキュリティ】このターンの間、相手のデジモン全てに≪セキュリティアタック-1≫（このデジモンがチェックするセキュリティの枚数-1）を与える。",
                "【安全區】此回合內，造成對方的數碼寶貝全體《安全區攻擊-1》（此數碼寶貝進行確認安全區的張數-1）。",
                "【安防】本回合中，给与对方的所有数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| sec_grant(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YDIGI: CardDef = CardDef {
        number: "T-YDG",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }
    fn has_sec_attack(g: &Game, reg: &Registry, inst: &Instance, v: i32) -> bool {
        crate::has_keyword(g, reg, inst.iid, Property::SecurityAttack(v))
    }

    #[test]
    fn main_grants_minus3_and_target_checks_zero_security() {
        // p0 grants <Security A. -3> to p1's Digimon; on p1's next turn that Digimon checks
        // 1 + (-3) → 0 security (§16-4 floor). The grant survives into the opponent's turn
        // (UntilEndOfOpponentsNextTurn).
        let reg = Registry::new(vec![&CARD, &YDIGI, &FOE, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["ST3-15".into()];
        g.players[0].battle.push(on_field(1, "T-YDG")); // §4-22 Yellow source
        g.players[1].battle.push(on_field(10, "T-FOE")); // gets -3
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Only opponent Digimon (iid 10) is the forced <Security A. -3> target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(has_sec_attack(
            e.committed(),
            &reg,
            &e.committed().players[1].battle[0],
            -3
        ));

        // p1's turn: the -3 Digimon attacks p0 and checks 0 security.
        let mut g2 = e.committed().clone();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.memory = -3; // p1's turn: memory on p1's side (else §16-16 `turn_should_end` bars the attack)
        g2.players[0].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(
            e2.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e2.committed().players[0].security.len(), 2); // 0 checked (1-3 floored to 0)
    }

    // The §16-4 floor, driven so the attack is provably legal (memory on the CURRENT turn holder's
    // side, §16-16) and really declared: the attacker SUSPENDS (the declaration cost), yet checks
    // 1 + (-3) → 0 security cards.
    #[test]
    fn minus3_target_really_attacks_and_checks_zero_security() {
        let reg = Registry::new(vec![&CARD, &YDIGI, &FOE, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["ST3-15".into()];
        g.players[0].battle.push(on_field(1, "T-YDG")); // §4-22 Yellow source
        g.players[1].battle.push(on_field(10, "T-FOE")); // gets -3
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(has_sec_attack(
            e.committed(),
            &reg,
            &e.committed().players[1].battle[0],
            -3
        ));

        // p1's turn with memory on p1's side (§16-16) so the -3 Digimon's attack stays legal.
        let mut g2 = e.committed().clone();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.memory = -3;
        g2.players[0].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(
            e2.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        let c = e2.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the attack was really declared (the attacker suspended)"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "0 security checked (1 - 3 floored to 0, §16-4)"
        );
    }

    #[test]
    fn security_grants_minus1_to_all_opponents() {
        // p0 attacks p1; p1 reveals Holy Flame → all of p1's opponents (p0's Digimon) gain
        // <Security A. -1> for the turn.
        let reg = Registry::new(vec![&CARD, &YDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-YDG")); // p0 attacker
        g.players[0].battle.push(on_field(2, "T-YDG")); // another p0 Digimon
        g.players[1].security = vec!["ST3-15".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(has_sec_attack(
            e.committed(),
            &reg,
            &c.players[0].battle[0],
            -1
        ));
        assert!(has_sec_attack(
            e.committed(),
            &reg,
            &c.players[0].battle[1],
            -1
        ));
    }
}
