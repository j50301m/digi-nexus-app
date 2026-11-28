//! EX9-055 Abbadomon.
//! digimon; black; play cost 11; level 6; DP 11000.
//! Traits: Unidentified.
//! Form: Mega. Attribute: Unknown.
//! Digivolve:
//! black Lv.5: Cost 3.
//! Effect:
//! [On Play] [When Digivolving] If there are 4 or more total [Negamon] in your trash and your Digimon's digivolution cards, you may play 1 [Abbadomon Core] from your hand or trash to your empty breeding area without paying the cost.[End of All Turns] [Once Per Turn] By placing 1 level 6 or lower Digimon card with [Negamon] in its text from your trash as this Digimon's top digivolution card, delete 1 of your opponent's Digimon with the same level as the placed card.
//! [Special Play Condition] Assembly -6: 4 [Negamon]When this would be played, by placing the specified cards from the trash under it, reduce the play cost.
//! Inherited:
//! None.
//! Security:
//! None.

use crate::card_query::catalog::ex9_055 as query;
use crate::cards::prelude::*;

fn is_negamon_named(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}
fn is_abbadomon_core(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}
fn placeable_negamon_text(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 6)
        && crate::card_query::catalog::ex9_055::TEXT_NEGAMON.matches(&d)
}

use crate::decision::prompt::catalog::ex9_055::BREEDING_GATE;
use crate::decision::prompt::catalog::ex9_055::DELETE_PICK;
use crate::decision::prompt::catalog::ex9_055::PLACE_GATE;
use crate::decision::prompt::catalog::ex9_055::PLACE_PICK;

