//! BT7-016 EmperorGreymon（カイゼルグレイモン） — Red Digimon, Lv.6, DP 12000, play cost 12, Hybrid, [Dragon Warrior],
//! Variable.
//! Digivolve: Red Lv.5: Cost 4.
//! Effect: [When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more
//!         memory.)
//!         [Your Turn][Once Per Turn] When this Digimon is blocked, unsuspend it, and gain 1 memory
//!         for each digivolution card this Digimon has with [Hybrid] in its traits.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn when_digivolving_blitz(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}

/// Count of THIS Digimon's digivolution cards (under-stack) with [Hybrid] in their traits (literal
/// trait OR ＜Hybrid＞ form).
fn hybrid_digivolution_card_count(ctx: &Ctx, me: Iid) -> usize {
    ctx.game.instance(&me).map_or(0, |inst| {
        inst.under_cards(ctx.registry)
            .filter(|(_, d)| crate::card_query::catalog::bt7_016::TRAIT_EXACT_1.matches(d))
            .count()
    })
}

fn when_blocked(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: me.clone() }],
        move |ctx, _| {
            let n = hybrid_digivolution_card_count(ctx, me);
            if n == 0 {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: n as i32,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "BT7-016",
    name: "カイゼルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DRAGON_WARRIOR],
    attribute: Attribute::Variable,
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
                "[When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more memory.)",
                "【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）",
                "【進化時】《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）",
                "【进化时】《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon is blocked, unsuspend it, and gain 1 memory for each digivolution card this Digimon has with [Hybrid] in its traits.",
                "【自分のターン】［ターンに1回］このデジモンがブロックされたとき、このデジモンをアクティブにし、このデジモンの進化元の特徴に「ハイブリッド体」を持つカード1枚ごとに、メモリーを+1する。",
                "【我方回合】［每回合1次］此數碼寶貝遭到格擋時，將此數碼寶貝置為活動狀態，並且此數碼寶貝的進化元每有1張擁有「混合體」特徵的卡片，記憶體+1。",
                "【我方的回合】[每回合1次]当此数码宝贝被阻挡时，将此数码宝贝转换为活跃状态，且此数码宝贝的进化源中每存在1张拥有“混合体”特征的数码宝贝卡牌，内存值+1。",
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
                run: |ctx| when_digivolving_blitz(ctx),
            },
        ),
        Effect::new(
            When::WhenBlocked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.game.turn() == ctx.controller
                })), // [Your Turn]
                run: |ctx| when_blocked(ctx),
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
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static HYBRID_UNDER: CardDef = CardDef {
        number: "T-HYB",
        name: "アルダモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[],
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: gain ＜Blitz＞ for the turn.
    #[test]
    fn when_digivolving_grants_blitz() {
        let reg = Registry::new(vec![&CARD, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false)); // Lv.5 red source
        g.players[0].hand = vec!["BT7-016".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Blitz),
            "EmperorGreymon gained ＜Blitz＞ for the turn"
        );
    }

    // [Your Turn][Once Per Turn] When blocked: unsuspend self + gain 1 memory per [Hybrid]
    // digivolution card. Attacker is suspended (it attacked); the block unsuspends it again and the
    // ONE [Hybrid] under-card grants +1 memory.
    #[test]
    fn when_blocked_unsuspends_and_gains_memory_per_hybrid() {
        let reg = Registry::new(vec![&CARD, &HYBRID_UNDER, &SRC5, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 0;
        g.next_iid = 30;
        // EmperorGreymon (iid 1) over ONE [Hybrid] digivolution card; attacker enters the attack
        // unsuspended, suspends to attack, then the block unsuspends it.
        g.players[0]
            .battle
            .push(inst(1, &["T-HYB", "BT7-016"], false));
        // The opponent has an unsuspended ＜Blocker＞ to block with.
        g.players[1].battle.push(inst(20, &["T-BLK"], false));
        let mut e = Engine::new(g, &reg);
        // Attack the player; the opponent declares the block at blocker timing.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // The only decision is the opponent's block choice (block with iid 20).
            r = e.answer_choice(Answer::Iids(vec![20]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The blocked attacker was unsuspended by the [When Blocked] effect.
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "blocked attacker unsuspended"
        );
        // +1 memory for the single [Hybrid] digivolution card.
        assert_eq!(
            crate::memory_from(c, 0),
            1,
            "+1 memory per [Hybrid] digivolution card"
        );
    }
}
