//! BT5-005 Tsumemon（ツメモン） — Black Digi-Egg, Lv.2, In-Training, [Unidentified].
//! Effect: [When Attacking][Once Per Turn] If this Digimon has [Unidentified] in its type, trigger
//!         ＜Draw 1＞. (Draw 1 card from your deck.)
//! Inherited: (none — a Digi-Egg's printed effect IS its inherited effect)
//! Security: (none)

use crate::cards::prelude::*;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "[Unidentified] in its type" — the carrier's effective traits (NOT its name).
    let has_type = top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| crate::card_query::catalog::bt5_005::TRAIT_EXACT_1.matches(&d));
    if !has_type {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-005",
    name: "ツメモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If this Digimon has [Unidentified] in its type, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】［ターンに1回］このデジモンが特徴に「種族不明」を持つとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］此數碼寶貝擁有「種族不明」的特徵時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】[每回合1次]当此数码宝贝拥有“种族不明”特征时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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

    static UNID: CardDef = CardDef {
        number: "T-UNID",
        name: "Unidmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::UNIDENTIFIED],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game_with(top: &str) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT5-005", top]));
        g.players[0].deck = vec!["T-PLN".into(); 3];
        g.players[1].security = vec!["T-PLN".into()];
        g
    }

    #[test]
    fn draws_when_carrier_has_unidentified_type() {
        let reg = Registry::new(vec![&CARD, &UNID, &PLAIN]);
        let g = game_with("T-UNID");
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].hand.len(),
            before + 1,
            "drew via Unidentified"
        );
    }

    #[test]
    fn no_draw_without_unidentified_type() {
        let reg = Registry::new(vec![&CARD, &UNID, &PLAIN]);
        let g = game_with("T-PLN");
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].hand.len(),
            before,
            "no Unidentified — no draw"
        );
    }
}
