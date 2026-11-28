//! BT26-081 Mervamon.
//! digimon; purple, yellow, black; play cost 13; level 6; DP 13000.
//! Traits: Shaman, Olympos XII, Iliad, TS.
//! Form: Mega. Attribute: Virus.
//! Digivolve:
//! purple/yellow/black Lv.5: Cost 5.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] [Minervamon]: Cost 2[Digivolve] Lv.5 w/[TS] trait: Cost 4
//! [On Play] [When Digivolving] You may play up to 8 play cost's total worth of [Iliad] trait cards from your hand or trash without paying the costs. Then, to 1 of your opponent's Digimon, give -4000 DP until their turn ends for each of your [Iliad] or [TS] trait Digimon or Tamers.[All Turns] All of your [Iliad] trait Digimon gain ＜Alliance＞, ＜Reboot＞, ＜Blocker＞ and +2000 DP.
//! [Special Play Condition] Assembly -5: [Minervamon]
//! Inherited:
//! ー
//! Security:
//! None.

use crate::card_query::catalog::bt26_081::{ILIAD, MINERVAMON, TS};
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_081::{DP_PICK, PLAY_PICK};

fn play_then_reduce(ctx: &Ctx) -> RunResult {
    let filter = CardFilter::any().with_trait(&ILIAD);
    let selected = ctx.for_play(
        ctx.controller,
        CardZone::Hand,
        ctx.pick_budget_cards_prompt(
            &[
                (BudgetSource::Hand, filter),
                (BudgetSource::Trash(ctx.controller), filter),
            ],
            CardBudget::printed_play_cost(8),
            &PLAY_PICK,
        ),
    )?;
    let ops = Simultaneous::PlayWithoutPaying {
        sources: selected
            .into_iter()
            .map(|card| PlaySource::Selected { card })
            .collect(),
        trigger_on_play: true,
        enters_suspended: false,
        then_grant: None,
    }
    .into_ops();
    if ops.is_empty() {
        return reduce_dp(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| reduce_dp(ctx)))
}

fn reduce_dp(ctx: &Ctx) -> RunResult {
    let count = ctx
        .game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|card| {
                (card.is_digimon() || card.is_tamer())
                    && (ILIAD.matches(&card) || TS.matches(&card))
            })
        })
        .count();
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: (-4000i32).saturating_mul(i32::try_from(count).unwrap_or(i32::MAX)),
        duration: until_their_turn_end(ctx),
    }]))
}

