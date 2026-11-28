//! P-154 Maildramon / メイルドラモン — digimon; colors: black.
//! Lv: 4; DP: 4000; play/use: 4; form: Armor Form; attribute: Free.
//! Traits: サイボーグ型.
//! 進化条件1: 黒 Lv.3から2.
//! [効果] 【お互いのターン】「ナイトモン」の記述がある他の自分のデジモンが相手の効果でバトルエリアを離れるとき、このデジモンをそのデジモンの進化元の下に置くことで、離れない。
//! [進化元効果] ≪ブロッカー≫（このデジモンはブロックタイミングでブロックできる）
//! Q&A: Q4268.

use crate::card_query::catalog::p_154 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_154::*;

fn leavers(ctx: &Ctx) -> Vec<Iid> {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return vec![];
    };
    members
        .iter()
        .filter(|m| {
            Some(&m.iid) != ctx.self_iid.as_ref()
                && !m.battle
                && m.by_player == Some(1 - ctx.controller)
                && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller && d.is_digimon && query::KNIGHT.matches_event(d)
                })
        })
        .map(|m| m.iid.clone())
        .collect()
}
static COVERED: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let targets = leavers(ctx);
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_PROMPT),
        payment: CostPlan::One(CostPart::PlaceFieldUnderField {
            source: CostPlacementHost::This,
            destination: CostPlacementHost::Field {
                candidates: leavers,
                prompt: &HOST_PROMPT,
                auto_single: false,
            },
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static KEEP: EffectStage = COVERED.stage();

pub static CARD: CardDef = CardDef {
    number: "P-154",
    name: "メイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Armor,
    attribute: Attribute::Free,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[TypeTrait::CYBORG],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your other Digimon with [Knightmon] in their texts would leave the battle area by your opponent's effects, by placing this Digimon as any of those Digimon's bottom digivolution card, they don't leave.",
                "【お互いのターン】「ナイトモン」の記述がある他の自分のデジモンが相手の効果でバトルエリアを離れるとき、このデジモンをそのデジモンの進化元の下に置くことで、離れない。",
                "【雙方回合】我方其他有記載「騎士獸」的數碼寶貝因對方的效果即將離開戰鬥區時，將此數碼寶貝放置在該數碼寶貝的進化元最下面，即不會離開。",
                "【双方的回合】当我方其它记述有“骑士兽”的数码宝贝因对方效果将要离开战斗区时，可将此数码宝贝置于该数码宝贝的进化源最下方，并使该数码宝贝不会离开。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Blocker＞ (This Digimon can block in the blocker timing.)",
                "≪ブロッカー≫（このデジモンはブロックタイミングでブロックできる）",
                "《格擋》（此數碼寶貝在格擋時間可以進行格擋）",
                "《阻挡者》",
            ),
        },
    ],
    effects: &[Effect::staged(
        When::WouldLeaveBoard,
        StagedEffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &KEEP,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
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
    fn one_actual_placement_prevents_all_matching_simultaneous_leavers_and_grants_inherited_blocker()
     {
        let registry = registry();
        let mut game = board();
        game.turn = 1;
        game.memory = -10;
        game.players[0].battle = vec![
            instance(1, &["P-154"], false),
            instance(2, &["BT7-058"], false),
            instance(3, &["BT7-058"], false),
        ];
        game.players[1]
            .battle
            .push(instance(10, &["ST1-11"], false));
        game.players[1].hand = vec!["BT25-093".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Indices(vec![0, 1])],
        );
        assert_eq!(
            engine.committed().players[0]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![2, 3]
        );
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["P-154", "BT7-058"]
        );
        assert!(crate::has_keyword(
            engine.committed(),
            &registry,
            2,
            Property::Blocker
        ));
        assert!(!engine.events().iter().any(
            |event| matches!(event,ClientEvent::Deleted {card,..} if matches!(card.iid,Some(2|3)))
        ));
    }
    #[test]
    fn decline_allows_the_leave_and_this_card_cannot_protect_itself() {
        let registry = registry();
        let mut game = board();
        game.turn = 1;
        game.memory = -10;
        game.players[0].battle = vec![
            instance(1, &["P-154"], false),
            instance(2, &["BT7-058"], false),
        ];
        game.players[1]
            .battle
            .push(instance(10, &["ST1-11"], false));
        game.players[1].hand = vec!["ST1-16".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![2]), Answer::Optional(None)],
        );
        assert_eq!(engine.committed().players[0].battle[0].iid, 1);
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        let mut game = board();
        game.turn = 1;
        game.memory = -10;
        game.players[0].battle.push(instance(1, &["P-154"], false));
        game.players[1]
            .battle
            .push(instance(10, &["ST1-11"], false));
        game.players[1].hand = vec!["ST1-16".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![1])],
        );
        assert!(engine.committed().players[0].battle.is_empty());
    }
    #[test]
    fn battle_is_outside_the_opponent_effect_replacement_condition() {
        let registry = registry();
        let mut game = board();
        game.players[0].battle = vec![
            instance(1, &["P-154"], false),
            instance(2, &["BT7-058"], false),
        ];
        game.players[1].battle.push(instance(10, &["ST1-11"], true));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert_eq!(engine.committed().players[0].battle[0].iid, 1);
    }
}
