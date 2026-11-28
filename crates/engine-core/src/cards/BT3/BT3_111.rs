//! BT3-111 Imperialdramon Dragon Mode（インペリアルドラモン：ドラゴンモード） — Green Digimon, Lv.6, DP 12000, play cost 13, [Ancient Dragon], Virus.
//! Digivolve: Green Lv.5: Cost 5 / Blue Lv.5: Cost 5 (a two-colour source line → two alternatives).
//! Effect: When one of your [Paildramon] or [Dinobeemon] would digivolve into this card in your hand,
//!         reduce the memory cost of the digivolution by 2.
//!         ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and survives the
//!         battle, it performs any security checks it normally would.)
//!         [Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle and
//!         survives, unsuspend this Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - printed icon ＜Piercing＞ (`properties`).
//!
//! References: §14.

use crate::cards::prelude::*;

fn flat_reduce_from_paildramon_dinobeemon(ctx: &IncomingDigivolutionCtx) -> RunResult {
    digisorption_flat_from_named(
        ctx,
        2,
        &[
            &crate::card_query::catalog::bt3_111::NAME_EXACT_1,
            &crate::card_query::catalog::bt3_111::NAME_EXACT_2,
        ],
    )
}

fn when_winning_unsuspend_self(ctx: &Ctx) -> RunResult {
    // [Your Turn]: only on the controller's own turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-111",
    name: "インペリアルドラモン：ドラゴンモード",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_DRAGON],
    properties: &[Property::Piercing],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】[每回合1次]",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle and survives, unsuspend this Digimon.",
                "【自分のターン】[ターンに1回]このデジモンがバトルで相手のデジモンだけを消滅させたとき、このデジモンをアクティブにする。",
                "【我方回合】[每回合1次]此數碼寶貝在對戰中消滅對方數碼寶貝時，此數碼寶貝置為活動狀態。",
                "【我方的回合】[每回合1次]当此数码宝贝在战斗中仅有对方的数码宝贝被消灭时，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When one of your [Paildramon] or [Dinobeemon] would digivolve into this card in your hand, reduce the memory cost of the digivolution by 2.",
                "自分の「パイルドラモン」か「ディノビーモン」が手札のこのカードに進化するとき、支払う進化コストを-2する。",
                "將我方的「機甲龍獸」或「恐蜂獸」進化成手牌中這張卡片時，耗費進化消耗值-2。",
                "当我方场上的“机甲龙兽”或“恐蜂兽”将要进化成手牌中的此卡牌时，需支付的进化费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| flat_reduce_from_paildramon_dinobeemon(ctx),
        }),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_winning_unsuspend_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PAILDRAMON: CardDef = CardDef {
        number: "T-PAIL",
        name: "パイルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A weaker suspended opponent Digimon this Imperialdramon will delete in battle and survive.
    static PREY: CardDef = CardDef {
        number: "T-PREY",
        name: "Preymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // The flat −2 applies when digivolving FROM [Paildramon] (cost 5 → 3), no suspend cost.
    #[test]
    fn flat_reduce_from_paildramon() {
        let reg = Registry::new(vec![&CARD, &PAILDRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-PAIL"], false));
        g.players[0].hand = vec!["BT3-111".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // Cost 5 − 2 = 3: memory 5 → 2.
        assert_eq!(crate::memory_from(c, 0), 2);
    }

    // M-B [Your Turn]: when this Imperialdramon deletes an opponent's Digimon in battle and survives,
    // it unsuspends itself. It attacks suspended (we pre-suspend it) and wins → unsuspends.
    #[test]
    fn unsuspends_self_on_winning_battle() {
        let reg = Registry::new(vec![&CARD, &PREY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 20;
        // A live Imperialdramon (12000) — make it attack-capable but NOT freshly played.
        g.players[0].battle.push(inst(1, &["BT3-111"], false));
        // A suspended (attackable) 4000 opponent Digimon it will delete and survive against.
        g.players[1].battle.push(inst(10, &["T-PREY"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        for _ in 0..8 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let answer = if matches!(
                e.decision().map(|d| &d.kind),
                Some(DecisionKind::ChoosePendingEffect { .. })
            ) {
                Answer::Number(0)
            } else {
                Answer::Iids(vec![])
            };
            r = e.answer_choice(answer);
        }
        assert_ne!(r, StepResult::AwaitDecision);
        let c = e.committed();
        // The prey was deleted, and Imperialdramon (the winner) unsuspended itself (it was suspended
        // by declaring the attack, then the M-B trigger unsuspends it).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "prey deleted"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Imperialdramon unsuspended itself on winning the battle"
        );
    }

    #[test]
    fn has_printed_piercing() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-111"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing));
    }
}
