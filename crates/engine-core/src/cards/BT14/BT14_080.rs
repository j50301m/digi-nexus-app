//! BT14-080 Ghoulmon（デスモン） — Digimon / Purple / Lv.6 / DP 11000 / play 11 / Mega / Data / [Demon Lord].
//!   digivolve Purple 3 from Lv.5.
//! [Effect] [When Digivolving][When Attacking][Once Per Turn] For every 10 cards in your trash, trash
//!   the top 3 cards of your opponent's deck.
//!   [When Attacking][Once Per Turn] If your opponent has 10 or more cards in their trash, this
//!   Digimon gains ＜Security A. +1＞ for the turn.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - effect[1] `[When Attacking][Once Per Turn]`: if the OPPONENT's trash ≥ 10, this Digimon gains
//!   ＜Security A. +1＞ for the turn.
//!
//! References: §15-14-1.

use crate::cards::prelude::*;

fn mill_opp_per_ten_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    let my_trash = ctx.game.trash_len(p);
    let ticks = (my_trash / 10) as u8;
    if ticks == 0 {
        return Ok(Outcome::Nothing);
    }
    // "trash the top 3 of your opponent's deck" per 10 cards in your trash → 3·ticks cards.
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: opp,
        n: 3u8.saturating_mul(ticks),
    }]))
}

fn attacking_sec_attack(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let opp_trash = ctx.game.trash_len(opp);
    if opp_trash < 10 {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-080",
    name: "デスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DEMON_LORD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][When Attacking][Once Per Turn]",
                "【進化時】【アタック時】［ターンに1回］",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving][When Attacking][Once Per Turn] For every 10 cards in your trash, trash the top 3 cards of your opponent's deck.",
                "【進化時】【アタック時】［ターンに1回］自分のトラッシュ10枚ごとに、相手のデッキを上から3枚破棄する。",
                "【進化時】【攻擊時】［每回合1次］我方廢卡區每有10張卡片，從對方卡組最上面廢除3張卡片。",
                "【进化时】【攻击时】[每回合1次]我方的废弃区中每有10张卡牌，丢弃对方卡组最上方的3张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If your opponent has 10 or more cards in their trash, this Digimon gains ＜Security A. +1＞ for the turn.",
                "【アタック時】［ターンに1回］相手のトラッシュが10枚以上あるなら、ターン終了まで、このデジモンは≪Sアタック+1≫を得る。",
                "【攻擊時】［每回合1次］若對方廢卡區有10張以上卡片，在回合結束前，此數碼寶貝獲得《S攻擊+1》。",
                "【攻击时】[每回合1次]若对方的废弃区中有10张或更多卡牌，则直到回合结束为止，此数码宝贝获得《安防攻击+1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| mill_opp_per_ten_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| attacking_sec_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Solomon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: 20 cards in your trash → 2 ticks → mill 6 of the opponent's deck.
    #[test]
    fn digivolving_mills_opp_per_ten_trash() {
        let reg = Registry::new(vec![&CARD, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // Lv.5 source
        g.players[0].hand = vec!["BT14-080".into()];
        g.players[0].deck = vec!["T-SRC5".into(); 3]; // §8-1-3 draw
        g.players[0].trash = vec!["X".into(); 20]; // 2 ticks
        g.players[1].deck = vec!["Y".into(); 10];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].deck.len(),
            10 - 6,
            "milled 6 of the opponent's deck (2 ticks × 3)"
        );
    }

    // [When Attacking]: opp trash ≥ 10 → Ghoulmon gains ＜Security A. +1＞.
    #[test]
    fn attacking_grants_security_attack_when_opp_trash_ten() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-080"]));
        g.players[1].trash = vec!["Z".into(); 10];
        g.players[1].deck = vec!["Z".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "Ghoulmon gained ＜Security A. +1＞ (opp trash ≥ 10)"
        );
    }
}
