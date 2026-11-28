//! BT10-002 Bebydomon（ベビドモン） — Blue Digi-Egg, Lv.2, In-Training, [Baby Dragon].
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If your opponent has 2 or more Digimon in play,
//!            ＜Draw 1＞.
//! Security: (none)
//!
//! The egg's printed `[When Attacking]` IS its inherited box (`ActiveAt::Inherited`, a self-trigger
//! on the carrier when it attacks). Gate: the controller's opponent has ≥2 field Digimon → ＜Draw 1＞.
//! `[Once Per Turn]` throttles it.

use crate::cards::prelude::*;

fn when_attacking(ctx: &Ctx) -> RunResult {
    // "your opponent has 2 or more Digimon in play" — count the controller's opponent's field Digimon.
    let opp_count = ctx.all_digimons(Filter::opponent_digimon()).len();
    if opp_count >= 2 {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT10-002",
    name: "ベビドモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BABY_DRAGON],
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
            "[When Attacking][Once Per Turn] If your opponent has 2 or more Digimon in play, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】[ターンに1回]相手のデジモンが2体以上いるとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］場上存在對方的數碼寶貝2隻以上時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】[每回合1次]当对方的场上存在2只或更多数码宝贝时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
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

    // Attacking with ≥2 opponent Digimon → ＜Draw 1＞.
    #[test]
    fn draws_when_opponent_has_two_digimon() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        // Attacker carries Bebydomon as a digivolution card (its inherited box).
        g.players[0]
            .battle
            .push(inst(1, &["BT10-002", "T-ATK"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        g.players[0].deck = vec!["T-FOE".into(); 4];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            before + 1,
            "drew 1 (opp has 2 Digimon)"
        );
    }

    // Only 1 opponent Digimon → no draw.
    #[test]
    fn no_draw_with_one_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["BT10-002", "T-ATK"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[0].deck = vec!["T-FOE".into(); 4];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            before,
            "no draw (only 1 opp Digimon)"
        );
    }
}
