//! EX2-039 Impmon（インプモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Evil].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   When this card is trashed from your deck, if it wasn't trashed by [EX2-039 Impmon]'s effect,
//!     you may trash up to 3 cards from the top of your deck.
//!   [On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Beelzemon] in its name
//!     and 1 [Ai & Mako] among them to your hand. Place the remaining cards at the bottom of your
//!     deck in any order.
//! [Inherited]
//!   [Your Turn] While this Digimon has [Beelzemon] in its name, it gets +3000 DP.
//! [Security] (none)
//!
//! Q&A references: Q3333, Q3334.

use crate::card_query::catalog::ex2_039 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex2_039::GROUP_BEELZEMON_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex2_039::GROUP_AI_AND_MAKO;

use crate::decision::prompt::catalog::ex2_039::MILL_COUNT;
use crate::decision::prompt::catalog::ex2_039::MILL_GATE;
use crate::decision::prompt::catalog::ex2_039::REVEAL_AIMAKO;
use crate::decision::prompt::catalog::ex2_039::REVEAL_BEELZEMON;

fn is_beelzemon_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.matches_name(&query::NAME_CONTAINS_BEELZEMON)
}
fn is_ai_and_mako(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_2)
}

/// `When::WhenTrashedFromDeck` (`ActiveAt::Deck`): you may trash up to 3 from the top of your deck.
fn when_milled(ctx: &ActivationCtx) -> RunResult {
    if matches!(&ctx.event, Event::DeckTrashed { by: Some(by), .. } if by.printed_source_is(CARD.number))
    {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let deck = ctx.game.deck_len(p);
    if deck == 0 {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&MILL_GATE, |ctx| {
        // Q3334: once activated, trash at least 1 (1..=min(3, deck)).
        let max = 3.min(deck) as i32;
        // The mill is paid out of the controller's OWN deck and nothing here scales with it.
        let n = ctx.pick_number_prompt(1, max, NumberSense::SelfCost, &MILL_COUNT)? as u8;
        Ok(Outcome::Sequence(vec![Op::TrashTopDeck { player: p, n }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[On Play]`: reveal the top 4, add 1 [Beelzemon]-named Digimon + 1 [Ai & Mako], rest to bottom.
fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last Vec element; o < look <= len so the index is safe.
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let offsets_where = |pred: fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: the [Beelzemon]-named Digimon add and the [Ai & Mako] add are roles
            // over the same reveal — "two distinct cards" is the window's unconditional cross-role
            // exclusion.
            let beel_offsets = offsets_where(is_beelzemon_digimon);
            let aimako_offsets = offsets_where(is_ai_and_mako);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_BEELZEMON.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_BEELZEMON_DIGIMON.clone()),
                            eligible: beel_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_AIMAKO.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_AI_AND_MAKO.clone()),
                            eligible: aimako_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Inherited `[Your Turn]` +3000 DP while the CARRIER's top name contains [Beelzemon].
fn beelzemon_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_BEELZEMON))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-039",
    name: "インプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::EVIL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Beelzemon] in its name and 1 [Ai & Mako] among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の名称に「ベルゼブモン」を含むデジモンカードと「アイ＆マコト」1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中名稱包含「墮天地獄獸」的數碼寶貝卡和「小愛&阿真」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张名称中包含“别西卜兽”的数码宝贝卡牌和1张“爱&诚”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from your deck, if it wasn't trashed by [EX2-039 Impmon]'s effect, you may trash up to 3 cards from the top of your deck.",
                "このカードが「EX2-039 インプモン」の効果以外でデッキから破棄されたとき、自分のデッキの上から3枚まで破棄できる。",
                "此張卡片因「EX2-039 小妖獸」以外的效果而從卡組中被廢除時，可以從我方卡組最上面廢除至多3張卡片。",
                "当此卡牌通过“EX2-039 小妖兽”的效果以外的方式从卡组中被丢弃时，可以丢弃我方卡组最上方的最多3张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Deck,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_milled(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_reveal(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: beelzemon_dp_condition,
            grants: &[Modifier::Dp(3000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BEEL: CardDef = CardDef {
        number: "T-BEEL",
        name: "ベルゼブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static AIMAKO: CardDef = CardDef {
        number: "T-AIMAKO",
        name: "アイ＆マコト",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] reveal 4: a [Beelzemon] Digimon + an [Ai & Mako] → both to hand, filler to bottom.
    #[test]
    fn on_play_adds_beelzemon_and_aimako() {
        let reg = Registry::new(vec![&CARD, &BEEL, &AIMAKO, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX2-039".into()];
        // tail = top: BEEL(o0), AIMAKO(o1), FILL(o2), FILL(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-AIMAKO".into(),
            "T-BEEL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // ONE window: the Beelzemon role takes option 0, the Ai & Mako role option 1.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![0], vec![1]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BEEL".to_string())
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AIMAKO".to_string())
        );
        assert_eq!(c.players[0].deck.len(), 2, "two fillers back to the bottom");
    }

    // When milled: activate + choose to trash 2 more (Q3334 min 1).
    #[test]
    fn milled_trashes_chosen_count() {
        fn mill_one(ctx: &Ctx) -> RunResult {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::TrashTopDeck {
                    player: ctx.controller,
                    n: 1,
                },
            ]))
        }
        static MILLER: CardDef = CardDef {
            number: "T-MILLER",
            name: "Miller",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| mill_one(ctx),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MILLER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-MILLER"]));
        // Miller trashes the top (Impmon) → Impmon's self reactor offers the mill.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "EX2-039".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        // activate
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle); // trash 2 more
        let c = e.committed();
        // Impmon milled (1) + 2 chosen = 3 in trash, deck emptied.
        assert_eq!(c.players[0].trash.len(), 3);
        assert_eq!(c.players[0].deck.len(), 0);
    }

    // Inherited [Your Turn]: +3000 DP only while the carrier's name contains [Beelzemon].
    #[test]
    fn inherited_plus_3000_while_beelzemon() {
        let reg = Registry::new(vec![&CARD, &BEEL, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // Beelzemon on top with Impmon as its digivolution card (inherited box live).
        g.players[0].battle.push(inst(1, &["EX2-039", "T-BEEL"]));
        // Impmon buried under a non-Beelzemon → no bonus.
        g.players[0].battle.push(inst(2, &["EX2-039", "T-FILL"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 11000 + 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000 + 3000,
            "+3000 under Beelzemon"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            3000,
            "no bonus under a non-Beelzemon"
        );
    }
}
