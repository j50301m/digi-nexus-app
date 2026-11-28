//! EX5-038 Vikaralamon（ヴィカラーラモン） — Digimon / Green / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Holy Beast]/[Deva].
//! Digivolve: (none printed — played, or via effects.)
//! [Effect]
//!   [On Play] ＜Draw 1＞. Then, you may play 1 [Deva] trait Digimon card without the same name as
//!     the cards in your battle area or trash from your hand to an empty space in your breeding area
//!     without paying the cost.
//!   [Your Turn][Once Per Turn] When one of your Digimon deletes an opponent's Digimon in battle and
//!     survives, unsuspend this Digimon.
//! [Inherited]
//!   [Your Turn] While this Digimon has the [Four Sovereigns] or [God Beast] trait, it gains
//!     ＜Piercing＞.
//! [Security] (none)

use crate::cards::prelude::*;

/// Inherited `[Your Turn]`: while the carrier's active top has [Four Sovereigns] or [God Beast],
/// grant ＜Piercing＞.
fn inherited_four_sov_god_beast_piercing_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        crate::card_query::catalog::ex5_038::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_038::TRAIT_EXACT_2.matches(&d)
    })
}

/// `[Your Turn][OPT]`: when one of your Digimon deletes an opponent's Digimon in battle and survives,
/// unsuspend this Digimon (mandatory).
fn ally_wins_unsuspend_self(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WonBattle { .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-038",
    name: "ヴィカラーラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] ＜Draw 1＞. Then, you may play 1 [Deva] trait Digimon card without the same name as the cards in your battle area or trash from your hand to an empty space in your breeding area without paying the cost.",
                "【登場時】≪1ドロー≫。その後、自分の手札から、自分のバトルエリアとトラッシュに同じ名称のカードがない、特徴に「デーヴァ」を持つデジモンカード1枚を、空いている自分の育成エリアにコストを支払わずに登場できる。",
                "【登場時】《1抽》。之後，從我方手牌中，1張在我方戰鬥區和廢卡區中沒有相同名稱、擁有「十二神將」特徵的數碼寶貝卡不需耗費消耗值即可在我方育成區空位登場。",
                "【登场时】《抽1张卡》。此后，可以从我方的手牌中，不支付费用将1张与我方战斗区和废弃区中的卡牌不同名称，且拥有“十二神将”特征的数码宝贝卡牌登场到我方空闲的养成区中。",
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
                "[Your Turn][Once Per Turn] When one of your Digimon deletes an opponent's Digimon in battle and survives, unsuspend this Digimon.",
                "【自分のターン】［ターンに1回］自分のデジモンがバトルで相手のデジモンだけを消滅させたとき、このデジモンをアクティブにする。",
                "【我方回合】［每回合1次］我方的數碼寶貝在對戰中只消滅對方的數碼寶貝時，將此數碼寶貝置為活動狀態。",
                "【我方的回合】[每回合1次]当我方数码宝贝通过战斗仅有对方的数码宝贝被消灭时，将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    deva_draw_then_breed(ctx, &crate::card_query::catalog::ex5_038::TRAIT_EXACT_3)
                },
            },
        ),
        Effect::new(
            When::WhenAllyWinsBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| ally_wins_unsuspend_self(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_four_sov_god_beast_piercing_condition,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The friendly attacker (over an under-card so it's not summoning-sick, entered_turn 0).
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A weak SUSPENDED opponent defender (deleted in battle by the 7000 attacker).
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
    static FOUR_SOV: CardDef = CardDef {
        number: "T-4SOV",
        name: "Sovereignmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::FOUR_SOVEREIGNS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // A [Deva] Digimon in hand — the NEW-2 breed candidate.
    static DEVA: CardDef = CardDef {
        number: "T-DEVA",
        name: "Devamon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
        ..CardDef::EMPTY
    };

    // [On Play] (effect index 0): ＜Draw 1＞, then breed the eligible [Deva] into the empty
    // breeding area for free.
    #[test]
    fn on_play_draws_then_breeds_a_deva() {
        let reg = Registry::new(vec![&CARD, &DEVA, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-038".into(), "T-DEVA".into()];
        g.players[0].deck = vec!["T-ATK".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true),       // the "you may … breed" gate
                Answer::Indices(vec![0]), // the lone eligible [Deva]
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack_top().is_some_and(|s| s == "T-DEVA")),
            "the [Deva] was played to the empty breeding area"
        );
        assert_eq!(c.players[0].deck.len(), 2, "＜Draw 1＞ came off the deck");
        assert_eq!(c.memory, 10 - 7, "only the printed play cost was paid");
    }

    // effect[1]: a friendly ally winning a battle unsuspends the SUSPENDED Vikaralamon. Revert-proof:
    // without the `WhenAllyWinsBattle` reactor Vikaralamon would stay suspended.
    #[test]
    fn ally_win_unsuspends_suspended_self() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        // A separate friendly attacker (7000, not summoning-sick — entered before this turn).
        let mut atk = inst(1, &["T-ATK"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // Vikaralamon itself, SUSPENDED, on the field to react.
        g.players[0].battle.push(inst(2, &["EX5-038"], true));
        // A weak SUSPENDED opponent — the attacker deletes it and survives.
        g.players[1].battle.push(inst(5, &["T-WEAK"], true));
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
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 5),
            "the weak defender was deleted in battle"
        );
        let vik = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Vikaralamon on field");
        assert!(
            !vik.suspended,
            "Vikaralamon unsuspended itself on the ally win"
        );
    }

    // Inherited: ＜Piercing＞ while [Four Sovereigns] on your turn, off on the opponent's turn.
    #[test]
    fn inherited_piercing_while_four_sovereigns() {
        let reg = Registry::new(vec![&CARD, &FOUR_SOV]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX5-038", "T-4SOV"], false));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "grant while [Four Sovereigns]"
        );
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "[Your Turn] only"
        );
    }
}
