//! P-158 Jeri (Fake) / 偽ジュリ — tamer; colors: white.
//! Lv: None; DP: None; play/use: 4; form: None; attribute: None.
//! Traits: デ・リーパー.
//! [効果] 【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「デ・リーパー」を持つカード1枚を手札に加える。残りはデッキの下に戻す。
//! [効果] 【メイン】このテイマーをデッキの下に戻すことで、自分の手札から、特徴に「デ・リーパー」を持つ登場コスト3以下のデジモンカード1枚をコストを支払わずに登場できる。自分の「マザー デ・リーパー」1体の進化元1枚ごとに、この効果の登場コスト上限+1。
//! [セキュリティ効果] 【セキュリティ】このカードをコストを支払わずに登場させる。

use crate::card_query::catalog::p_158 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_158::*;

fn play(ctx: &Ctx) -> RunResult {
    let mothers = ctx.all_digimons(Filter::your_digimon().matches_name(&query::MOTHER));
    let mut limit = 3;
    if let Some(iid) = ctx
        .pick_from_iids_prompt(mothers, 1, 1, &MOTHER_PROMPT)?
        .first()
    {
        limit += ctx
            .game
            .instance(iid)
            .map_or(0, |i| i.digivolution_len())
            .min(i32::MAX as usize) as i32;
    }
    let cards = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, id)| {
            ctx.registry.get(id).is_some_and(|d| {
                d.is_digimon_card()
                    && d.matches_trait(&query::REAPER)
                    && d.play_cost().at_most(limit)
            })
        })
        .map(|(index, id)| (index, id.clone()))
        .collect::<Vec<_>>();
    let selected = ctx.for_play(
        ctx.controller,
        CardZone::Hand,
        ctx.pick_from_cards_prompt(
            cards.iter().map(|(_, id)| id.clone()).collect(),
            0,
            1,
            &PLAY_PROMPT,
        ),
    )?;
    Ok(ops_or_nothing(
        selected
            .first()
            .and_then(|i| cards.get(*i))
            .map(|(hand_index, _)| Op::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Hand,
                index: *hand_index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            })
            .into_iter()
            .collect(),
    ))
}
fn reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let selected = pick_one_revealed_where(
                ctx,
                &revealed,
                |d| d.matches_trait(&query::REAPER),
                &ADD_PROMPT,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(selected.into_iter().collect())],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}
