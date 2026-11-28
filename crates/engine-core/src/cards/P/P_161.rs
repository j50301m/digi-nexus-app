//! P-161 Bishop Device / ビショップ・デヴァイス — option; blue; play cost 3.
//! Level: None; DP: None; Form: None; Attribute: None; Traits: デヴァイス.
//! Digivolve: [].
//! Effect (en): While you don't have [Bishop Device] in the battle area, you may ignore this card's color requirements.When this card is trashed from the battle area, until the end of your opponent's turn, 1 of their Digimon or Tamers can't suspend.[Main] Until the end of your opponent's turn, 1 of their Digimon or Tamers can't suspend. Then, place this card in the battle area.
//! Effect (ja): 自分の「ビショップ・デヴァイス」がバトルエリアにない間、このカードは色条件を無視できる。このカードがバトルエリアから破棄されたとき、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。【メイン】相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。その後、このカードをバトルエリアに置く。
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): [Security] Return 1 of your opponent's level 5 or lower Digimon to the bottom of the deck. Then, add this card to the hand.
//! Security (ja): 【セキュリティ】Lv.5以下の相手のデジモン1体をデッキの下に戻す。その後、このカードを手札に加える。

use crate::card_query::catalog::p_161 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_161::*;

fn lock(ctx: &Ctx) -> RunResult {
    let candidates = ctx
        .all_digimons(Filter::opponent_digimon().card_type(None))
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .collect();
    let Some(iid) = ctx
        .pick_from_iids_prompt(candidates, 1, 1, &LOCK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid,
        restriction: Restriction::Suspend,
        duration: until_their_turn_end(ctx),
    }]))
}
fn main_effect(ctx: &Ctx) -> RunResult {
    let mut out = lock(ctx)?;
    if let Outcome::Sequence(ref mut ops) = out {
        ops.push(Op::PlaceThisOptionInBattle);
    } else {
        out = Outcome::Sequence(vec![Op::PlaceThisOptionInBattle]);
    }
    Ok(out)
}
fn waived(ctx: &PersistentCtx) -> bool {
    !ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| query::BISHOP.matches(&d))
    })
}
fn security(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &BOTTOM)?
    {
        ops.push(Op::ReturnToDeckBottom { iid, top: false });
    }
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "P-161",
    name: "ビショップ・デヴァイス",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::DEVICE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from the battle area, until the end of your opponent's turn, 1 of their Digimon or Tamers can't suspend.",
                "このカードがバトルエリアから破棄されたとき、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "這張卡片從戰鬥區中被廢除時，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "当此卡牌从战斗区中被丢弃时，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Until the end of your opponent's turn, 1 of their Digimon or Tamers can't suspend. Then, place this card in the battle area.",
                "【メイン】相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。その後、このカードをバトルエリアに置く。",
                "【主要】在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。之後，將這張卡片放置在戰鬥區。",
                "【主要】直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。此后，将此卡牌置于战斗区。",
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
                "[Security] Return 1 of your opponent's level 5 or lower Digimon to the bottom of the deck. Then, add this card to the hand.",
                "【セキュリティ】Lv.5以下の相手のデジモン1体をデッキの下に戻す。その後、このカードを手札に加える。",
                "【安全區】將對方1隻Lv.5以下的數碼寶貝放回卡組下面。之後，將這張卡片加入手牌。",
                "【安防】将对方1只等级不高于Lv.5的数码宝贝放回到其卡组最下方。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::OptionTrashedFromBattle,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| lock(ctx),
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
    color_waiver: Some(waived),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T536-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::MINERAL,
            TypeTrait::ROCK_DRAGON,
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
        ],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T536-MATCH",
        name: "Match",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        traits: &[
            TypeTrait::MINERAL,
            TypeTrait::ROCK,
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
            TypeTrait::THREE_MUSKETEERS,
        ],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T536-EVOLUTION",
        name: "Evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Black, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(9),
        traits: &[
            TypeTrait::AQUATIC,
            TypeTrait::CHRONICLE,
            TypeTrait::EARTH_DRAGON,
        ],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T536-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(7),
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
    fn setup() -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &EVOLUTION, &DRIVER]);
        let registry = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 20;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
        game.players[1].battle = vec![Instance::new(10, vec!["BT1-010".into()])];
        for p in &mut game.players {
            p.deck = vec!["BT1-010".into(); 12];
            p.security = vec![SecCard::down("BT1-010".into()); 3];
        }
        (game, registry)
    }
    fn pick(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(pick(selection, false))))
                }
            }
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseRevealedRoles { roles, .. } => {
                let mut used = std::collections::BTreeSet::new();
                let sets = roles
                    .iter()
                    .map(|role| {
                        role.groups
                            .iter()
                            .flat_map(|group| {
                                let picks = group
                                    .eligible
                                    .iter()
                                    .filter(|i| !used.contains(*i))
                                    .take(usize::from(group.min))
                                    .copied()
                                    .collect::<Vec<_>>();
                                used.extend(picks.iter().copied());
                                picks
                            })
                            .collect()
                    })
                    .collect();
                Answer::RoleIndices(sets)
            }
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } => Answer::Iids(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect()
            }),
            DecisionKind::ChooseCards {
                options,
                min,
                allow_none,
                ..
            } => Answer::Indices(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                (0..options.len().min(usize::from((*min).max(1)))).collect()
            }),
            DecisionKind::ChooseMode { decline: d, .. } => {
                Answer::Number(if decline { d.unwrap_or(0) as i32 } else { 0 })
            }
            DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseGrouped { groups, combos, .. } => {
                Answer::Indices(if let Some(first) = combos.first() {
                    first.clone()
                } else {
                    groups
                        .iter()
                        .flat_map(|g| g.eligible.iter().take(usize::from(g.min)))
                        .copied()
                        .collect()
                })
            }
            other => panic!("unexpected actual pause: {other:?}"),
        }
    }
    fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, decline: bool) {
        for _ in 0..40 {
            let Some(decision) = engine.decision().cloned() else {
                return;
            };
            let a = pick(&decision.kind, decline);
            let result = answer(engine, registry, a);
            assert!(!matches!(result, StepResult::Failed(_)));
        }
        panic!("did not finish actual choices");
    }

    #[test]
    fn main_locks_a_digimon_and_places_itself() {
        let (mut g, r) = setup();
        g.players[0].battle.clear();
        g.players[1]
            .battle
            .push(Instance::new(11, vec!["BT1-085".into()]));
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
        );
        finish(&mut e, &r, false);
        assert!(crate::restriction_active(
            e.game(),
            &r,
            10,
            Restriction::Suspend
        ));
        assert_eq!(e.game().players[0].battle[0].stack_top().unwrap(), "P-161");
    }
    #[test]
    fn duplicate_device_requires_color_and_empty_board_still_places() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![Instance::new(1, vec!["P-161".into()]).with_effect_placement()];
        g.players[1].battle.clear();
        assert!(
            !crate::legal_actions(&g, &r)
                .unwrap()
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
        g.players[0].battle.clear();
        let mut e = Engine::new(g, &r);
        assert_eq!(
            input(
                &mut e,
                &r,
                Ok(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
            ),
            StepResult::Idle
        );
        assert_eq!(e.game().players[0].battle.len(), 1);
    }
    #[test]
    fn security_returns_eligible_enemy_and_itself() {
        let (mut g, r) = setup();
        g.turn = 1;
        g.memory = -10;
        g.players[0].hand.clear();
        g.players[0].battle.clear();
        g.players[0].security = vec![SecCard::down("P-161".into())];
        g.players[1].battle[0].played_this_turn = false;
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 10,
                target: crate::AttackTarget::Player,
            }),
        );
        finish(&mut e, &r, true);
        assert!(e.game().players[1].battle.is_empty());
        assert_eq!(e.game().players[0].hand, vec!["P-161".to_string()]);
    }
    #[test]
    fn actual_critical_arm_fee_triggers_device_trash_and_locks_remaining_tamer() {
        let (mut g, r) = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![DRIVER.number.into()]),
            Instance::new(2, vec!["P-161".into()]).with_effect_placement(),
        ];
        g.players[0].hand = vec!["P-179".into()];
        g.players[1]
            .battle
            .push(Instance::new(11, vec!["BT1-085".into()]));
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
        );
        finish(&mut e, &r, false);
        assert!(crate::restriction_active(
            e.game(),
            &r,
            11,
            Restriction::Suspend
        ));
        assert!(e.game().players[0].trash.iter().any(|c| c == "P-161"));
    }
    #[test]
    fn printed_digimon_or_tamer_pool_excludes_effect_placed_options() {
        let (mut game, registry) = setup();
        game.players[1]
            .battle
            .push(Instance::new(11, vec!["BT1-085".into()]));
        game.players[1]
            .battle
            .push(Instance::new(12, vec!["BT19-095".into()]).with_effect_placement());
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
            ),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(),DecisionKind::ChooseDigimon {options,..} if options.contains(&10)&&options.contains(&11)&&!options.contains(&12))
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Iids(vec![11])),
            StepResult::Idle
        );
        assert!(crate::restriction_active(
            engine.game(),
            &registry,
            11,
            Restriction::Suspend
        ));
        assert!(!crate::restriction_active(
            engine.game(),
            &registry,
            10,
            Restriction::Suspend
        ));
    }
}
