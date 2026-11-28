//! EX4-040 SkullKnightmon（スカルナイトモン） — Black Digimon, Lv.4, DP 4000, play cost 4, Champion, [Undead]/[Twilight],
//! Virus.
//! Digivolve: Black/Blue Lv.3: Cost 3 (§4-24 dual-colour = two single-colour OR lines).
//! Effect: [On Play] If you don't have [Nene Amano] in play, you may play 1 [Nene Amano] from your
//!         hand without paying the cost.
//!         [On Deletion] Reveal the top card of your deck. If that card has the [Blue Flare] or
//!         [Twilight] trait, add it to your hand. Trash the rest.
//! Inherited: ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//! Security: (none)
//! Q&A: Q3490/Q3491 — [EX4-062 Kiriha Aonuma & Nene Amano] counts as having/being "[Nene Amano]"
//!      (its name CONTAINS "Nene Amano"); both the "in play" gate and the play candidate are
//!      name-CONTAINS matches so it is covered.

use crate::card_query::catalog::ex4_040 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_040::PLAY_GATE;

fn nene_amano(d: &impl CardFacts) -> bool {
    // Name-CONTAINS "Nene Amano" so [Kiriha Aonuma & Nene Amano] counts (Q3490/Q3491).
    d.matches_name(&query::NAME_EXACT_NENE_AMANO)
}

fn blue_flare_or_twilight(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::TRAIT_EXACT_BLUE_FLARE) || c.matches_trait(&query::TRAIT_EXACT_TWILIGHT)
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    if controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| nene_amano(d)) {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], |card| (nene_amano)(&card), &PLAY_GATE)
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    reveal_add_one_trash_rest(ctx, 1, blue_flare_or_twilight)
}

pub static CARD: CardDef = CardDef {
    number: "EX4-040",
    name: "スカルナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::TWILIGHT],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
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
                "[On Play] If you don't have [Nene Amano] in play, you may play 1 [Nene Amano] from your hand without paying the cost.",
                "【登場時】自分の「天野ネネ」がいないとき、手札から「天野ネネ」1枚をコストを支払わずに登場できる。",
                "【登場時】場上不存在我方的「天野寧寧」時，從手牌中1張「天野寧寧」不需耗費消耗值即可登場。",
                "【登场时】当我方的场上不存在“天野音音”时，可以从手牌中不支付费用登场1张“天野音音”。",
            ),
        },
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
                "[On Deletion] Reveal the top card of your deck. If that card has the [Blue Flare] or [Twilight] trait, add it to your hand. Trash the rest.",
                "【消滅時】自分のデッキの上から1枚オープンする。そのカードが特徴に「ブルーフレア」か「トワイライト」を持つカードなら、手札に加える。残りは破棄する。",
                "【消滅時】從我方卡組最上面翻開1張卡片。若該卡片擁有「Blue Flare」或「Twilight」特徵，加入手牌。廢除其餘卡片。",
                "【消灭时】翻开我方卡组最上方的1张卡牌。若该卡牌为拥有“蓝色闪耀”或“黑军”特征的卡牌，则加入手牌。剩余的卡牌丢弃。",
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
                run: |ctx| on_play(ctx),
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

    static NENE: CardDef = CardDef {
        number: "T-NENE",
        name: "天野ネネ",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TWILIGHT_CARD: CardDef = CardDef {
        number: "T-TWI",
        name: "Twimon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TWILIGHT],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: no Nene in play → play a [Nene Amano] Tamer from hand for free.
    #[test]
    fn on_play_plays_nene_for_free() {
        let reg = Registry::new(vec![&CARD, &NENE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX4-040".into(), "T-NENE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NENE")),
            "Nene Amano played as a Tamer for free"
        );
    }

    // [On Deletion]: reveal top; a [Twilight] card is added to hand.
    #[test]
    fn on_deletion_adds_twilight_top_card() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TWILIGHT_CARD, &PLAIN, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-040"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].deck = vec!["T-TWI".into()]; // top = a [Twilight] card
        let mut e = Engine::new(g, &reg);
        // The reveal-add confirms the single matching card via a ChooseCards prompt (a
        // forced single pick is still shown), so answer it before the effect completes.
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-TWI"),
            "Twilight top card added to hand"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
