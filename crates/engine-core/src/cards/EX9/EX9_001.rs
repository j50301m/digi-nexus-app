//! EX9-001 Koromon（コロモン） — Red Digi-Egg, In-Training, Lesser/DM/Ver.1.
//! Effect: (none printed)
//! Inherited: [When Attacking] [Once Per Turn] This Digimon with face-down digivolution cards may
//!            digivolve into a [Ver.1] trait Digimon card in the hand with the digivolution cost
//!            reduced by 1.
//! Security: (none)
//!
//! References: Q4741.

use crate::cards::prelude::*;

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "This Digimon WITH FACE-DOWN digivolution cards may digivolve …" — gate on ≥1 face-down card.
    if facedown_digivolution_count(ctx.game, &host) == 0 {
        return Ok(Outcome::Nothing);
    }
    egg_digivolve_into_hand(
        ctx,
        host,
        &crate::card_query::catalog::ex9_001::TRAIT_EXACT_1,
        &crate::effect_evolution::catalog::ex9_001::RESPECT,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX9-001",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_1,
    ],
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
            "[When Attacking] [Once Per Turn] This Digimon with face-down digivolution cards may digivolve into a [Ver.1] trait Digimon card in the hand with the digivolution cost reduced by 1.",
            "【アタック時】[ターンに1回]裏向きの進化元を持つこのデジモンを手札の特徴に「Ver.1」を持つデジモンカードに支払う進化コスト-1で進化できる。",
            "【攻擊時】［每回合1次］持有背面朝上進化元的此數碼寶貝可以耗費進化消耗值-1進化成手牌中擁有「Ver.1」特徵的數碼寶貝卡。",
            "【攻击时】[每回合1次]可以将持有正面朝下的进化源的此数码宝贝以需支付的进化费用-1进化成手牌中拥有“Ver.1”特征的数码宝贝卡牌。",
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

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    // A Lv.4 [Ver.1] card the host (Lv.3 red) may digivolve into (red Lv.3, cost 2).
    static VER1_TARGET: CardDef = CardDef {
        number: "T-VER1",
        name: "Ver1mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DM, crate::TypeTrait::VER_1],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], facedown: usize) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_facedown_digivolution((0..facedown).map(|_| "T-HOST".to_string()).collect())
    }

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn board(facedown: usize) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 40;
        // Host (top) over Koromon, optionally with a face-down digivolution card.
        g.players[0]
            .battle
            .push(inst(1, &["EX9-001", "T-HOST"], facedown));
        g.players[0].hand = vec!["T-VER1".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 bonus draw
        g.players[1].security = vec!["T-FILL".into()]; // so the check doesn't end the game
        g
    }

    // Host carries Koromon + a face-down dv card → its attack may digivolve into the [Ver.1] hand
    // card at cost −1 (printed 2 → 1).
    #[test]
    fn inherited_attack_digivolve_reduced() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER1_TARGET, &FILL]);
        let mut e = Engine::new(board(1), &reg);
        let before = e.committed().memory;
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the host is still on the board");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-VER1"),
            "the host digivolved into the [Ver.1] hand card mid-attack"
        );
        assert_eq!(before - c.memory, 1, "printed cost 2 reduced by 1");
        assert!(c.players[0].hand.iter().all(|x| x != "T-VER1"));
    }

    #[test]
    fn local_egg_discount_stacks_with_the_current_digivolve_discount() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER1_TARGET, &FILL]);
        let mut g = board(1);
        g.next_digivolve_discount = 2; // EX9-070's already-declared same-digivolve reduction.
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        assert_eq!(
            e.committed().memory,
            6,
            "printed 2 - egg 1 - current 2 floors at zero"
        );
        assert_eq!(e.committed().next_digivolve_discount, 0);
    }

    // No face-down digivolution card → the ability can't be used, and the attack runs plain.
    #[test]
    fn no_facedown_no_digivolve() {
        let reg = Registry::new(vec![&CARD, &HOST, &VER1_TARGET, &FILL]);
        let mut e = Engine::new(board(0), &reg);
        let before = e.committed().memory;
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the host is still on the board");
        assert_eq!(host.stack_top().map(String::as_str), Some("T-HOST"));
        assert_eq!(before, c.memory, "nothing was paid — no digivolve happened");
    }
}
