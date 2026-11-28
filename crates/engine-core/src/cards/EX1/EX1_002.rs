//! EX1-002 Biyomon（ピヨモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, Vaccine, [Bird].
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] When this Digimon attacks a player, ＜Draw 1＞.
//!            (Draw 1 card from your deck.)
//! Security: (none)
//!
//! - Inherited `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, `ActiveAt::Inherited`,
//!   `once_per_turn`) gated on the DECLARED target being the PLAYER
//!   (`Event::Attacking { target: AttackTarget::Player }` — the BT2-015 idiom): ＜Draw 1＞
//!   (`Op::Draw { n: 1 }`). Q3189: [When Attacking] fires BEFORE the opponent may block, so a
//!   blocked attack still draws (the trigger reads the declared player target, not the post-block
//!   state).

use crate::cards::prelude::*;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Event::Attacking {
        target: AttackTarget::Player,
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing); // only when attacking a player
    };
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-002",
    name: "ピヨモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BIRD],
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
            "[When Attacking][Once Per Turn] When this Digimon attacks a player, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】[ターンに1回]プレイヤーにアタックしたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］攻擊玩家時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】[每回合1次]当攻击玩家时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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
    fn draws_one_when_attacking_player() {
        let reg = Registry::new(vec![&CARD, &HOST, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["EX1-002", "T-HOST"], false)];
        g.players[0].deck = vec!["T-SML".into(), "T-SML".into()];
        g.players[1].security = vec!["T-SML".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            1,
            "＜Draw 1＞ from attacking a player"
        );
    }

    #[test]
    fn no_draw_when_attacking_a_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["EX1-002", "T-HOST"], false)];
        g.players[0].deck = vec!["T-SML".into(), "T-SML".into()];
        g.players[1].battle = vec![inst(2, &["T-SML"], true)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[0].hand.is_empty(),
            "no draw vs a Digimon"
        );
    }
}