static MAIN: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_PROMPT),
    payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
    benefit: &EffectStage::Process(|ctx, _| play(ctx)),
});
fn security(_: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "P-158",
    name: "偽ジュリ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::D_REAPER],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-search",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 4 cards of your deck. Add 1 card with the [D-Reaper] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「デ・リーパー」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中1張擁有「數碼死神」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“数码死神”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-play",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By returning this Tamer to the bottom of the deck, you may play 1 play cost 3 or lower Digimon card with the [D-Reaper] trait from your hand without paying the cost. For each digivolution card of 1 of your [Mother D-Reaper]s, add 1 to this effect's play cost maximum.",
                "【メイン】このテイマーをデッキの下に戻すことで、自分の手札から、特徴に「デ・リーパー」を持つ登場コスト3以下のデジモンカード1枚をコストを支払わずに登場できる。自分の「マザー デ・リーパー」1体の進化元1枚ごとに、この効果の登場コスト上限+1。",
                "【主要】將此馴獸師放回卡組下面，從我方手牌中，1張擁有「數碼死神」特徵登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。我方1隻「母型數碼死神」每有1張進化元卡，此效果的登場消耗值上限+1。",
                "【主要】可将此驯兽师放回到卡组最下方，并可以从我方的手牌中，不支付费用登场1张拥有“数码死神”特征且登场费用不高于3的数码宝贝卡牌。我方的1只“母型数码死神”每持有1张进化源，此效果的登场费用上限+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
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
                run: |ctx| reveal(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
            },
        ),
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
    use crate::state_selection_test_support::{answer, input, instance};
    fn registry() -> Registry {
        Registry::new(crate::cards::all_cards())
    }
    fn board() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec!["ST1-03".into(); 20];
            player.security = vec![SecCard::down("ST1-03".into()); 6];
        }
        game
    }
    fn scripted<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        action: Action,
        answers: &[Answer],
    ) {
        let mut step = input(engine, registry, Ok(action));
        let mut cursor = 0;
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine
                .decision()
                .expect("real public pause")
                .kind
                .selection_kind()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::ChooseReaction { options } => {
                    assert_eq!(engine.decision().unwrap().chooser, 0);
                    assert_eq!(
                        options
                            .iter()
                            .map(|option| option.card.as_str())
                            .collect::<Vec<_>>(),
                        vec!["EX2-007", "EX2-007"]
                    );
                    assert_eq!(
                        options.iter().map(|option| option.iid).collect::<Vec<_>>(),
                        vec![Some(2), Some(3)]
                    );
                    let raw = answers
                        .get(cursor)
                        .expect("explicit decline of both Mother reductions")
                        .clone();
                    assert_eq!(raw, Answer::Number(options.len() as i32));
                    cursor += 1;
                    raw
                }
                _ => {
                    let result = answers
                        .get(cursor)
                        .unwrap_or_else(|| {
                            panic!("missing scenario answer at {:?}", engine.decision())
                        })
                        .clone();
                    cursor += 1;
                    result
                }
            };
            step = answer(engine, registry, raw);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(
            cursor,
            answers.len(),
            "every declared answer reached a public pause"
        );
    }
    #[test]
    fn on_play_reveals_four_and_adds_one_d_reaper_without_playing_it() {
        let registry = registry();
        let mut game = board();
        game.players[0].hand = vec!["P-158".into()];
        game.players[0].deck.extend([
            "EX2-049".into(),
            "EX2-046".into(),
            "ST1-03".into(),
            "ST2-03".into(),
        ]);
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0])],
        );
        assert_eq!(engine.committed().players[0].hand, vec!["EX2-046"]);
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert_eq!(engine.committed().memory, 6);
        assert_eq!(engine.committed().players[0].deck.len(), 23);
    }
    #[test]
    fn main_pays_the_tamer_return_and_uses_only_the_selected_mothers_digivolution_count() {
        let registry = registry();
        for enough in [false, true] {
            let mut game = board();
            game.players[0].battle = vec![
                instance(1, &["P-158"], false),
                instance(2, &["EX2-046", "EX2-007"], false),
                instance(3, &["EX2-046", "EX2-046", "EX2-007"], false),
            ];
            game.players[0].hand = vec!["EX2-049".into()];
            let mut engine = Engine::new(game, &registry);
            let answers = if enough {
                vec![
                    Answer::Bool(true),
                    Answer::Iids(vec![3]),
                    Answer::Indices(vec![0]),
                    Answer::Number(2),
                ]
            } else {
                vec![Answer::Bool(true), Answer::Iids(vec![2])]
            };
            scripted(
                &mut engine,
                &registry,
                Action::ActivateMain { iid: 1 },
                &answers,
            );
            assert_eq!(
                engine.committed().players[0]
                    .deck
                    .first()
                    .map(|card| card.number().as_str()),
                Some("P-158")
            );
            assert!(
                !engine.committed().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .filter(|i| i.stack_top().map(String::as_str) == Some("EX2-049"))
                    .count(),
                usize::from(enough)
            );
            assert_eq!(engine.committed().memory, 10);
        }
    }
    #[test]
    fn security_plays_this_tamer_for_free_and_fires_its_own_search() {
        let registry = registry();
        let mut game = board();
        game.turn = 1;
        game.memory = -10;
        game.players[0].security.push(SecCard::down("P-158".into()));
        game.players[1]
            .battle
            .push(instance(10, &["ST1-03"], false));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("P-158")
        );
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .all(|id| id != "P-158")
        );
        assert_eq!(engine.committed().memory, -10);
    }
}
