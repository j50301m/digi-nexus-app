//! BT5-001 Koromon（コロモン） — Red Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: [When Attacking][Once Per Turn] If this Digimon has [Omnimon] or [Greymon] (other than
//!         [DoruGreymon], [BurningGreymon], or [DexDoruGreymon]) in its name, trigger ＜Draw 1＞.
//!         (Draw 1 card from your deck.)
//! Inherited: (none — a Digi-Egg's printed effect IS its inherited effect)
//! Security: (none)

use crate::card_query::catalog::bt5_001 as query;
use crate::cards::prelude::*;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "「オメガモン」 or 「グレイモン」 in its name" — the carrier's active top card name.
    let qualifies = top_card_def(ctx.game, ctx.registry, me).is_some_and(|d| {
        d.matches_name(&query::NAME_CONTAINS_OMNIMON)
            || greymon_named(&d, &crate::card_query::catalog::bt5_001::NAME_CONTAINS_1)
    });
    if !qualifies {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-001",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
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
            "[When Attacking][Once Per Turn] If this Digimon has [Omnimon] or [Greymon] (other than [DoruGreymon], [BurningGreymon], or [DexDoruGreymon]) in its name, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】［ターンに1回］このデジモンが名称に「グレイモン」か「オメガモン」を含むとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］此數碼寶貝在名稱包含「暴龍獸」或「奧米加獸」時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】[每回合1次]当此数码宝贝的名称中包含“暴龙兽”或“奥米加兽”时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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

    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // ドルグレモン: an English "Greymon" that holds no 「グレイモン」 — must NOT qualify.
    static DORU: CardDef = CardDef {
        number: "T-DORU",
        name: "ドルグレモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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
        // Koromon under the named top; the attacker has been on the field (no summoning sickness).
        let mut a = inst(1, &["BT5-001", top]);
        a.entered_turn = 0;
        g.players[0].battle.push(a);
        g.players[0].deck = vec!["T-GREY".into(); 3];
        g.players[1].security = vec!["T-GREY".into()];
        g
    }

    #[test]
    fn draws_when_carrier_is_a_greymon() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &DORU]);
        let g = game_with("T-GREY");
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
            "＜Draw 1＞ fired (carrier name has [Greymon])"
        );
    }

    #[test]
    fn no_draw_when_carrier_is_excluded_greymon() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &DORU]);
        let g = game_with("T-DORU");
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
            "ドルグレモン holds no 「グレイモン」 — no draw"
        );
    }
}