const PLAY_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| play_then_reduce(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "BT26-081",
    name: "メルヴァモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    traits: &[
        TypeTrait::SHAMAN,
        TypeTrait::OLYMPOS_XII,
        TypeTrait::ILIAD,
        TypeTrait::TS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ミネルヴァモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["TS"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    assembly: Some(AssemblyReq {
        discount: 5,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            is: |card| MINERVAMON.matches(&card),
            count: 1,
            level: None,
        }]),
        distinct_names: false,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play up to 8 play cost's total worth of [Iliad] trait cards from your hand or trash without paying the costs. Then, to 1 of your opponent's Digimon, give -4000 DP until their turn ends for each of your [Iliad] or [TS] trait Digimon or Tamers.",
                "【登場時】【進化時】自分の手札/トラッシュから、特徴「イリアス」を持つカードを登場コスト合計8まで、コストを支払わず登場できる。その後、相手のターン終了まで、相手のデジモン1体を特徴「イリアス」/「TS」を持つ自分のデジモン/テイマー1体ごとに、DP-4000。",
                "【登場時】【進化時】從我方手牌/廢卡區中，擁有「伊利亞斯」特徵的卡片合計在登場消耗值8以內不需耗費消耗值即可登場。之後，在對方回合結束前，我方每有1隻擁有「伊利亞斯」/「TS」特徵的數碼寶貝/馴獸師，對方1隻數碼寶貝的DP值-4000。",
                "【登场时】【进化时】可以从我方的手牌/废弃区中，不支付费用登场拥有“伊利亚斯”特征且登场费用合计最多为8的卡牌。此后，选择对方的1只数码宝贝，直到对方的回合结束为止，我方的场上每存在1只拥有“伊利亚斯”/“TS”特征的数码宝贝/驯兽师，被选中的数码宝贝DP-4000。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-2",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] All of your [Iliad] trait Digimon gain ＜Alliance＞, ＜Reboot＞, ＜Blocker＞ and +2000 DP.",
                "【お互いのターン】特徴「イリアス」を持つ自分のデジモン全ては≪連携≫と≪再起動≫と≪ブロッカー≫を得て、DP+2000。",
                "【雙方回合】我方擁有「伊利亞斯」特徵的數碼寶貝全數獲得《聯手》和《再起動》和《格擋》、DP值+2000。",
                "【双方的回合】我方所有拥有“伊利亚斯”特征的数码宝贝获得《联协》《重启》和《阻挡者》效果，且DP+2000。",
            ),
        },
    ],
    effects: &[
        Effect::new(When::OnPlay, PLAY_BOX),
        Effect::new(When::WhenDigivolving, PLAY_BOX),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(|card| card.is_digimon() && ILIAD.matches(&card)),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Dp(2000),
                Modifier::Keyword(Property::Alliance),
                Modifier::Keyword(Property::Reboot),
                Modifier::Keyword(Property::Blocker),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    const fn body(number: &'static str, cost: i32, dp: i32) -> CardDef {
        CardDef {
            number,
            name: number,
            card_type: CardType::Digimon,
            play_cost: CardNumber::new(cost),
            dp: CardNumber::new(dp),
            level: CardNumber::new(3),
            ..CardDef::EMPTY
        }
    }
    static I3: CardDef = CardDef {
        traits: &[TypeTrait::ILIAD, TypeTrait::TS],
        ..body("T555-I3", 3, 3000)
    };
    static I5: CardDef = CardDef {
        traits: &[TypeTrait::ILIAD],
        ..body("T555-I5", 5, 5000)
    };
    static TAMER: CardDef = CardDef {
        card_type: CardType::Tamer,
        traits: &[TypeTrait::TS],
        ..body("T555-TAMER", 3, 0)
    };
    static ILIAD_TAMER: CardDef = CardDef {
        card_type: CardType::Tamer,
        traits: &[TypeTrait::ILIAD],
        ..body("T555-ITAMER", 5, 0)
    };
    static OPTION: CardDef = CardDef {
        card_type: CardType::Option,
        traits: &[TypeTrait::ILIAD],
        ..body("T555-OPTION", 3, 0)
    };
    static FILL: CardDef = body("T555-FILL", 3, 30000);
    static AURA: CardDef = CardDef {
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(|d, _| d.is_digimon()),
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(-9000)]),
        }],
        ..body("T555-AURA", 3, 30000)
    };
    fn setup() -> (Game, Registry) {
        let mut defs = cards::all_cards();
        defs.extend([&I3, &I5, &TAMER, &ILIAD_TAMER, &OPTION, &FILL, &AURA]);
        let mut players = [Player::default(), Player::default()];
        for p in &mut players {
            p.deck = vec![FILL.number.into(); 8];
            p.security = vec![SecCard::down(FILL.number.into()); 3];
        }
        players[0].hand = vec![CARD.number.into()];
        players[0]
            .battle
            .push(Instance::new(1, vec!["BT24-041".into()]));
        players[1]
            .battle
            .push(Instance::new(9, vec![FILL.number.into()]));
        let mut g = Game::from_players(players);
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.ensure_next_iid(100);
        (g, Registry::new(defs))
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, picks: Vec<usize>, mut step: StepResult) {
        for _ in 0..40 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().unwrap().kind;
            let answer = match kind.selection_kind() {
                DecisionKind::ChooseCardsSumCapped { .. } => Answer::Indices(picks.clone()),
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![9]),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                _ => crate::card_test_choices::first_complete_selection(kind),
            };
            let answer = kind.selected_answer(answer);
            *e = Engine::restore(
                serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap(),
                r,
            );
            step = e.resume(answer);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
    }
    fn top(view: &InstanceView) -> Option<&str> {
        let StackView::Visible { stack } = &view.stack;
        stack.last()?.card.as_deref()
    }

    fn evolve() -> Action {
        Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        }
    }

    #[test]
    fn whole_card_evolution_mixed_play_counts_both_types_and_grants_all_keywords() {
        let (mut g, r) = setup();
        g.players[0].hand.push(I3.number.into());
        g.players[0].trash = vec![ILIAD_TAMER.number.into()];
        g.players[0]
            .battle
            .push(Instance::new(2, vec![TAMER.number.into()]));
        g.players[0]
            .battle
            .push(Instance::new(3, vec![OPTION.number.into()]).with_effect_placement());
        g.players[0]
            .breeding
            .push(Instance::new(4, vec![I3.number.into()]));
        let mut e = Engine::new(g, &r);
        let step = e.act(evolve());
        finish(&mut e, &r, vec![0, 1], step);
        assert_eq!(
            e.game().memory,
            8,
            "Minervamon exact-name evolution costs 2"
        );
        let view = player_view(e.game(), 0, &r).expect("board query settles");
        let target = view.players[1].battle.iter().find(|i| i.iid == 9).unwrap();
        assert_eq!(target.effective_dp, Some(14000));
        let host = view.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(host.effective_dp, Some(15000));
        let child = view.players[0]
            .battle
            .iter()
            .find(|i| top(i) == Some(I3.number))
            .unwrap();
        assert_eq!(child.effective_dp, Some(5000));
        for key in ["Alliance", "Reboot", "Blocker"] {
            assert!(
                serde_json::to_string(&child.modifiers)
                    .unwrap()
                    .contains(key)
            );
        }
        assert_eq!(view.players[0].breeding[0].effective_dp, Some(3000));
        assert!(
            !serde_json::to_string(
                &view.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap()
                    .modifiers
            )
            .unwrap()
            .contains("Blocker")
        );
    }

    #[test]
    fn iliad_options_have_use_costs_and_cannot_enter_the_play_budget() {
        let (mut game, registry) = setup();
        let options = [
            "BT24-090", "BT24-093", "BT24-094", "BT25-094", "BT25-095", "BT25-097", "BT25-099",
            "BT25-102",
        ];
        for option in options {
            let card = registry.get(option).unwrap();
            assert_eq!(card.card_type, CardType::Option);
            assert!(card.traits.contains(&TypeTrait::ILIAD));
            game.players[0].hand.push(option.into());
            game.players[0].trash.push(option.into());
        }
        game.players[0].hand.push(I3.number.into());
        game.players[0].trash.push(ILIAD_TAMER.number.into());
        let mut engine = Engine::new(game, &registry);
        let step = engine.act(evolve());
        let DecisionKind::ChooseCardsSumCapped {
            options, values, ..
        } = &engine.decision().unwrap().kind
        else {
            panic!("expected a shared play budget")
        };
        assert_eq!(options, &[I3.number, ILIAD_TAMER.number]);
        assert_eq!(values, &[3, 5]);
        finish(&mut engine, &registry, vec![0, 1], step);
        assert_eq!(engine.game().players[0].trash.len(), 8);
        assert_eq!(engine.game().players[0].hand.len(), 9);
        assert_eq!(engine.game().players[0].battle.len(), 3);
    }

    #[test]
    fn q7115_decline_still_reduces_dp_and_q7209_payment_discount_is_not_budget() {
        let (mut g, r) = setup();
        g.players[0].hand.push("BT24-041".into());
        g.players[0].trash = vec![I5.number.into()];
        let mut e = Engine::new(g, &r);
        let step = e.act(evolve());
        if let Some(d) = e.decision()
            && let DecisionKind::ChooseCardsSumCapped {
                options, values, ..
            } = d.kind.selection_kind()
        {
            let i = options.iter().position(|n| n == "BT24-041").unwrap();
            assert_eq!(values[i], 12);
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![i])),
                StepResult::AwaitDecision
            );
        }
        finish(&mut e, &r, vec![], step);
        assert_eq!(
            player_view(e.game(), 0, &r)
                .expect("board query settles")
                .players[1]
                .battle[0]
                .effective_dp,
            Some(26000)
        );
        assert_eq!(e.game().players[0].hand.len(), 2);
        assert!(
            e.game().players[0]
                .hand
                .iter()
                .any(|card| card == "BT24-041")
        );
    }

    #[test]
    fn q7116_zero_dp_new_cards_count_before_rule_check() {
        let (mut g, r) = setup();
        g.players[0].hand.push(I3.number.into());
        g.players[1]
            .battle
            .push(Instance::new(8, vec![AURA.number.into()]));
        let mut e = Engine::new(g, &r);
        let step = e.act(evolve());
        finish(&mut e, &r, vec![0], step);
        assert_eq!(
            player_view(e.game(), 0, &r)
                .expect("board query settles")
                .players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .unwrap()
                .effective_dp,
            Some(22000)
        );
        assert!(e.game().players[0].trash.iter().any(|n| n == I3.number));
        assert_eq!(e.game().players[0].battle.len(), 1);
    }

    #[test]
    fn whole_card_on_play_assembly_and_all_printed_evolution_lines() {
        let (mut g, r) = setup();
        g.players[0].battle.clear();
        g.players[0].trash = vec!["BT24-041".into(), I5.number.into()];
        let action = legal_actions(&g, &r)
            .expect("board query settles")
            .into_iter()
            .find(|a| matches!(a, Action::Assembly { .. }))
            .unwrap();
        let mut e = Engine::new(g, &r);
        let step = e.act(action);
        finish(&mut e, &r, vec![], step);
        assert_eq!(e.game().memory, 2);
        let host = &e.game().players[0].battle[0];
        assert_eq!(host.stack().len().saturating_sub(1), 1);
        assert!(host.stack().iter().any(|s| s.as_str() == "BT24-041"));
        assert_eq!(
            player_view(e.game(), 0, &r)
                .expect("board query settles")
                .players[1]
                .battle[0]
                .effective_dp,
            Some(26000)
        );
        for (source, cost) in [
            ("BT25-040", 4),
            ("BT1-060", 5),
            ("BT2-060", 5),
            ("BT2-075", 5),
        ] {
            let (mut g, r) = setup();
            g.players[0].battle = vec![Instance::new(1, vec![source.into()])];
            if legal_actions(&g, &r)
                .expect("board query settles")
                .contains(&evolve())
            {
                let mut e = Engine::new(g, &r);
                let step = e.act(evolve());
                finish(&mut e, &r, vec![], step);
                assert_eq!(e.game().memory, 10 - cost);
            } else {
                panic!("missing evolution from {source}");
            }
        }
    }
}
