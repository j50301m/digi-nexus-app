//! BT18-018 EmperorGreymon（カイゼルグレイモン） — Digimon / Red·Green·Blue / Lv.6 / DP 13000 / play cost 13 / Hybrid /
//!   Variable / [Dragon Warrior].
//! Digivolve: Red·Green·Blue Lv.5: Cost 5 (a colour list in ONE requirement slot is an OR, Q2965/
//!   Q939 — red OR green OR blue) PLUS (spirit, named): [Takuya Kanbara] w/5 [Hybrid]
//!   trait cards under: Cost 5.
//! Effect: [Special Digivolution Condition] [Digivolve] [Takuya Kanbara] w/5 [Hybrid] trait cards
//!           under: Cost 5
//!         [When Digivolving] For each color in this Digimon's digivolution cards, trash any 1
//!           digivolution card from your opponent's Digimon and suspend 1 of their Digimon. Then, this
//!           Digimon may attack.
//!         [Your Turn] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, it
//!           gains ＜Security A. +1＞ for the turn and unsuspends.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2925 — can digivolve for cost 5 even with MORE than 5 [Hybrid] cards under [Takuya Kanbara]
//!   (the gate is ≥5). Q4289 — 3 colours in the digivolution cards → repeat the trash+suspend 3 times.
//!   Q6583-6588 — spirit-from-Tamer semantics (the Tamer is NOT a digivolving Digimon; bonus draw
//!   happens; can't attack the turn the Tamer was played).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_018::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt18_018::TRASH_PICK;

/// One opponent under-card chosen across all opponent Digimon, EXCLUDING already-chosen (host, index)
/// pairs (the pure run sees the pre-op board, so successive picks must avoid re-selecting the same
/// under-card). Returns (host iid, stack index).
fn pick_opp_under_card(
    ctx: &Ctx,
    chosen: &[SelectedUnderCard],
    prompt: &PromptRef,
) -> Result<Option<SelectedUnderCard>, NeedDecision> {
    let opp = 1 - ctx.controller;
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for inst in ctx.game.battle(opp) {
        let is_digimon =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon());
        if !is_digimon {
            continue;
        }
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            if !chosen
                .iter()
                .any(|card| card.host() == inst.iid() && card.position() == si)
            {
                cands.push((inst.iid(), si, source_id.to_string()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(None);
    }
    Ok(ctx
        .choose_under_locations_prompt(
            &cands
                .iter()
                .map(|&(ref host, position, _)| (host.clone(), position))
                .collect::<Vec<_>>(),
            (1, 1),
            prompt,
        )?
        .first()
        .cloned())
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let reps = distinct_colors_under(ctx.game, ctx.registry, &me);
    let mut ops: Vec<Op> = Vec::new();
    let mut chosen_under: Vec<SelectedUnderCard> = Vec::new();
    for _ in 0..reps {
        if let Some(card) = pick_opp_under_card(ctx, &chosen_under, &TRASH_PICK)? {
            chosen_under.push(card);
        }
    }
    ops.extend(
        Simultaneous::TrashDigivolution(DigivolutionTrash::Chosen {
            cards: chosen_under,
            count: None,
        })
        .into_ops(),
    );
    if ops.is_empty() {
        return suspend_then_attack(ctx, me, reps);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        suspend_then_attack(ctx, me, reps)
    }))
}

fn suspend_then_attack(ctx: &Ctx, me: Iid, reps: usize) -> RunResult {
    let mut chosen = Vec::new();
    for _ in 0..reps {
        let cands = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|iid| !chosen.contains(iid))
            .collect::<Vec<_>>();
        if cands.is_empty() {
            break;
        }
        if let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
        {
            chosen.push(iid);
        }
    }
    let attack = move |_ctx: &Ctx| {
        Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
            attacker: me,
            scope: OptionalAttackScope::Any,
            end_of_turn: false,
        }]))
    };
    if chosen.is_empty() {
        return attack(ctx);
    }
    Ok(Outcome::then_sequence(
        Simultaneous::Suspend { targets: chosen }.into_ops(),
        move |ctx, _| attack(ctx),
    ))
}

