//! BT13-005 Dorimon（ドリモン） — Black Digi-Egg, Lv.2, In-Training, [Lesser]/[X Antibody].
//! Effect: (none)
//! Inherited: [When Attacking] If this Digimon has 4 or more digivolution cards, ＜Draw 1＞. (Draw 1
//!            card from your deck.)
//! Security: (none)

use crate::cards::prelude::*;

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if digivolution_card_count(ctx.game, me) < 4 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-005",
    name: "ドリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If this Digimon has 4 or more digivolution cards, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】このデジモンの進化元が4枚以上あるなら、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】若此數碼寶貝的進化元有4張以上，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】若此数码宝贝持有4张或更多进化源，则《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static DV: CardDef = CardDef {
        number: "T-DV",
        name: "Dvmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // With Dorimon + 4 more cards under the top (≥4 dv cards) → drawing on attack.
    #[test]
    fn draws_when_4_plus_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &TOP, &DV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 10;
        // Stack: [Dorimon, DV, DV, DV, TOP] → 4 digivolution cards under the top.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT13-005", "T-DV", "T-DV", "T-DV", "T-TOP"]));
        g.players[0].deck = vec!["T-DV".into(), "T-DV".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().players[0].deck.len(), 1, "drew 1 on attack");
    }

    // With only 3 digivolution cards → no draw.
    #[test]
    fn no_draw_below_4() {
        let reg = Registry::new(vec![&CARD, &TOP, &DV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT13-005", "T-DV", "T-DV", "T-TOP"])); // 3 dv cards
        g.players[0].deck = vec!["T-DV".into(), "T-DV".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[0].deck.len(),
            2,
            "no draw below 4 dv cards"
        );
    }
}
