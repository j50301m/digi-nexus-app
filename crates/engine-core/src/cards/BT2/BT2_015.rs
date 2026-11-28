//! BT2-015 Garudamon（ガルダモン） — Red Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Birdkin].
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: [When Attacking] When this Digimon attacks a player, trigger ＜Draw 1＞. (Draw 1 card
//!         from your deck.)
//! Inherited: (none)
//! Security: (none)
//!
//! `[When Attacking]` self-trigger gated on the declared target being the PLAYER
//! (`Event::Attacking { target: AttackTarget::Player }`): ＜Draw 1＞ (`Op::Draw { n: 1 }`).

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
    number: "BT2-015",
    name: "ガルダモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    colors: &[Color::Red],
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
            "[When Attacking] When this Digimon attacks a player, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】プレイヤーにアタックしたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】攻擊玩家時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】当攻击对方的玩家时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["BT2-015"], false)];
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
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "＜Draw 1＞ from attacking a player"
        );
    }

    #[test]
    fn no_draw_when_attacking_a_digimon() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["BT2-015"], false)];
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
