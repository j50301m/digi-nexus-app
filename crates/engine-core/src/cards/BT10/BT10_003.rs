//! BT10-003 Pickmons（ピックモンズ） — Yellow Digi-Egg, Lv.2, In-Training, [Minor]/[Xros Heart].
//! Effect: (none)
//! Inherited: [When Attacking] If this Digimon has [Xros Heart] in its traits, ＜Draw 1＞.
//! Security: (none)

use crate::cards::prelude::*;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "this Digimon has [Xros Heart] in its traits" — the carrying instance's active top card.
    let has_xh = top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| crate::card_query::catalog::bt10_003::TRAIT_EXACT_1.matches(&d));
    if has_xh {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT10-003",
    name: "ピックモンズ",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MINOR, crate::TypeTrait::XROS_HEART],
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
            "[When Attacking] If this Digimon has [Xros Heart] in its traits, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】このデジモンが特徴に「クロスハート」を持つとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】此數碼寶貝擁有「Xros Heart」的特徵時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】当此数码宝贝拥有“Xros Heart”特征时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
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

    static XH: CardDef = CardDef {
        number: "T-XH",
        name: "XrosHeartmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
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
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn xros_heart_carrier_draws_on_attack() {
        let reg = Registry::new(vec![&CARD, &XH, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["BT10-003", "T-XH"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[0].deck = vec!["T-FOE".into(); 3];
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
            "[Xros Heart] carrier draws 1"
        );
    }

    #[test]
    fn non_xros_heart_carrier_no_draw() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["BT10-003", "T-PL"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[0].deck = vec!["T-FOE".into(); 3];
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
            "no [Xros Heart] trait → no draw"
        );
    }
}
