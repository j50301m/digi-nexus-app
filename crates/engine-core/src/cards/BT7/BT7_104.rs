//! BT7-104 Metal Cannon（メタルキャノン） — Black Option, play cost 2.
//! Effect: [Main] Choose 1 of your Digimon with [X-Antibody] in its traits. Then, ＜Draw 1＞ for each
//!         of that Digimon's digivolution cards. (Draw 1 card from your deck.)
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - `[Main]` (`ActiveAt::Hand`): a mandatory labeled pick of 1 of your [X-Antibody]-trait Digimon
//!   (trait STRING via `Filter::with_trait`), then ＜Draw 1＞ per digivolution card UNDER that
//!   Digimon's top (`digivolution_card_count`, = `stack.len() - 1`). Snapshot the count at pick time
//!   (pure run). 0 digivolution cards ⇒ no draw; no [X-Antibody] Digimon ⇒ no-op.
//! - `[Security]`: `Op::ReturnThisSecurityCard` adds the revealed card to its owner's hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_104::CHOOSE_PICK;

fn metal_cannon(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt7_104::TRAIT_EXACT_1),
        false,
        &CHOOSE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    // ＜Draw 1＞ per digivolution card under that Digimon's top (snapshot now).
    let n = digivolution_card_count(ctx.game, target) as u8;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-104",
    name: "メタルキャノン",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Choose 1 of your Digimon with [X-Antibody] in its traits. Then, ＜Draw 1＞ for each of that Digimon's digivolution cards. (Draw 1 card from your deck.)",
                "【メイン】特徴に「X抗体」を持つ自分のデジモン1体を選ぶ。そのデジモンの持つ進化元1枚ごとに、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【主要】選擇我方1隻擁有「X抗體」特徵的數碼寶貝。該數碼寶貝每持有1張進化元，《1抽》（從我方的卡組中抽取1張卡片）",
                "【主要】选择我方1只拥有“X抗体”特征的数码宝贝。该数码宝贝每持有1张进化源，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| metal_cannon(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A black [X-Antibody] Digimon — satisfies §4-22 (black) AND is the chooseable target.
    static XANTI: CardDef = CardDef {
        number: "T-XA",
        name: "XAntimon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A plain black Digimon (no [X-Antibody]) — a §4-22 source but NOT a legal choose target.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: an [X-Antibody] Digimon with 2 digivolution cards → ＜Draw 1＞ × 2.
    #[test]
    fn main_draws_one_per_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &XANTI, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-104".into()];
        // top + 2 digivolution cards under it = 2 draws.
        g.players[0]
            .battle
            .push(inst(1, &["T-PLN", "T-PLN", "T-XA"]));
        g.players[0].deck = vec!["T-PLN".into(); 5];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(r, StepResult::Idle);
        // The Option leaves the hand (used) and 2 cards are drawn: hand = before - 1 + 2.
        assert_eq!(
            e.committed().players[0].hand.len(),
            before - 1 + 2,
            "drew 1 per digivolution card"
        );
    }

    // [Main]: an [X-Antibody] Digimon with NO digivolution cards → no draw.
    #[test]
    fn main_no_draw_with_no_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &XANTI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-104".into()];
        g.players[0].battle.push(inst(1, &["T-XA"])); // top only
        g.players[0].deck = vec!["T-XA".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].hand.len(),
            0,
            "no draw (0 digivolution cards), Option used"
        );
    }

    // [Security]: the revealed card returns to its owner's hand.
    #[test]
    fn security_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLN"]));
        g.players[0].security = vec!["BT7-104".into()];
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
        assert!(e.committed().players[0].hand.iter().any(|x| x == "BT7-104"));
    }
}
