//! EX5-037 Vajramon（ヴァジラモン） — Digimon / Green / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Holy Beast]/[Deva].
//! Digivolve: (none printed — played, or via effects.)
//! [Effect]
//!   [On Play] ＜Draw 1＞. Then, you may play 1 [Deva] trait Digimon card without the same name as
//!     the cards in your battle area or trash from your hand to an empty space in your breeding area
//!     without paying the cost.
//!   [Your Turn][Once Per Turn] When you use an Option card with a cost of 1 or more, gain 1 memory.
//! [Inherited]
//!   [Your Turn] While this Digimon has the [Four Sovereigns] or [God Beast] trait, it gains
//!     ＜Piercing＞.
//! [Security] (none)

use crate::cards::prelude::*;

/// Inherited `[Your Turn]`: while the carrier's active top has [Four Sovereigns] or [God Beast],
/// grant ＜Piercing＞.
fn inherited_four_sov_god_beast_piercing_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        crate::card_query::catalog::ex5_037::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_037::TRAIT_EXACT_2.matches(&d)
    })
}

/// `[Your Turn][OPT]`: when you use an Option card of cost 1+, gain 1 memory.
fn your_turn_option_used_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing); // "you use"
    }
    if facts.use_cost().absent_or(|c| c < 1) {
        return Ok(Outcome::Nothing); // "with a cost of 1 or more"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-037",
    name: "ヴァジラモン",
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
                "[Your Turn][Once Per Turn] When you use an Option card with a cost of 1 or more, gain 1 memory.",
                "【自分のターン】［ターンに1回］自分が使用コスト1以上のオプションカードを使用したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方使用消耗值1以上的行動卡時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方使用费用为1或更高的选项卡牌时，内存值+1。",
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
                    deva_draw_then_breed(ctx, &crate::card_query::catalog::ex5_037::TRAIT_EXACT_3)
                },
            },
        ),
        Effect::new(
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| your_turn_option_used_gain_memory(ctx),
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

    // A cost-1 Option (a "use" trigger source).
    static OPT1: CardDef = CardDef {
        number: "T-OPT1",
        name: "Cheapmove",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    // A cost-0 Option (does NOT satisfy "cost of 1 or more").
    static OPT0: CardDef = CardDef {
        number: "T-OPT0",
        name: "Freemove",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn use_option_with(opt: &'static CardDef) -> i32 {
        let reg = Registry::new(vec![&CARD, opt, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST", "EX5-037"]));
        g.players[0].hand = vec![opt.number.into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        crate::memory_from(e.committed(), 0) - before + opt.play_cost.test_value()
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
        let reg = Registry::new(vec![&CARD, &DEVA, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-037".into(), "T-DEVA".into()];
        g.players[0].deck = vec!["T-HOST".into(); 3];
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

    // Using a cost-1 Option → net +1 memory (after paying the cost).
    #[test]
    fn cost1_option_gains_memory() {
        assert_eq!(use_option_with(&OPT1), 1, "cost-1 Option → gain 1 memory");
    }

    // Using a cost-0 Option → no memory gain (below the cost-1 threshold).
    #[test]
    fn cost0_option_no_gain() {
        assert_eq!(use_option_with(&OPT0), 0, "cost-0 Option → no memory");
    }

    // Inherited: while buried under a [Four Sovereigns] top on your turn, grant ＜Piercing＞;
    // off on the opponent's turn.
    #[test]
    fn inherited_piercing_while_four_sovereigns() {
        let reg = Registry::new(vec![&CARD, &FOUR_SOV, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-037", "T-4SOV"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "[Four Sovereigns] carrier gains ＜Piercing＞ on your turn"
        );
        // A non-Four-Sov / non-God-Beast top does NOT grant it.
        *g.players[0].battle[0].stack_mut() = vec!["EX5-037".into(), "T-HOST".into()];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "no grant without [Four Sovereigns]/[God Beast]"
        );
        // [Your Turn] only.
        *g.players[0].battle[0].stack_mut() = vec!["EX5-037".into(), "T-4SOV".into()];
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "[Your Turn] grant is off on the opponent's turn"
        );
    }
}
