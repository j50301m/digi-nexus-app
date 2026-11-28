//! EX7-042 Jazardmon（ジャザードモン） — Black Digimon, Lv.4, DP 4000, play cost 5, Champion, Data, [Machine Dragon].
//! Digivolve: Black/Red Lv.3: Cost 2 (§4-24 dual-colour = TWO single-colour OR lines).
//! [Effect]
//!   [On Play] By trashing 1 card with the [Rock Dragon] or [Earth Dragon] trait in your hand,
//!     ＜Draw 2＞.
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Hina Kurihara] from your hand
//!     without paying the cost.
//! [Inherited]
//!   [Opponent's Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::card_query::catalog::ex7_042 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_042::PLAY_HINA_GATE;
use crate::decision::prompt::catalog::ex7_042::TRASH_GATE;
use crate::decision::prompt::catalog::ex7_042::TRASH_PICK;

/// A [Rock Dragon] or [Earth Dragon] trait card (the [On Play] hand-trash cost).
fn rock_or_earth_dragon(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex7_042::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex7_042::TRAIT_EXACT_2.matches(&d)
}

/// "1 [Hina Kurihara]" — a bare-bracket name reference (alias-aware).
fn is_hina(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// `[When Digivolving]`: if you have 1 or fewer Tamers, you may play 1 [Hina Kurihara] from hand free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let tamer_count = ctx
        .game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count();
    if tamer_count > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_hina, &PLAY_HINA_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX7-042",
    name: "ジャザードモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    // §4-24 dual-colour Black/Red Lv.3 cost 2 = two single-colour OR lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE_DRAGON],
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
                "[On Play] By trashing 1 card with the [Rock Dragon] or [Earth Dragon] trait in your hand, ＜Draw 2＞.",
                "【登場時】自分の手札から、特徴に「岩竜型」/「地竜型」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【登場時】從我方手牌中，廢除1張擁有「岩龍型」/「地龍型」特徵的卡片，並《2抽》。",
                "【登场时】可从我方的手牌中，丢弃1张拥有“岩龙型”/“地龙型”特征的卡牌，并《抽2张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Hina Kurihara] from your hand without paying the cost.",
                "【進化時】自分のテイマーが1体以下なら、自分の手札から、「栗原ヒナ」1枚をコストを支払わずに登場できる。",
                "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「栗原陽菜」不需耗費消耗值即可登場。",
                "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“栗原阳菜”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                    |_, d| rock_or_earth_dragon(d),
                    &TRASH_GATE,
                    &TRASH_PICK,
                )),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EARTHDRA: CardDef = CardDef {
        number: "T-EARTH",
        name: "Earthドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::EARTH_DRAGON],
        ..CardDef::EMPTY
    };
    static HINA: CardDef = CardDef {
        number: "T-HINA",
        name: "栗原ヒナ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    /// A black Lv.3 for Jazardmon to digivolve off.
    static BLACK3: CardDef = CardDef {
        number: "T-B3",
        name: "Black3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &EARTHDRA, &HINA, &PLAIN, &HOST, &BLACK3])
    }

    // [On Play] §15-7: by trashing an [Earth Dragon] hand card, ＜Draw 2＞.
    #[test]
    fn on_play_trashes_dragon_and_draws_two() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].hand = vec!["EX7-042".into(), "T-EARTH".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            // gate yes, then WHICH hand card to trash (the [Earth Dragon] is the only candidate).
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|x| x == "T-EARTH"));
        assert_eq!(c.players[0].deck.len(), 1, "＜Draw 2＞");
        assert_eq!(c.players[0].hand.len(), 2, "the two drawn cards");
    }

    // Declining the §15-7 cost draws nothing.
    #[test]
    fn on_play_declined_draws_nothing() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].hand = vec!["EX7-042".into(), "T-EARTH".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 3);
        assert_eq!(c.players[0].hand, vec!["T-EARTH".to_string()]);
    }

    /// Digivolve p0's black Lv.3 (iid 1) into Jazardmon with `tamers` friendly Tamers already out.
    fn digivolve_with_tamers(tamers: usize, script: &[Answer]) -> Game {
        let reg = registry();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-B3"]));
        for t in 0..tamers {
            g.players[0]
                .battle
                .push(inst(20 + t as crate::Iid, &["T-HINA"]));
        }
        g.players[0].hand = vec!["EX7-042".into(), "T-HINA".into()];
        g.players[0].deck = vec!["T-PLAIN".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            script,
        );
        e.committed().clone()
    }

    // [When Digivolving] with ≤1 Tamer: [Hina Kurihara] is played from hand for free.
    #[test]
    fn when_digivolving_plays_hina_with_few_tamers() {
        let c = digivolve_with_tamers(
            1,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-HINA"))
                .count(),
            2,
            "the second Hina was played from hand"
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-HINA"));
        assert_eq!(c.memory, 8 - 2, "only the digivolution cost was paid");
    }

    // With 2 Tamers already out the clause is off — nothing is asked, the Hina stays in hand.
    #[test]
    fn when_digivolving_blocked_by_two_tamers() {
        let c = digivolve_with_tamers(2, &[]);
        assert!(c.players[0].hand.iter().any(|x| x == "T-HINA"));
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::OpponentTurn, 2000);
    }
}
