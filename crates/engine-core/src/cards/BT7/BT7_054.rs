//! BT7-054 AncientBeetlemon（エンシェントビートモン） — Green Digimon, Lv.6, DP 13000, play cost 13, Mega, [Ancient Insect]/
//! [Ten Warriors], Vaccine.
//! Digivolve: Green Lv.5: Cost 5.
//! Effect: [Your Turn][Once Per Turn] When one of your Digimon with [Ten Warriors] or [Hybrid] in
//!         its traits deletes an opponent's Digimon in battle and survives, trash the top card of
//!         your opponent's security stack.
//!         [On Deletion] You may play 1 green level 4 or lower card with [Hybrid] in its traits from
//!         your hand without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §14.

use crate::cards::prelude::*;

// effect[0]'s security trash is MANDATORY (no pick), so it needs no PromptText. Only the optional
// [On Deletion] play below is gated/labeled.
use crate::decision::prompt::catalog::bt7_054::ON_DELETION_GATE;

/// "a green level 4 or lower card with [Hybrid] in its traits" — the [On Deletion] play filter.
fn green_le4_hybrid_trait(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Green)
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt7_054::TRAIT_EXACT_1.matches(&d)
}

fn on_ally_wins(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WonBattle { winner, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // "one of your Digimon with [Ten Warriors] or [Hybrid] in its traits" — the sweep already scopes
    // to the winner controller's own board, so the winner is friendly. Gate the winner's traits.
    let winner_ok = top_card_def(ctx.game, ctx.registry, winner.clone()).is_some_and(|d| {
        crate::card_query::catalog::bt7_054::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt7_054::TRAIT_EXACT_1.matches(&d)
    });
    if !winner_ok {
        return Ok(Outcome::Nothing);
    }
    // "trash the top card of your opponent's security stack" (mandatory).
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        green_le4_hybrid_trait,
        &ON_DELETION_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT7-054",
    name: "エンシェントビートモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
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
    }],
    traits: &[
        crate::TypeTrait::ANCIENT_INSECT,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 green level 4 or lower card with [Hybrid] in its traits from your hand without paying its memory cost.",
                "【消滅時】自分の手札から、特徴に「ハイブリッド体」を持つ緑のLv.4以下のカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張擁有「混合體」特徵的綠色Lv.4以下卡片不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“混合体”特征的等级不高于Lv.4的绿色卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your Digimon with [Ten Warriors] or [Hybrid] in its traits deletes an opponent's Digimon in battle and survives, trash the top card of your opponent's security stack.",
                "【自分のターン】［ターンに1回］特徴に「十闘士」か「ハイブリッド体」を持つ自分のデジモンがバトルで相手のデジモンだけを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【我方回合】［每回合1次］擁有「十鬥士」或「混合體」特徵的我方數碼寶貝在對戰中只消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【我方的回合】[每回合1次]当我方拥有“十斗士”或“混合体”特征的数码宝贝通过战斗仅有对方的数码宝贝被消灭时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAllyWinsBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_ally_wins(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A friendly winner WITH [Ten Warriors] in its traits.
    static TENWAR: CardDef = CardDef {
        number: "T-TENW",
        name: "Tenwarmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TEN_WARRIORS],
        ..CardDef::EMPTY
    };
    // A friendly winner WITHOUT [Ten Warriors]/[Hybrid].
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    // A weak opponent defender to be deleted in battle.
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A green Lv.3 Hybrid-trait card for the [On Deletion] play.
    static HYBRID3: CardDef = CardDef {
        number: "T-HYB3",
        name: "Hybrid3",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        form: Form::Hybrid,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A big opponent attacker to delete AncientBeetlemon (for the [On Deletion] test).
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // effect[0]: a friendly [Ten Warriors] Digimon wins a battle → AncientBeetlemon (a separate
    // instance) trashes the top of the opponent's security.
    #[test]
    fn ally_tenwarriors_win_trashes_opponent_security_top() {
        let reg = Registry::new(vec![&CARD, &TENWAR, &WEAK]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        // p0: a [Ten Warriors] attacker (9000) + AncientBeetlemon (the observer).
        let mut atk = inst(1, &["T-TENW"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].battle.push(inst(2, &["BT7-054"], false));
        // p1: a weak SUSPENDED defender (3000) the 9000 attacker deletes and survives.
        g.players[1].battle.push(inst(5, &["T-WEAK"], true));
        g.players[1].security = vec!["T-WEAK".into(), "T-WEAK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "weak defender deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "opponent's top security card trashed"
        );
    }

    // effect[0]: a friendly winner WITHOUT [Ten Warriors]/[Hybrid] → no security trash.
    #[test]
    fn ally_win_without_qualifying_trait_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        let mut atk = inst(1, &["T-PLAIN"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].battle.push(inst(2, &["BT7-054"], false));
        g.players[1].battle.push(inst(5, &["T-WEAK"], true));
        g.players[1].security = vec!["T-WEAK".into(), "T-WEAK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(5),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[1].security.len(),
            2,
            "winner lacks [Ten Warriors]/[Hybrid] → no security trash"
        );
    }

    // effect[1] [On Deletion]: deleting AncientBeetlemon in battle lets p0 play a green Lv.3
    // Hybrid-trait card from hand for free.
    #[test]
    fn on_deletion_plays_green_le4_hybrid_free() {
        let reg = Registry::new(vec![&CARD, &HYBRID3, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks into p0's suspended AncientBeetlemon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT7-054"], true)); // suspended (13000) ⇒ attackable
        g.players[0].hand = vec!["T-HYB3".into()];
        g.players[1].battle.push(inst(10, &["T-BIG"], false)); // 15000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the free play
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "AncientBeetlemon deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HYB3")),
            "a green Lv.3 [Hybrid]-trait card was played from hand"
        );
    }
}