/// `[Your Turn][OPT]` (`When::WhenWinningBattle`): when this Digimon deletes an opponent in battle,
/// grant SELF ＜Security A. +1＞ for the turn + unsuspend.
fn when_winning_battle(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        },
        Op::Unsuspend { iid: me },
    ]))
}

fn is_hybrid_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt18_018::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "BT18-018",
    name: "カイゼルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green, Color::Blue],
    form: Form::Hybrid,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    digivolve: &[
        // One printed Red/Green/Blue slot accepts any of its colours (Q2965/Q939).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    play_cost: CardNumber::new(13),
    // N2: spirit onto a [Takuya Kanbara] with ≥5 [Hybrid] cards under it, treated as a Lv.6 Digimon,
    // for a fixed memory cost of 5 — a SECOND way in, alongside the printed colour lines above.
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 6,
        },
        names: &["神原拓也"],

        cost: SpiritCost::Memory(5),
        min_under_cards: 5,
        under_pred: Some(is_hybrid_card),
        ..SpiritEvolution::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGON_WARRIOR],
    attribute: Attribute::Variable,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] For each color in this Digimon's digivolution cards, trash any 1 digivolution card from your opponent's Digimon and suspend 1 of their Digimon. Then, this Digimon may attack.",
                "【進化時】このデジモンの進化元の色1色ごとに、相手のデジモンの進化元を選んで1枚破棄し、相手のデジモン1体をレストさせる。その後、このデジモンでアタックできる。",
                "【進化時】此數碼寶貝的進化元每有1種顏色，選擇並廢除1張對方數碼寶貝的進化元卡、使對方1隻數碼寶貝休息。之後，可使用此數碼寶貝進行攻擊。",
                "【进化时】此数码宝贝的进化源中每有1种颜色，选择并丢弃对方数码宝贝的1张进化源，并将对方的1只数码宝贝转换为休息状态。此后，可以用此数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, it gains ＜Security A. +1＞ for the turn and unsuspends.",
                "【自分のターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、ターン終了まで、このデジモンは≪Sアタック+1≫を得て、このデジモンをアクティブにする。",
                "【我方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，在回合結束前，此數碼寶貝獲得《S攻擊+1》，並將此數碼寶貝置為活動狀態。",
                "【我方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，直到回合结束为止，此数码宝贝获得《安防攻击+1》效果，将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_winning_battle(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAKUYA: CardDef = CardDef {
        number: "T-TK",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HYBRID: CardDef = CardDef {
        number: "T-HY",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OU",
        name: "OppUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // N2 spirit: digivolve onto a [Takuya Kanbara] with ≥5 [Hybrid] cards under it (cost 5).
    #[test]
    fn n2_spirit_onto_takuya_with_5_hybrid_under() {
        static BLUE_HYBRID: CardDef = CardDef {
            number: "T-BH",
            name: "BlueHybrid",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            form: Form::Hybrid,
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &TAKUYA,
            &HYBRID,
            &BLUE_HYBRID,
            &FILL,
            &OPP_UNDER,
            &OPP_TOP,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 8;
        g.next_iid = 30;
        // A [Takuya Kanbara] Tamer with 5 [Hybrid] cards already under it (the top is the Tamer).
        g.players[0]
            .battle
            .push(inst(1, &["T-BH", "T-HY", "T-HY", "T-HY", "T-HY", "T-TK"]));
        g.players[0].hand = vec!["BT18-018".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        // An opponent Digimon with an under-card (so the [When Digivolving] has a trash candidate).
        g.players[1]
            .battle
            .push(inst(20, &["T-OU", "T-OU", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut saw_suspend = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    saw_suspend = true;
                    assert_eq!(e.game().players[1].battle[0].stack().len(), 1);
                    assert_eq!(
                        e.game().players[1].trash,
                        vec![OPP_UNDER.number.to_string(); 2]
                    );
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the "may attack"
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_suspend);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-018"),
            "EmperorGreymon spirit-evolved onto the [Takuya Kanbara] (≥5 [Hybrid] under)"
        );
    }

    // effect[1] [Your Turn][OPT]: winning a battle grants ＜Security A. +1＞ and unsuspends.
    #[test]
    fn when_winning_battle_grants_sec_attack_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-018"])); // 13000 DP, far above the foe
        let mut foe = inst(20, &["T-OU"]); // 3000 DP, loses the battle
        foe.suspended = true; // §11-2-7-1: a Digimon-targeted attack needs a SUSPENDED target
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opponent was deleted in battle"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "gained ＜Security Attack +1＞ for the turn"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "unsuspended after winning the battle"
        );
    }

    // Without 5 [Hybrid] cards under, the spirit line is NOT legal (the digivolve is a no-op).
    #[test]
    fn n2_spirit_blocked_without_5_hybrid() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &HYBRID, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 8;
        g.next_iid = 30;
        // Only 4 [Hybrid] cards under [Takuya Kanbara] → below the ≥5 gate.
        g.players[0]
            .battle
            .push(inst(1, &["T-HY", "T-HY", "T-HY", "T-HY", "T-TK"]));
        g.players[0].hand = vec!["BT18-018".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // No legal digivolve → the action is a no-op (Idle, host unchanged).
        let _ = r;
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-TK"),
            "the spirit line is illegal with only 4 [Hybrid] cards under (≥5 required)"
        );
    }

    // Every colour in the printed OR slot qualifies on its own.
    #[test]
    fn digivolves_from_a_red_green_or_blue_lv5() {
        static RED5: CardDef = CardDef {
            number: "T-R5",
            name: "Red5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static GREEN5: CardDef = CardDef {
            number: "T-G5",
            name: "Green5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static BLUE5: CardDef = CardDef {
            number: "T-B5",
            name: "Blue5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        // A fourth colour: on no line, so still refused.
        static YELLOW5: CardDef = CardDef {
            number: "T-Y5",
            name: "Yellow5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILL, &RED5, &GREEN5, &BLUE5, &YELLOW5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R5"]));
        g.players[0].battle.push(inst(2, &["T-G5"]));
        g.players[0].battle.push(inst(3, &["T-B5"]));
        g.players[0].battle.push(inst(4, &["T-Y5"]));
        g.players[0].hand = vec!["BT18-018".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        for target in [1, 2, 3] {
            assert!(
                legal.contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target
                }),
                "Lv.5 iid {target} is on the printed Red/Green/Blue line"
            );
        }
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 4
            }),
            "a yellow Lv.5 is on no printed line"
        );
    }
    use crate::state_selection_test_support::{input as state_input, instance as state_instance};

    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_rested_suspend_target_does_not_block_independent_attack_choice()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for rested in [false, true] {
            // Trusted snapshot: green Lv.5 Lillymon contributes one under-card color.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![state_instance(1, &["ST4-10"], false)];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[1].battle = vec![
                state_instance(10, &["ST1-03"], rested),
                state_instance(11, &["ST1-03"], false),
                state_instance(12, &["ST1-03"], true),
            ];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(&mut engine, &registry, Ok(action)),
                StepResult::AwaitDecision
            );
            let d = engine.decision().ok_or("suspend selection")?;
            assert_eq!(d.prompt.label.as_ref(), Some(&*SUSPEND_PICK));
            let DecisionKind::ChooseDigimon {
                options, min, max, ..
            } = d.kind.selection_kind()
            else {
                return Err("opponent selection".into());
            };
            assert_eq!(options, &vec![10, 11, 12]);
            assert_eq!((*min, *max), (1, 1));
            assert_eq!(
                state_selection_answer(&mut engine, &registry, Answer::Iids(vec![10]))?,
                StepResult::AwaitDecision
            );
            assert!(matches!(
                engine
                    .decision()
                    .ok_or("independent attack choice")?
                    .kind
                    .selection_kind(),
                DecisionKind::ChooseMode { .. }
            ));
            assert_eq!(
                state_selection_answer(&mut engine, &registry, Answer::Number(0))?,
                StepResult::Idle
            );
            assert_eq!(engine.committed().memory, 5);
            for (iid, suspended) in [(10, true), (11, false), (12, true)] {
                assert_eq!(
                    engine.committed().players[1]
                        .battle
                        .iter()
                        .find(|i| i.iid == iid)
                        .map(|i| i.suspended),
                    Some(suspended)
                );
            }
            assert!(
                !engine
                    .events()
                    .iter()
                    .any(|e| matches!(e, ClientEvent::AttackDeclared { .. }))
            );
        }
        Ok(())
    }
}
