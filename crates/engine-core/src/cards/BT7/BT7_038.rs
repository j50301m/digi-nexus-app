//! BT7-038 JetSilphymon（ジェットシルフィーモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Hybrid, [Cyborg], Variable.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: When one of your Digimon with a Tamer card in its digivolution cards digivolves into
//!         this card in your hand, reduce the memory cost of the digivolution by 2.
//!         [When Digivolving] If a card with [Hybrid] in its traits is in this Digimon's
//!         digivolution cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of
//!         your security stack.)
//! Inherited: (none)
//! Security: (none)
//!
//! References: §16-6, §4-3-2.

use crate::cards::prelude::*;

/// box 1: in-hand ＜−2＞ when a source WITH a Tamer in its digivolution cards digivolves into this.
fn would_digivolve_reduce(ctx: &IncomingDigivolutionCtx) -> RunResult {
    let has_tamer_under = ctx.digivolving_digimon_sources().iter().any(|iid| {
        ctx.game.instance(iid).is_some_and(|inst| {
            inst.under_cards(ctx.registry)
                .any(|(_, d)| d.printed_card_type() == CardType::Tamer)
        })
    });
    if !has_tamer_under {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(2)))
}

/// box 2 condition: a [Hybrid]-trait card is among `me`'s digivolution cards (under the top).
fn hybrid_in_digivolution_cards(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| crate::card_query::catalog::bt7_038::TRAIT_EXACT_1.matches(&d))
    })
}

fn when_digivolving_recovery(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !hybrid_in_digivolution_cards(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-038",
    name: "ジェットシルフィーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If a card with [Hybrid] in its traits is in this Digimon's digivolution cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【進化時】このデジモンの進化元に、特徴に「ハイブリッド体」を持つカードがあるとき、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
                "【進化時】此數碼寶貝的進化元中，有擁有「混合體」特徵的卡片時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【进化时】当此数码宝贝的进化源中存在拥有“混合体”特征的卡牌时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When one of your Digimon with a Tamer card in its digivolution cards digivolves into this card in your hand, reduce the memory cost of the digivolution by 2.",
                "進化元にテイマーカードを持つ自分のデジモンが手札のこのカードに進化するとき、支払う進化コストを-2する。",
                "進化元中持有馴獸師卡的我方數碼寶貝進化成手牌中這張卡片時，耗費進化消耗值-2。",
                "当我方进化源中持有驯兽师卡牌的数码宝贝将要进化成手牌中的此卡牌时，需支付的进化费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_digivolve_reduce(ctx),
        }),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_recovery(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Lv.4 source. We give it a Tamer + [Hybrid] under-card to exercise both boxes.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "織本泉",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Hybrid]-trait Lv.4 (a Frontier spirit) for the digivolution-cards condition.
    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "フェアリモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box 1 + box 2: the source has a Tamer AND a [Hybrid] in its stack → digivolve cost reduced by
    // 2 (3 → 1), and the [When Digivolving] ＜Recovery +1 (Deck)＞ fires.
    #[test]
    fn cost_reduced_and_recovery_fires() {
        let reg = Registry::new(vec![&CARD, &SRC, &TAMER, &HYBRID, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 20;
        // Source stack bottom→top: TAMER, HYBRID, SRC (top). The TAMER + HYBRID are under-cards.
        g.players[0]
            .battle
            .push(inst(1, &["T-TMR", "T-HYB", "T-SRC"]));
        g.players[0].hand = vec!["BT7-038".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-1-3 draw + recovery card
        let before_sec = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            9,
            "cost 3 reduced by 2 = 1; 10 − 1 = 9"
        );
        assert_eq!(
            c.players[0].security.len(),
            before_sec + 1,
            "＜Recovery +1 (Deck)＞ added a security card"
        );
    }

    // No Tamer under the source → no cost reduction (full 3 paid). (Source carries only the [Hybrid],
    // so box 2 still fires — we only assert the cost here.)
    #[test]
    fn no_reduction_without_tamer_under_source() {
        let reg = Registry::new(vec![&CARD, &SRC, &HYBRID, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-HYB", "T-SRC"])); // [Hybrid] under, NO Tamer
        g.players[0].hand = vec!["BT7-038".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            7,
            "full cost 3 paid (10 − 3)"
        );
    }
}
