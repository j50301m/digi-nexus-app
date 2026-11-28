//! EX1-017 WereGarurumon（ワーガルルモン） — Digimon / Blue / Lv.5 / DP 7000 / play cost 7 / Ultimate / Vaccine /
//!   [Beastkin].
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [When Digivolving] ＜Draw 1＞. (Draw 1 card from your deck.)
//! Inherited: [When Attacking][Once Per Turn] If you have 8 or more cards in your hand, gain 1 memory.
//! Security: (none)
//!
//! - effect `[When Digivolving]` ＜Draw 1＞: `Op::Draw { n: 1 }`, mandatory (this is ON TOP of the
//!   §8-1-3 digivolve rule-draw the engine already performs).
//! - inherited `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, self-trigger on the attacking
//!   host): if the controller has ≥ 8 cards in hand, gain 1 memory (mandatory — no pick). Reads the
//!   live hand count off `ctx.game`. `once_per_turn: true` = the printed [OPT].

use crate::cards::prelude::*;

fn when_digivolving_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

fn inherited_attacking_gain(ctx: &Ctx) -> RunResult {
    // "If you have 8 or more cards in your hand, gain 1 memory."
    if ctx.game.hand_len(ctx.controller) < 8 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-017",
    name: "ワーガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【進化時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
                "【進化時】《1抽》（從我方的卡組中抽取1張卡片）",
                "【进化时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If you have 8 or more cards in your hand, gain 1 memory.",
                "【アタック時】[ターンに1回]自分の手札が8枚以上のとき、メモリーを+1する。",
                "【攻擊時】［每回合1次］我方手牌8張以上時，記憶體+1。",
                "【攻击时】[每回合1次]当我方持有8张或更多的手牌时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_draw(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attacking_gain(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_entered_turn(1)
    }

    // [When Digivolving]: ＜Draw 1＞ on top of the §8-1-3 rule-draw → deck drops by 2.
    #[test]
    fn digivolving_draws_one_extra() {
        let reg = Registry::new(vec![&CARD, &BASE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX1-017".into()];
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-F".into()]; // 3 cards
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "§8-1-3 rule-draw (1) + ＜Draw 1＞ (1) = 2 cards drawn"
        );
    }

    // Inherited [When Attacking]: with 8+ cards in hand → gain 1 memory.
    #[test]
    fn attacking_gains_memory_with_full_hand() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-017", "T-HOST"])); // host carrying WereGarurumon
        g.players[0].hand = vec!["T-HOST".into(); 8]; // exactly 8 cards
        g.players[1].security = vec!["T-HOST".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().memory, 1, "gained 1 memory (hand ≥ 8)");
    }

    // Negative: fewer than 8 cards in hand → no memory gain.
    #[test]
    fn attacking_no_gain_with_small_hand() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-017", "T-HOST"]));
        g.players[0].hand = vec!["T-HOST".into(); 7]; // only 7
        g.players[1].security = vec!["T-HOST".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().memory, 0, "no gain — hand < 8");
    }
}
