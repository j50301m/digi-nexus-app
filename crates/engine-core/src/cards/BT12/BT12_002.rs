//! BT12-002 DemiVeemon（チビモン） — Blue Digi-Egg, Lv.2, In-Training, [Baby Dragon].
//! [Effect] (none)
//! [Inherited] [When Attacking][Once Per Turn] If you have a green Digimon in play, ＜Draw 1＞.
//! [Security] (none)
//!
//! Inherited `When::WhenAttacking` self-trigger (live while DemiVeemon is a digivolution card under
//! the attacker). Gates "you have a green Digimon in play" (any of the controller's field Digimon with
//! effective colour green), then ＜Draw 1＞. `[Once Per Turn]`.

use crate::cards::prelude::*;

fn when_attacking_draw(ctx: &Ctx) -> RunResult {
    // "If you have a green Digimon in play" — any controller field Digimon with effective green.
    let has_green = !ctx
        .all_digimons(Filter::your_digimon().color(Color::Green))
        .is_empty();
    if !has_green {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-002",
    name: "チビモン",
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
            "[When Attacking][Once Per Turn] If you have a green Digimon in play, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】[ターンに1回]緑の自分のデジモンがいるとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］場上存在我方綠色數碼寶貝時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】[每回合1次]当我方的场上存在绿色数码宝贝时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_draw(ctx),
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
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Attacker over DemiVeemon, a green Digimon in play → ＜Draw 1＞ when attacking.
    #[test]
    fn when_attacking_with_green_draws() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-002", "T-ATK"])); // attacker, egg buried
        g.players[0].battle.push(inst(2, &["T-GRN"])); // a green Digimon in play
        g.players[0].deck = vec!["T-GRN".into(), "T-GRN".into()];
        let before = e_hand_len(&g);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].hand.len(),
            before + 1,
            "drew 1 (green Digimon present)"
        );
    }

    // No green Digimon → no draw.
    #[test]
    fn when_attacking_without_green_no_draw() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-002", "T-ATK"]));
        g.players[0].deck = vec!["T-ATK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().players[0].hand.len(), 0, "no green → no draw");
    }

    fn e_hand_len(g: &Game) -> usize {
        g.players[0].hand.len()
    }
}
