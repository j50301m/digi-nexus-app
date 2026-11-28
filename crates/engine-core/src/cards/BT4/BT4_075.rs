//! BT4-075 Blastmon（ブラストモン） — Black Digimon, Lv.6, DP 13000, play cost 13, Mega, [Mineral], Vaccine.
//! Digivolve: cost 3 from a Lv.5 Black.
//! Effect: ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)
//!         [When Attacking] Your opponent may choose 1 of their unsuspended Digimon. If they do,
//!         switch the target of attack to that Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1224, Q1225, Q1226, Q1227, §16-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_075::SWITCH_PROMPT;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // The opponent's own UNSUSPENDED field Digimon are the redirect options.
    let opts: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
    if opts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // The OPPONENT (defender) chooses (0-or-1, optional — Q1227 they may decline).
    let chosen = ctx.pick_from_iids_for_prompt(opp, opts, 0, 1, &SWITCH_PROMPT)?;
    match chosen.first() {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(iid.clone()),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT4-075",
    name: "ブラストモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MINERAL],
    properties: &[Property::SecurityAttack(1)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Your opponent may choose 1 of their unsuspended Digimon. If they do, switch the target of attack to that Digimon.",
            "【アタック時】相手は、アクティブ状態の相手のデジモン1体を選べる。そうしたとき、このアタックの対象をそのデジモンにする。",
            "【攻擊時】對方可選擇對方1隻活動狀態的數碼寶貝。同時，將該數碼寶貝作為此攻擊的對象。",
            "【攻击时】对方可以选择其1只处于活跃状态的数码宝贝。那样做时，将本次攻击的对象转换为该数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Blastmon attacks the PLAYER; the defender redirects the attack onto their own unsuspended
    // Digimon (Q1224). The 13000 Blastmon then deletes it; security is untouched.
    #[test]
    fn opponent_switches_attack_to_own_digimon() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-075"], false));
        g.players[1].battle.push(inst(10, &["T-SML"], false)); // unsuspended redirect option
        g.players[1].security = vec!["x".into(), "x".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "redirected Digimon deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "security untouched (redirected away from player)"
        );
    }

    // The defender declines the switch (Q1227) → the attack proceeds against the player.
    #[test]
    fn opponent_declines_switch() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-075"], false));
        g.players[1].battle.push(inst(10, &["T-SML"], false));
        g.players[1].security = vec!["x".into(), "x".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // Decline (pick nothing).
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "Digimon survives — not redirected"
        );
        // ＜Security Attack +1＞: a player attack checks 2 security cards (1 + 1).
        assert_eq!(
            c.players[1].security.len(),
            0,
            "checked 2 security (Sec A. +1)"
        );
    }
}
