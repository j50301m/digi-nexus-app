//! BT3-002 DemiVeemon（チビモン） — Blue Digi-Egg, Lv.2, In-Training, [Baby Dragon].
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If this Digimon has ＜Jamming＞, trigger ＜Draw 1＞.
//!            (Draw 1 card from your deck.)
//! Security: (none)

use crate::cards::prelude::*;

fn when_attacking_draw_if_jamming(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.has_keyword(&me, Property::Jamming) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-002",
    name: "チビモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Blue],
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
            "【攻擊時】[每回合1次]",
            "【攻击时】［每回合1次］",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If this Digimon has ＜Jamming＞, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】[ターンに1回]このデジモンが≪ジャミング≫を持つとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】[每回合1次]此數碼寶貝持有《干擾》時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】［每回合1次］当此数码宝贝拥有《干扰》效果时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_draw_if_jamming(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 carrier with printed ＜Jamming＞ — DemiVeemon sits under it as an inherited card.
    static JAM_TOP: CardDef = CardDef {
        number: "T-JTOP",
        name: "Jamtopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Jamming],
        ..CardDef::EMPTY
    };
    // A plain Lv.3 carrier (no ＜Jamming＞) — the conditional must NOT draw.
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PTOP",
        name: "Plaintopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn draws_when_carrier_has_jamming() {
        let reg = Registry::new(vec![&CARD, &JAM_TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle = vec![inst(1, &["BT3-002", "T-JTOP"])];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "drew 1");
        assert_eq!(c.players[0].deck.len(), 1);
    }

    #[test]
    fn no_draw_without_jamming() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle = vec![inst(1, &["BT3-002", "T-PTOP"])];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(e.committed().players[0].hand.len(), 0, "no draw");
    }
}
