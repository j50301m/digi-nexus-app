//! BT26-097 雷霆の覚醒 — Yellow Option / use cost 2 / TS.
//! 自分のセキュリティ1枚ごとに、このカードの使用コスト+1。
//! 【メイン】名称に「結城ダン」/「結城カナン」を含む自分のテイマー1体を自分の「アイギオモン」の進化元の下に置くことで、そのデジモンを手札/トラッシュの「ユピテルモン」に進化条件を無視してコストを支払わず進化できる。さらに、自分のトラッシュの名称に「アイギオテュースモン」を含むカード1枚を自分の「ユピテルモン」の進化元の上に置ける。
//! 【セキュリティ】自分の手札から、特徴「TS」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。その後、このカードを手札に加える。
//! Inherited: none. Q7169–Q7172: continuous cost; payment gates both benefits; the second host is independent.

use crate::card_query::catalog::bt26_097 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_097::{
    EVOLVE, HOST, PAY, PLACE, PLACE_HOST, PLAY, TAMER,
};
use crate::effect_evolution::catalog::bt26_097::IGNORE_ALL;

static MAIN: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PAY),
    payment: CostPlan::One(CostPart::PlaceFieldUnderField {
        source: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.game
                    .battle(ctx.controller)
                    .filter(|i| {
                        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                            d.is_tamer() && (query::DAN.matches(&d) || query::KANAN.matches(&d))
                        })
                    })
                    .map(|i| i.iid())
                    .collect()
            },
            prompt: &TAMER,
            auto_single: false,
        },
        destination: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon().matches_name(&query::AEGIOMON))
            },
            prompt: &HOST,
            auto_single: false,
        },
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
            return Ok(Outcome::Nothing);
        };
        let mut candidates = Vec::new();
        for zone in [CardZone::Hand, CardZone::Trash] {
            for index in ctx.effect_digivolve_candidates(
                &host,
                zone,
                &IGNORE_ALL.mode(),
                LineScope::PrintedRequirements,
                None,
                &|d| query::JUPITERMON.matches(&d),
            ) {
                candidates.push(match zone {
                    CardZone::Hand => SelectionSource::Hand(index),
                    _ => SelectionSource::Trash(index),
                });
            }
        }
        let picked = ctx.choose_card_sources_prompt(&candidates, (0, 1), &EVOLVE)?;
        let ops: Vec<_> = picked
            .first()
            .and_then(|source| {
                Some(match *source {
                    SelectedSource::Trash(trash_index) => Op::EffectDigivolveFromTrash {
                        controller: ctx.controller,
                        target: host,
                        trash_index,
                        payment: Payment::WithoutPaying,
                        requirements: IGNORE_ALL.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                    SelectedSource::Hand(hand_index) => Op::EffectDigivolveFromHand {
                        controller: ctx.controller,
                        target: host,
                        hand_index,
                        payment: Payment::WithoutPaying,
                        requirements: IGNORE_ALL.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    },
                    _ => return None,
                })
            })
            .into_iter()
            .collect();
        if ops.is_empty() {
            place_from_trash(ctx)
        } else {
            Ok(Outcome::then_sequence(ops, |ctx, _| place_from_trash(ctx)))
        }
    }),
});

fn place_from_trash(ctx: &Ctx) -> RunResult {
    let hosts = ctx.all_digimons(Filter::your_digimon().matches_name(&query::JUPITERMON));
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let candidates: Vec<_> = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, id)| {
            ctx.registry
                .get(id)
                .is_some_and(|d| query::AEGIOCHUSMON.matches(&d))
        })
        .map(|(index, _)| SelectionSource::Trash(index))
        .collect();
    let picked = ctx.choose_card_sources_prompt(&candidates, (0, 1), &PLACE)?;
    let Some(SelectedSource::Trash(index)) = picked.first() else {
        return Ok(Outcome::Nothing);
    };
    let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        player: ctx.controller,
        host,
        indices: vec![*index],
        below_top: true,
        order: PlacementOrder::Selected,
    }]))
}

