//! BT10-008 Shoutmon（シャウトモン） — Red Digimon, Lv.3, DP 2000, play cost 4, Rookie,
//! [Mini Dragon]/[Xros Heart], Data.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from Lv.2 w/[Xros Heart] in traits
//!         [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card and 1 Tamer card―both
//!           with [Xros Heart] in their traits―among them to your hand. Place the rest at the bottom
//!           of your deck in any order.
//!         [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! Inherited: [Your Turn] While this Digimon has [Shoutmon] in its name, it gains ＜Rush＞.
//! Security: (none)
//!
//! Q&A references: Q1932, Q1933, Q1934.

use crate::card_query::catalog::bt10_008 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt10_008::GROUP_XROS_HEART_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt10_008::GROUP_XROS_HEART_TAMER;

use crate::decision::prompt::catalog::bt10_008::DIGIMON_PICK;
use crate::decision::prompt::catalog::bt10_008::TAMER_PICK;

fn xros_heart(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt10_008::TRAIT_EXACT_1.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: both adds are roles over the same reveal — group A a DIGIMON card
            // with [Xros Heart] (Q1932), group B a TAMER card with [Xros Heart]. "Two distinct cards" is
            // the window's unconditional cross-role exclusion.
            let digimon_offsets =
                offsets_where(&|d| d.card_type() == CardType::Digimon && xros_heart(d));
            let tamer_offsets =
                offsets_where(&|d| d.card_type() == CardType::Tamer && xros_heart(d));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: DIGIMON_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_XROS_HEART_DIGIMON.clone()),
                            eligible: digimon_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: TAMER_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_XROS_HEART_TAMER.clone()),
                            eligible: tamer_offsets,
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

/// inherited [Your Turn] ＜Rush＞ while the carrier's name contains [Shoutmon].
fn rush_while_shoutmon_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-008",
    prints_save: true,
    name: "シャウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINI_DRAGON, crate::TypeTrait::XROS_HEART],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card and 1 Tamer card―both with [Xros Heart] in their traits―among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「クロスハート」を持つデジモンカードとテイマーカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「Xros Heart」特徵的數碼寶貝卡和馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“Xros Heart”特征的数码宝贝卡牌和1张拥有“Xros Heart”特征的驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
                run: |ctx| save_on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: rush_while_shoutmon_condition,
            grants: &[Modifier::Keyword(Property::Rush)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XH_DIGI: CardDef = CardDef {
        number: "T-XHD",
        name: "XHDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static XH_TAMER: CardDef = CardDef {
        number: "T-XHT",
        name: "XHTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q1934: with both an [Xros Heart] Digimon and Tamer revealed, MUST add both; filler to bottom.
    #[test]
    fn on_play_adds_both_xros_heart_digimon_and_tamer() {
        let reg = Registry::new(vec![&CARD, &XH_DIGI, &XH_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT10-008".into()];
        // tail = top: revealed top 3 = XH_DIGI(o0), XH_TAMER(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-XHT".into(), "T-XHD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XHD".to_string()),
            "[Xros Heart] Digimon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XHT".to_string()),
            "[Xros Heart] Tamer added"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "filler not added"
        );
    }

    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A tiny activator that deletes iid 1 (stand-in for an opponent's deletion effect).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [On Deletion] ＜Save＞: when deleted, may place this card under one of your Tamers.
    #[test]
    fn on_deletion_save_places_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT10-008"])); // the ＜Save＞ Digimon
        g.players[0].battle.push(inst(2, &["T-TM"])); // a Tamer to save it under
        g.players[0].battle.push(inst(3, &["T-DEL"])); // the deleter
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Shoutmon left the field"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT10-008"),
            "Shoutmon was placed under the Tamer (＜Save＞)"
        );
    }

    // inherited [Your Turn]: a [Shoutmon]-name top over this egg-less stack → ＜Rush＞ on your turn.
    #[test]
    fn inherited_grants_rush_while_shoutmon_named() {
        // Stack: Shoutmon (this card) as the active top over a digivolution card carrying its own
        // inherited box — model by burying BT10-008 and putting a [Shoutmon]-named top over it.
        static SHOUT_TOP: CardDef = CardDef {
            number: "T-SX",
            name: "シャウトモンX2",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SHOUT_TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT10-008", "T-SX"])); // [Shoutmon X2] over BT10-008
        g.players[0].battle.push(inst(2, &["BT10-008", "T-FILL"])); // non-Shoutmon top
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Rush, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "[Shoutmon] name → ＜Rush＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Rush),
            "non-[Shoutmon] top → no ＜Rush＞"
        );
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Rush),
            "[Your Turn] only"
        );
    }
}
