//! EX3-048 Jazardmon（ジャザードモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / Champion / Data / [Machine Dragon].
//! Digivolve: Black/Red Lv.3: Cost 2 (§4-24 two single-colour OR lines).
//! [Effect]
//!   [On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Rock Dragon],
//!     [Earth Dragon], [Bird Dragon], [Machine Dragon], or [Sky Dragon] in its traits and 1
//!     [Hina Kurihara] among them to your hand. Place the rest at the bottom of your deck in any order.
//! [Inherited]
//!   [All Turns] While this Digimon has an [On Play] effect, it gets +1000 DP.
//! [Security] (none)
//! Q&A: Q3417 — you may add whichever group is present even if the other is absent (each group is
//!   independent). Q3418 — you MUST add as many as possible: both when both are present (each group
//!   min 1, max 1 when present).

use crate::card_query::catalog::ex3_048 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_048::GROUP_DRAGON_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex3_048::GROUP_HINA_KURIHARA;

use crate::decision::prompt::catalog::ex3_048::REVEAL_PROMPT;

/// A Digimon card with one of the five listed dragon traits.
fn dragon_trait_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && (crate::card_query::catalog::ex3_048::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex3_048::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::ex3_048::TRAIT_EXACT_3.matches(&d)
            || crate::card_query::catalog::ex3_048::TRAIT_EXACT_4.matches(&d)
            || crate::card_query::catalog::ex3_048::TRAIT_EXACT_5.matches(&d))
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // Display order: offset 0 = deck top = `Vec` tail; a reveal position IS the deck offset.
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_DRAGON_DIGIMON.clone()),
                    eligible: eligible_where(&dragon_trait_digimon),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_HINA_KURIHARA.clone()),
                    eligible: eligible_where(&|d| d.matches_name(&query::NAME_EXACT_1)),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Inherited `[All Turns]` +1000 DP while the carrier holds an `[On Play]` effect.
fn inherited_on_play_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.self_iid.as_ref().is_some_and(|iid| {
        pctx.game
            .has_effect_timing(pctx.registry, iid, When::OnPlay)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX3-048",
    name: "ジャザードモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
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
    effect_texts: &[EffectText {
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
            "[On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Rock Dragon], [Earth Dragon], [Bird Dragon], [Machine Dragon], or [Sky Dragon] in its traits and 1 [Hina Kurihara] among them to your hand. Place the rest at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「岩竜型」か「地竜型」か「鳥竜型」か「機竜型」か「天竜型」を持つデジモンカードと「栗原ヒナ」1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中擁有「岩龍型」或「地龍型」或「鳥龍型」或「機龍型」或「天龍型」特徵的數碼寶貝卡和「栗原陽菜」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“岩龙型”或“地龙型”或“鸟龙型”或“机龙型”或“天龙型”特征的数码宝贝卡牌和1张“栗原阳菜”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_on_play_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DRAGON: CardDef = CardDef {
        number: "T-DRG",
        name: "Dragonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::SKY_DRAGON],
        ..CardDef::EMPTY
    };
    static HINA: CardDef = CardDef {
        number: "T-HINA",
        name: "栗原ヒナ",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: reveal top 4, add a dragon-trait Digimon + a Hina, the rest to the deck bottom.
    #[test]
    fn on_play_adds_dragon_and_hina() {
        let reg = Registry::new(vec![&CARD, &DRAGON, &HINA, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX3-048".into()];
        // tail = top: revealed top 4 = T-DRG(o0), T-HINA(o1), T-F(o2), T-F(o3).
        g.players[0].deck = vec![
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-HINA".into(),
            "T-DRG".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { groups, .. } => {
                    assert_eq!(groups.len(), 2, "two disjoint groups");
                    e.answer_choice(Answer::Indices(vec![0, 1])) // the dragon Digimon + Hina
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DRG".to_string())
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HINA".to_string())
        );
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-DRG".to_string())
        );
        // The 2 revealed fillers returned to the deck bottom (o2, o3).
        assert_eq!(c.players[0].deck.iter().filter(|x| *x == "T-F").count(), 3);
    }

    // Q3417: only the dragon group present → add just that one (Hina group adds nothing).
    #[test]
    fn on_play_adds_only_dragon_when_no_hina() {
        let reg = Registry::new(vec![&CARD, &DRAGON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX3-048".into()];
        // revealed top 4 = T-DRG(o0), T-F(o1), T-F(o2), T-F(o3) — no Hina present.
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-F".into(), "T-DRG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DRG".to_string())
        );
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-F").count(),
            3,
            "the 3 revealed fillers returned to the deck bottom"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        static HOST: CardDef = CardDef {
            number: "TEST-DP-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        let mut host = Instance::new(1, vec![CARD.number.into(), HOST.number.into()]);
        host.suspended = false;
        g.players[0].battle.push(host);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        g.players[0].battle[0] = Instance::new(1, vec![HOST.number.into()]);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
    }
}