fn security(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    play_or_use_free(
        ctx,
        &mut ops,
        PlayUsePermission::PlayOnly,
        |d| query::TS.matches(&d) && d.is_play_cost_at_most(5),
        &PLAY,
    )?;
    if ops.is_empty() {
        Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
    } else {
        Ok(Outcome::then_sequence(ops, |_, _| {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        }))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT26-097",
    name: "雷霆の覚醒",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::TS],
    option_cost: Some(OptionCost::Everywhere(|ctx| {
        2_i32.saturating_add(ctx.game.security_len(ctx.controller).min(i32::MAX as usize) as i32)
    })),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "Add 1 to this card's use cost for each of your security cards.[Main] By placing 1 of your Tamers with [Dan Yuki] or [Kanan Yuki] in their names as any of your [Aegiomon]'s bottom digivolution card, it may digivolve into [Jupitermon] in the hand or trash, ignoring digivolution requirements and without paying the cost. After, you may place 1 card with [Aegiochusmon] in its name in your trash as any of your [Jupitermon]'s top digivolution card.",
                "自分のセキュリティ1枚ごとに、このカードの使用コスト+1。【メイン】名称に「結城ダン」/「結城カナン」を含む自分のテイマー1体を自分の「アイギオモン」の進化元の下に置くことで、そのデジモンを手札/トラッシュの「ユピテルモン」に進化条件を無視してコストを支払わず進化できる。さらに、自分のトラッシュの名称に「アイギオテュースモン」を含むカード1枚を自分の「ユピテルモン」の進化元の上に置ける。",
                "我方安全區每有1張卡片，這張卡片的使用消耗值+1。【主要】將我方1隻名稱包含「結城丹」/「結城卡娜」的馴獸師放置在我方「埃癸奧獸」的進化元最下面，該數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌/廢卡區中的「朱庇特獸」。而且，可將1張我方廢卡區中名稱包含「埃癸奧都斯獸」的卡片放置在我方「朱庇特獸」的進化元上面。",
                "我方每持有1张安防卡牌，此卡牌的费用+1。\n【主要】可将我方场上1张名称中包含“结城丹”/“结城卡娜”的驯兽师置于我方“埃癸奥兽”的进化源最下方，并可以将该数码宝贝无视进化条件且不支付费用进化成手牌/废弃区中的“朱庇特兽”。接着，可以将我方废弃区中1张名称中包含“埃癸奥都斯兽”的卡牌置于我方“朱庇特兽”的进化源最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 play cost 5 or lower [TS] trait card from your hand without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札から、特徴「TS」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌中，1張擁有「TS」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌中，不支付费用登场1张拥有“TS”特征且登场费用不高于5的卡牌。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    const fn body(number: &'static str, name: &'static str) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        }
    }
    static AEGIO: CardDef = body("T551-AEGIO", "アイギオモン");
    static JUPITER: CardDef = CardDef {
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        ..body("T551-JUPITER", "ユピテルモン")
    };
    static DAN: CardDef = CardDef {
        card_type: CardType::Tamer,
        traits: &[crate::TypeTrait::TS],
        ..body("T551-DAN", "結城ダン")
    };
    static UNDER: CardDef = body("T551-UNDER", "アイギオテュースモン：グリーン");
    fn setup(trash_evolution: bool) -> (Game, Registry) {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle = vec![
            Instance::new(1, vec![AEGIO.number.into()]),
            Instance::new(2, vec![DAN.number.into()]),
            Instance::new(3, vec![JUPITER.number.into()]),
        ];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec![UNDER.number.into()];
        if trash_evolution {
            g.players[0].trash.push(JUPITER.number.into());
        } else {
            g.players[0].hand.push(JUPITER.number.into());
        }
        for p in &mut g.players {
            p.deck = vec![AEGIO.number.into(); 6];
            p.security = vec![SecCard::down(AEGIO.number.into()); 3];
        }
        (
            g,
            Registry::new(vec![&CARD, &AEGIO, &JUPITER, &DAN, &UNDER]),
        )
    }
    fn finish(e: &mut Engine<'_>, mut step: StepResult, skip: bool) {
        for _ in 0..30 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let answer = if skip && matches!(&d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if d.prompt.label.as_ref() == Some(&PLACE_HOST) {
                Answer::Iids(vec![3])
            } else {
                match d.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::YesNo if skip => Answer::Bool(false),
                    DecisionKind::ChooseCards { min: 0, .. } if skip => Answer::Indices(vec![]),
                    _ => crate::card_test_choices::first_complete_selection(&d.kind),
                }
            };
            let saved =
                serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap();
            *e = Engine::restore(saved, e.registry());
            step = e.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
    }
    #[test]
    fn pays_tamer_evolves_hand_or_trash_and_places_under_a_different_jupitermon() {
        for trash in [false, true] {
            let (g, r) = setup(trash);
            let mut e = Engine::new(g, &r);
            let step = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            finish(&mut e, step, false);
            let p = &e.committed().players[0];
            assert_eq!(e.committed().memory, 5);
            let evolved = p.battle.iter().find(|i| i.iid == 1).unwrap();
            assert_eq!(evolved.stack_top().unwrap().as_str(), JUPITER.number);
            assert_eq!(evolved.stack().first().unwrap().as_str(), DAN.number);
            let other = p.battle.iter().find(|i| i.iid == 3).unwrap();
            assert_eq!(other.stack().first().unwrap().as_str(), UNDER.number);
            assert_eq!(p.battle.len(), 2);
        }
    }
    #[test]
    fn declined_or_unpayable_by_cost_stops_both_benefits() {
        for missing in [false, true] {
            let (mut g, r) = setup(false);
            if missing {
                g.players[0].battle.remove(1);
            }
            let mut e = Engine::new(g, &r);
            let step = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            finish(&mut e, step, true);
            let p = &e.committed().players[0];
            assert_eq!(p.battle[0].stack_top().unwrap().as_str(), AEGIO.number);
            assert!(p.trash.iter().any(|n| n == UNDER.number));
            assert!(p.hand.iter().any(|n| n == JUPITER.number));
        }
    }
    #[test]
    fn no_evolution_candidate_still_allows_the_second_placement() {
        let (mut g, r) = setup(false);
        g.players[0].hand.truncate(1);
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        finish(&mut e, step, false);
        let p = &e.committed().players[0];
        assert_eq!(p.battle[0].stack_top().unwrap().as_str(), AEGIO.number);
        assert!(
            p.battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .stack()
                .iter()
                .any(|n| n == UNDER.number)
        );
    }
    #[test]
    fn security_optional_play_then_always_returns_to_hand() {
        for skip in [false, true] {
            let (mut g, r) = setup(false);
            g.players[1].hand = vec![DAN.number.into()];
            g.players[1].security = vec![SecCard::down(CARD.number.into())];
            let mut e = Engine::new(g, &r);
            let step = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            finish(&mut e, step, skip);
            let p = &e.committed().players[1];
            assert!(p.hand.iter().any(|n| n == CARD.number));
            assert_eq!(p.battle.len(), if skip { 0 } else { 1 });
            assert_eq!(e.committed().memory, 10);
        }
    }
}