fn on_play_when_dig(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Gate: ≥4 [Negamon] named + empty breeding + an [Abbadomon Core] in hand or trash.
    if count_negamon_named(
        ctx.game,
        ctx.registry,
        p,
        &crate::card_query::catalog::ex9_055::PRINTED_1,
    ) < 4
    {
        return Ok(Outcome::Nothing);
    }
    if ctx.game.breeding(p).next().is_some() {
        return Ok(Outcome::Nothing); // "to your EMPTY breeding area"
    }
    let mut cands: Vec<(CardZone, usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_abbadomon_core))
        .map(|(i, c)| (CardZone::Hand, i, c.clone()))
        .collect();
    cands.extend(
        ctx.game
            .trash(p)
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_abbadomon_core))
            .map(|(i, c)| (CardZone::Trash, i, c.clone())),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&BREEDING_GATE, |ctx| {
        let cards = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let zones = cands.iter().map(|(z, _, _)| *z).collect();
        let Some(&pick) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_zoned_prompt(cards, zones, 1, 1, &BREEDING_GATE),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(zone, index, _)) = cands.get(pick) else {
            return Ok(Outcome::Nothing);
        };
        let op = match zone {
            CardZone::Hand => Op::PlayHandCardToBreeding {
                player: p,
                hand_index: index,
                payment: Payment::WithoutPaying,
            },
            CardZone::Trash => Op::PlayTrashCardToBreeding {
                player: p,
                trash_index: index,
                payment: Payment::WithoutPaying,
            },
            _ => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

const END_OF_ALL_TURNS_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
            host: CostPlacementHost::This,
            accept: placeable_negamon_text,
            count: CostCardCount::Exact(1),
            auto_all: true,
            prompt: &PLACE_PICK,
            below_top: true,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let Some(paid) = input.paid() else {
                return Ok(Outcome::Nothing);
            };
            let applied = paid.applied();

            let placed_level = applied
                .placed_cards(0, me)
                .next()
                .and_then(|card| ctx.registry.get(card))
                .map_or(CardNumber::ABSENT, |d| d.printed_level());
            let mut ops: Vec<Op> = Vec::new();
            // Delete 1 opponent Digimon whose level equals the placed card's level.
            let lvl = placed_level;
            if lvl.exists() {
                let targets: Vec<Iid> = ctx
                    .all_digimons(Filter::opponent_digimon())
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid)
                            .map_or(CardNumber::ABSENT, |d| d.effective_level())
                            == lvl
                    })
                    .collect();
                if !targets.is_empty()
                    && let Some(t) = ctx
                        .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
                        .into_iter()
                        .next()
                {
                    ops.push(Op::Delete { iid: t });
                }
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-055",
    name: "アバドモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    form: Form::Mega,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    assembly: Some(AssemblyReq {
        discount: 6,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: is_negamon_named,
            count: 4,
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
                "[On Play] [When Digivolving] If there are 4 or more total [Negamon] in your trash and your Digimon's digivolution cards, you may play 1 [Abbadomon Core] from your hand or trash to your empty breeding area without paying the cost.",
                "【登場時】【進化時】自分のトラッシュとデジモンの進化元に「ネガーモン」が合計4枚以上あるなら、自分の手札/トラッシュから、空いている自分の育成エリアに「アバドモンコア」1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】若我方廢卡區中或數碼寶貝進化元中的「負面獸」合計有4張以上，從我方手牌/廢卡區中，1張「亞巴頓獸核心」不需耗費消耗值即可在我方育成區空位登場。",
                "【登场时】【进化时】若我方废弃区中和我方数码宝贝的进化源中合计有4张或更多“负面兽”，则可以从我方的手牌/废弃区中，不支付费用将1张“亚巴顿兽 核心”登场到我方空闲的养成区中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of All Turns] [Once Per Turn]",
                "【お互いのターン終了時】[ターンに1回]",
                "【雙方回合結束時】［每回合1次］",
                "【双方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of All Turns] [Once Per Turn] By placing 1 level 6 or lower Digimon card with [Negamon] in its text from your trash as this Digimon's top digivolution card, delete 1 of your opponent's Digimon with the same level as the placed card.",
                "【お互いのターン終了時】[ターンに1回]自分のトラッシュから、「ネガーモン」の記述があるLv.6以下のデジモンカード1枚をこのデジモンの進化元の上に置くことで、置いたカードと同じLv.の相手のデジモン1体を消滅させる。",
                "【雙方回合結束時】［每回合1次］從我方廢卡區中，將1張有記載「負面獸」Lv.6以下的數碼寶貝卡放置在此數碼寶貝的進化元上面，並消滅對方1隻Lv.和放置的卡片相同的數碼寶貝。",
                "【双方的回合结束时】[每回合1次]可从我方的废弃区中，将1张记述有“负面兽”且等级不高于Lv.6的数码宝贝卡牌置于此数码宝贝的进化源最上方，并消灭对方1只与被放置的卡牌相同Lv.数值的数码宝贝。",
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
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_ALL_TURNS_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CORE: CardDef = CardDef {
        number: "EX9-057",
        name: "アバドモンコア",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static NEGA: CardDef = CardDef {
        number: "EX9-005",
        name: "ネガーモン",
        card_type: CardType::DigiEgg,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.4 Digimon with [Negamon] in its text (name-contains) — the [End of All Turns] cost.
    static NEGA_LV4: CardDef = CardDef {
        number: "T-NZ",
        name: "ネガーモン Zeta",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The Lv.5 base EX9-055 digivolves from, and (as an opponent) a plain Lv.4 delete target.
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP_LV4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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
        g.next_iid = 40;
        g.players[0].deck = vec!["T-L5".into(); 4];
        g.players[1].deck = vec!["T-L5".into(); 4];
        g
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &CORE, &NEGA, &NEGA_LV4, &LV5, &OPP_LV4])
    }

    // Assembly -6 with 4 [Negamon] from the trash, and the [On Play] it opens: the four materials
    // become digivolution cards (so they still count toward "4 or more total"), and the Abbadomon
    // Core is played free into the empty breeding area.
    #[test]
    fn assembly_play_then_on_play_puts_core_in_breeding() {
        let r = reg();
        let mut g = base_game();
        g.memory = 6; // play cost 11 − 6 = 5
        g.players[0].hand = vec!["EX9-055".into(), "EX9-057".into()];
        g.players[0].trash = vec!["EX9-005".into(); 4];
        let mut e = Engine::new(g, &r);
        act_scripted(
            &mut e,
            Action::Assembly {
                player: 0,
                hand_idx: 0,
                trash_indices: vec![0, 1, 2, 3],
            },
            &[
                Answer::Indices(vec![0, 1, 2, 3]),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            ],
        );
        let c = e.committed();
        let me = c.players[0].battle.first().expect("EX9-055 landed");
        assert_eq!(me.stack_top().map(String::as_str), Some("EX9-055"));
        assert!(!me.entered_by_effect, "Assembly is a normal play");
        assert!(
            c.players[0].breeding[0].entered_by_effect,
            "the Core was played by an effect"
        );
        assert!(c.players[0].breeding[0].played_this_turn);
        assert_eq!(
            me.stack().iter().filter(|s| *s == "EX9-005").count(),
            4,
            "the four [Negamon] became digivolution cards"
        );
        assert_eq!(
            c.players[0]
                .breeding
                .first()
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX9-057"),
            "the Core was played free into the empty breeding area"
        );
        assert!(c.players[0].hand.is_empty());
        assert_eq!(c.memory, 6 - 5, "Assembly paid 11 − 6, the Core was free");
    }

    #[test]
    fn real_assembly_and_breeding_play_keep_distinct_causes_and_notifications() {
        let registry = Registry::new(crate::cards::all_cards());
        for from_trash in [false, true] {
            let mut game = base_game();
            game.memory = 10;
            game.next_iid = 100;
            game.players[0].battle = vec![inst(1, &["BT25-077"])];
            game.players[1].battle = vec![inst(2, &["ST1-10"])];
            game.players[0].hand = vec!["EX9-055".into()];
            game.players[0].trash = vec!["EX9-005".into(); 4];
            if from_trash {
                game.players[0].trash.push("EX9-057".into());
            } else {
                game.players[0].hand.push("EX9-057".into());
            }
            let mut engine = Engine::new(game, &registry);
            let mut result = engine.act(Action::Assembly {
                player: 0,
                hand_idx: 0,
                trash_indices: vec![0, 1, 2, 3],
            });
            let mut questions = 0;
            while result == StepResult::AwaitDecision {
                questions += 1;
                assert!(questions < 20);
                engine = Engine::restore(
                    serde_json::from_slice(&serde_json::to_vec(&engine.snapshot()).unwrap())
                        .unwrap(),
                    &registry,
                );
                let decision = engine.decision().unwrap();
                let answer = match decision.kind.selection_kind() {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        Answer::Bool(decision.prompt.source.as_deref() == Some("EX9-055"))
                    }
                    DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        if decision.prompt.source.as_deref() == Some("BT25-077") =>
                    {
                        Answer::Iids(vec![])
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    kind => panic!("breeding play must not trigger Bacchusmon's delete: {kind:?}"),
                };
                result = engine.answer_choice(answer);
            }
            assert_eq!(result, StepResult::Idle);
            let game = engine.committed();
            assert!(
                !game.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 100)
                    .unwrap()
                    .entered_by_effect
            );
            let core = &game.players[0].breeding[0];
            assert_eq!(core.stack(), &["EX9-057"]);
            assert!(core.entered_by_effect && core.played_this_turn);
            assert_eq!(
                game.players[1].battle.len(),
                1,
                "breeding cannot trigger the mandatory by-effect delete"
            );
            assert_eq!(game.memory, 5);
            assert!(engine.events().iter().any(|event| matches!(event,
                crate::ClientEvent::Moved { from, to: Zone::Breeding, cards, .. }
                if *from == if from_trash { Zone::Trash } else { Zone::Hand }
                    && cards == &[Some("EX9-057".into())]
            )));
            assert_eq!(
                engine
                    .events()
                    .iter()
                    .filter(|event| matches!(event, crate::ClientEvent::Played { .. }))
                    .count(),
                1
            );
        }
    }

    // The same box on the [When Digivolving] side. With only 1 [Negamon] the "4 or more" gate is
    // shut, so nothing is even asked and the Core stays in hand.
    #[test]
    fn when_digivolving_gated_on_four_negamon() {
        let r = reg();
        let mut g = base_game();
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-L5"]));
        g.players[0].hand = vec!["EX9-055".into(), "EX9-057".into()];
        g.players[0].trash = vec!["EX9-005".into()]; // only 1
        let mut e = Engine::new(g, &r);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX9-055"),
            "the digivolution itself happened"
        );
        assert!(
            c.players[0].breeding.is_empty(),
            "under 4 [Negamon] the box does nothing"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX9-057".to_string()),
            "the Core is still in hand (the rest of the hand is the §8-1-3 draw)"
        );
    }

    /// Ruling ㊱ (round 5, §4-7-9/10): "4 or more total [Negamon] in your trash and your
    /// Digimon's digivolution cards" counts trash copies and FACE-UP digivolution copies; a
    /// FACE-DOWN digivolution card named Negamon has no card information and is not one of them.
    /// 2 in trash + 1 face-up dv + 1 face-DOWN dv = 3 → the gate stays shut; the same fourth copy
    /// face UP → 4 → the box fires (so the face-up and trash halves are proven to count).
    ///
    /// Revert proof: put the face-down term back into `common::count_negamon_named` (the
    /// pre-round-5 `+ i.facedown_digivolution_named_count(registry, "Negamon")`) → the first
    /// board counts 4 and plays the Core → red.
    #[test]
    fn a_face_down_negamon_digivolution_card_does_not_count_toward_four() {
        let r = reg();
        let drive = |fourth_face_down: bool| -> Game {
            let mut g = base_game();
            g.memory = 6;
            // iid 1: a Lv.5 on top of ONE face-up Negamon digivolution card.
            let mut host = inst(1, &["EX9-005", "T-L5"]);
            if fourth_face_down {
                host = host.with_facedown_digivolution(vec!["EX9-005".to_string()]);
            } else {
                host = inst(1, &["EX9-005", "EX9-005", "T-L5"]);
            }
            g.players[0].battle.push(host);
            g.players[0].hand = vec!["EX9-055".into(), "EX9-057".into()];
            g.players[0].trash = vec!["EX9-005".into(); 2];
            let mut e = Engine::new(g, &r);
            // Only the face-up board asks for activation and a Core pick.
            let script: &[Answer] = if fourth_face_down {
                &[]
            } else {
                &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))]
            };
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
        };
        let shut = drive(true);
        assert!(
            shut.players[0].breeding.is_empty(),
            "2 trash + 1 face-up dv + 1 face-DOWN dv = 3 [Negamon]: a face-down digivolution card \
             has no card information (§4-7-9/10, ruling ㊱), so the box does not fire"
        );
        assert!(
            shut.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX9-057".to_string()),
            "the Core stays in hand"
        );
        let open = drive(false);
        assert_eq!(
            open.players[0]
                .breeding
                .first()
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX9-057"),
            "the same fourth copy face UP is the fourth [Negamon]: trash + face-up dv both count"
        );
    }

    // Same board, four [Negamon] present: the [When Digivolving] box now fires.
    #[test]
    fn when_digivolving_plays_core_to_breeding() {
        let r = reg();
        let mut g = base_game();
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-L5"]));
        g.players[0].hand = vec!["EX9-055".into(), "EX9-057".into()];
        g.players[0].trash = vec!["EX9-005".into(); 4];
        let mut e = Engine::new(g, &r);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .breeding
                .first()
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX9-057"),
        );
    }

    #[test]
    fn on_play_lets_player_choose_trash_core_when_hand_core_also_exists() {
        let r = reg();
        let mut g = base_game();
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["T-L5"]));
        g.players[0].hand = vec!["EX9-055".into(), "EX9-057".into()];
        g.players[0].trash = vec!["EX9-005".into(); 4];
        g.players[0].trash.push("EX9-057".into());
        let mut e = Engine::new(g, &r);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![1]))))],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["EX9-057".to_string(), "T-L5".to_string()]
        );
        assert_eq!(c.players[0].trash, vec!["EX9-005".to_string(); 4]);
        assert_eq!(
            c.players[0]
                .breeding
                .first()
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX9-057")
        );
    }

    #[test]
    fn on_play_declining_leaves_both_core_copies() {
        let r = reg();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-L5"]));
        g.players[0].hand = vec!["EX9-055".into(), "EX9-057".into()];
        g.players[0].trash = vec!["EX9-005".into(); 4];
        g.players[0].trash.push("EX9-057".into());
        let mut e = Engine::new(g, &r);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["EX9-057".to_string(), "T-L5".to_string()]
        );
        assert_eq!(
            c.players[0].trash.last().map(|card| card.as_str()),
            Some("EX9-057")
        );
        assert!(c.players[0].breeding.is_empty());
    }

    // [End of All Turns][OPT]: pay by placing a ≤Lv.6 [Negamon]-text trash Digimon as the TOP
    // digivolution card, then delete an opponent Digimon of that card's level (Lv.4 here). The
    // opponent's Lv.5 is the same board's control: a wrong level must survive.
    #[test]
    fn end_of_turn_places_negamon_then_deletes_same_level_opponent() {
        let r = reg();
        let mut g = base_game();
        g.memory = 0; // Pass hands memory over, opening the end-of-turn window
        g.players[0].battle.push(inst(1, &["T-L5", "EX9-055"]));
        g.players[0].trash = vec!["T-NZ".into()];
        g.players[1].battle.push(inst(10, &["T-O4"])); // Lv.4 — matches the placed card
        g.players[1].battle.push(inst(11, &["T-L5"])); // Lv.5 — must survive
        let mut e = Engine::new(g, &r);
        act_scripted(
            &mut e,
            Action::Pass,
            &[
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0]),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(
            me.stack(),
            ["T-L5", "T-NZ", "EX9-055"],
            "the placed card went in directly BELOW the top card"
        );
        assert!(c.players[0].trash.is_empty(), "the cost left the trash");
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "the same-level opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 opponent was never a candidate"
        );
    }

    #[test]
    fn end_of_turn_reads_the_receipt_instead_of_the_selected_card() {
        let r = reg();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-NZ", "EX9-055"]));
        g.players[0].trash = vec!["T-NZ".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        g.players[1].battle.push(inst(11, &["T-L5"]));
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let choose_cost = || {
            let ctx = (Ctx::test_new(
                &g,
                &r,
                Some(1),
                Some("EX9-055".into()),
                0,
                crate::LiveEvent::TurnEnded,
                When::EndOfTurn,
                None,
                None,
                None,
                &answers,
                0,
            ))
            .test_activation();
            CARD.effects[2].test_run(&ctx).expect("choose the cost")
        };
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, then, .. }) =
            choose_cost()
        else {
            panic!("placement is a Paid cost");
        };
        assert!(
            matches!(cost.as_slice(), [crate::OpData::PlaceTrashCardsUnder { host: 1, indices, .. }] if indices == &[0])
        );
        // A synthetic receipt distinguishes the result from both Lv.4 snapshots.
        let answers = [Answer::Iids(vec![11])];
        let after = Ctx::test_new(
            &g,
            &r,
            Some(1),
            Some("EX9-055".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &answers,
            0,
        );
        let actual = crate::OpReportData::PlacedCards {
            host: 1,
            cards: vec!["T-L5".into()],
            complete: true,
        };
        assert!(matches!(
            then(&after, &crate::AppliedData::test_from_reports(vec![actual.clone()])).expect("receipt level"),
            crate::OutcomeData::Sequence(ops) if matches!(&(ops.as_slice()), [crate::OpData::Delete { iid: expected_instance_0 }] if expected_instance_0.eq(&11))
        ));
        for reports in [
            vec![crate::OpReportData::Failed],
            vec![crate::OpReportData::PlacedCards {
                host: 1,
                cards: vec![],
                complete: false,
            }],
            vec![crate::OpReportData::PlacedCards {
                host: 99,
                cards: vec!["T-L5".into()],
                complete: true,
            }],
            vec![crate::OpReportData::ReturnedCards {
                cards: vec!["T-L5".into()],
                complete: true,
            }],
            vec![crate::OpReportData::Took, actual],
            vec![crate::OpReportData::PlacedCards {
                host: 1,
                cards: vec!["NO-DEFINITION".into()],
                complete: true,
            }],
        ] {
            let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { then, .. }) =
                choose_cost()
            else {
                panic!("placement is a Paid cost");
            };
            assert!(matches!(
                then(&after, &crate::AppliedData::test_from_reports(reports))
                    .expect("no placed level"),
                crate::OutcomeData::Nothing
            ));
        }
    }

    #[test]
    fn end_of_turn_can_decline_cost_or_pay_without_an_opponent() {
        let r = reg();
        for pay in [false, true] {
            let mut g = base_game();
            g.memory = 0;
            g.players[0].battle.push(inst(1, &["EX9-055"]));
            g.players[0].trash = vec!["T-NZ".into()];
            let mut e = Engine::new(g, &r);
            act_scripted(
                &mut e,
                Action::Pass,
                &[if pay {
                    Answer::Indices(vec![0])
                } else {
                    Answer::Bool(false)
                }],
            );
            assert_eq!(e.committed().players[0].trash.len(), usize::from(!pay));
            assert_eq!(
                e.committed().players[0].battle[0].stack().len(),
                1 + usize::from(pay)
            );
        }
    }

    #[test]
    fn placement_reaction_waits_until_the_same_level_deletion() {
        static OBSERVER: CardDef = CardDef {
            number: "T-PLACE-OBSERVER",
            name: "Placement Observer",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            effects: &[Effect::new(
                When::WhenUnderPlaced,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let r = Registry::new(vec![&CARD, &NEGA_LV4, &OPP_LV4, &LV5, &OBSERVER]);
        let mut g = base_game();
        g.memory = 0;
        g.players[0]
            .battle
            .push(inst(1, &["T-PLACE-OBSERVER", "EX9-055"]));
        g.players[0].trash = vec!["T-NZ".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &r);
        let mut step = e.act(Action::Pass);
        let mut saw_delete = false;
        for _ in 0..16 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let answer = match e.decision().expect("paused").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10]);
                    assert!(e.game().players[0].trash.is_empty());
                    assert_eq!(
                        e.game().players[0].battle[0].stack(),
                        ["T-PLACE-OBSERVER", "T-NZ", "EX9-055"]
                    );
                    assert!(
                        e.game().players[0].hand.is_empty(),
                        "ordinary placement reaction is still pending"
                    );
                    assert_eq!(e.game().players[1].battle.len(), 1);
                    saw_delete = true;
                    Answer::Iids(vec![10])
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                other => panic!("unexpected decision: {other:?}"),
            };
            step = e.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(saw_delete);
        assert!(e.committed().players[1].battle.is_empty());
        assert_eq!(
            e.committed().players[0].hand.len(),
            1,
            "the placement reaction eventually runs"
        );
    }
}
