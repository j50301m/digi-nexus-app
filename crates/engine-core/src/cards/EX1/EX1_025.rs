//! EX1-025 Salamon（プロットモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mammal], Vaccine.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If you have 3 or more security cards, ＜Draw 1＞.
//!            (Draw 1 card from your deck.)
//! Security: (none)
//!
//! Inherited `[When Attacking][Once Per Turn]` (`ActiveAt::Inherited`, `once_per_turn: true`,
//! BT3-003 idiom, inverted threshold): a static read of the attacking controller's own security
//! count — if ≥ 3, ＜Draw 1＞ (`Op::Draw{n:1}`). Below 3 ⇒ no op.

use crate::cards::prelude::*;

fn when_attacking_draw_if_high_security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.security_len(p) < 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-025",
    name: "プロットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::MAMMAL],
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
            "[When Attacking][Once Per Turn] If you have 3 or more security cards, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】[ターンに1回]自分のセキュリティが3枚以上のとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］我方安全區有3張卡片以上時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】[每回合1次]当我方持有3张或更多的安防卡牌时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_draw_if_high_security(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 top carrying EX1-025 as a digivolution card (so the inherited box is active).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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

    // Inherited [When Attacking]: with 3 security cards, attacking the opponent triggers ＜Draw 1＞.
    #[test]
    fn attacking_with_three_security_draws() {
        let reg = Registry::new(vec![&CARD, &TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 20;
        let mut atk = inst(1, &["EX1-025", "T-TOP"]);
        atk.entered_turn = 0; // not summoning-sick
        g.players[0].battle.push(atk);
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()]; // 3
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "≥3 security ⇒ ＜Draw 1＞"
        );
    }

    // Inherited negative: with only 2 security cards, no draw.
    #[test]
    fn attacking_with_two_security_no_draw() {
        let reg = Registry::new(vec![&CARD, &TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 20;
        let mut atk = inst(1, &["EX1-025", "T-TOP"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()]; // 2
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            deck_before,
            "<3 security ⇒ no draw"
        );
    }
}
