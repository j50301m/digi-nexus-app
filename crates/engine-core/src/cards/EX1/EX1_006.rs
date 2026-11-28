//! EX1-006 Garudamon（ガルダモン） — Red Digimon, Lv.5, DP 7000, play cost 6, Ultimate, Vaccine, [Birdkin].
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] When this Digimon attacks a player, gain 1 memory.
//! Security: (none)
//!
//! - Inherited `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, `ActiveAt::Inherited`,
//!   `once_per_turn`) gated on the DECLARED target being the PLAYER
//!   (`Event::Attacking { target: AttackTarget::Player }`): gain 1 memory
//!   (`Op::GainMemory { delta: 1 }` for the controller). Q3195: [When Attacking] fires BEFORE the
//!   opponent may block, so a blocked attack still gains the memory.

use crate::cards::prelude::*;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Event::Attacking {
        target: AttackTarget::Player,
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing); // only when attacking a player
    };
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-006",
    name: "ガルダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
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
    traits: &[crate::TypeTrait::BIRDKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] When this Digimon attacks a player, gain 1 memory.",
            "【アタック時】[ターンに1回]プレイヤーにアタックしたとき、メモリーを+1する。",
            "【攻擊時】［每回合1次］攻擊玩家時，記憶體+1。",
            "【攻击时】[每回合1次]当攻击玩家时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn gains_one_memory_when_attacking_player() {
        let reg = Registry::new(vec![&CARD, &HOST, &SMALL]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 1; // p0-signed
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["EX1-006", "T-HOST"], false)];
        g.players[1].security = vec!["T-SML".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            e.committed().memory,
            before + 1,
            "controller gained 1 memory from attacking a player"
        );
    }

    #[test]
    fn no_memory_when_attacking_a_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 1;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["EX1-006", "T-HOST"], false)];
        g.players[1].battle = vec![inst(2, &["T-SML"], true)];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            e.committed().memory,
            before,
            "attacked a Digimon ⇒ no memory gained"
        );
    }
}
