//! ST19-01 Kyaromon（キャロモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser][LIBERATOR].
//! Inherited: [When Attacking] [Once Per Turn] If you have another Digimon, ＜Draw 1＞.
//!            (Draw 1 card from your deck.)

use crate::cards::prelude::*;

// [When Attacking] [Once Per Turn] If you have another Digimon, ＜Draw 1＞.
fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "another Digimon" — at least one of your field Digimon besides the attacker.
    if ctx
        .all_digimons(Filter::your_digimon().exclude(Some(host)))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST19-01",
    name: "キャロモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Yellow],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] If you have another Digimon, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】[ターンに1回]他の自分のデジモンがいるなら、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］若場上存在我方其他數碼寶貝，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】[每回合1次]若我方的场上存在其它数码宝贝，则《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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

    static ROOKIE: CardDef = CardDef {
        number: "T-RK",
        name: "Rookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Attacker carries Kyaromon as a digivolution card; with another friendly Digimon out, attacking
    // the player draws 1 (inherited [When Attacking]).
    #[test]
    fn inherited_when_attacking_draws_with_another_digimon() {
        let reg = Registry::new(vec![&CARD, &ROOKIE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        // iid 1 = Rookie over Kyaromon (attacker), iid 2 = another friendly Digimon.
        g.players[0].battle = vec![
            inst(1, &["ST19-01", "T-RK"], false),
            inst(2, &["T-RK"], false),
        ];
        g.players[0].deck = vec!["T-RK".into(), "T-RK".into()];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            before + 1,
            "inherited [When Attacking] drew 1 card"
        );
    }

    // With NO other Digimon, the inherited draw does nothing.
    #[test]
    fn inherited_when_attacking_no_other_digimon_no_draw() {
        let reg = Registry::new(vec![&CARD, &ROOKIE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST19-01", "T-RK"], false)];
        g.players[0].deck = vec!["T-RK".into()];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            before,
            "no other Digimon ⇒ no draw"
        );
    }
}
