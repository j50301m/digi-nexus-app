//! BT16-012 Silphymon（シルフィーモン） — digimon / red·yellow / Lv.5 / DP 8000 / play 8 / Ultimate / Free / [Beastkin].
//! Digivolve: colors red·yellow; cost 4; level 4.
//! Effect: [特殊進化] 〔ジョグレス〕赤Lv.4+黄Lv.4:コスト0 指定のデジモン2体を重ね、アクティブで進化する
//! ≪パーティション《赤Lv.4＆黄Lv.4》≫【進化時】ジョグレス進化していたなら、相手のターン終了まで、相手のデジモン1体をDP-7000。【進化時】【アタック時】DP4000以下の相手のデジモン1体を消滅させる。
//! Inherited: ≪パーティション《赤Lv.4＆黄Lv.4》≫（進化元に指定のカードが1枚ずつあるこのデジモンが自分の効果とバトル以外でバトルエリアを離れるとき、指定のカード1枚ずつをコストを支払わずに登場できる）
//! Security: (none)

use crate::cards::prelude::*;

/// The ＜Partition＞ spec-set — shared by the printed top icon and the inherited
/// keyword grant (one source of truth for both boxes).
static SPECS: [PartitionSpec; 2] = [
    PartitionSpec {
        colors: &[Color::Red],
        level: Some(4),
        name: None,
    },
    PartitionSpec {
        colors: &[Color::Yellow],
        level: Some(4),
        name: None,
    },
];

use crate::decision::prompt::catalog::bt16_012::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt16_012::DELETE_PICK;

/// `[When Digivolving]`: if DNA digivolving, 1 opponent Digimon gets −7000 DP until THEIR turn ends.
fn when_digivolving_dna_debuff(ctx: &Ctx) -> RunResult {
    if !matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -7000,
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[When Digivolving][When Attacking]`: delete 1 opponent Digimon with ≤4000 effective DP.
fn delete_le4000(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT16-012",
    name: "シルフィーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Yellow),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    properties: &[Property::Partition { specs: &SPECS }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] Delete 1 of your opponent's Digimon with 4000 DP or less.",
                "【進化時】【アタック時】DP4000以下の相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊時】消滅對方1隻DP值4000以下的數碼寶貝。",
                "【进化时】【攻击时】消灭对方1只DP不高于4000的数码宝贝。",
            ),
        },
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
                "[When Digivolving] If DNA digivolving, 1 of your opponent's Digimon gets -7000 DP until the end of their turn.",
                "【進化時】ジョグレス進化していたなら、相手のターン終了まで、相手のデジモン1体をDP-7000。",
                "【進化時】若進行合體進化，在對方回合結束前，對方1隻數碼寶貝的DP值-7000。",
                "【进化时】若进行了合步进化，则直到对方的回合结束为止，对方1只数码宝贝的DP-7000。",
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
                run: |ctx| when_digivolving_dna_debuff(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_le4000(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_le4000(ctx),
            },
        ),
    ],
    // [Inherited] ＜Partition＞ — the keyword grant onto the HOST (the same `SPECS` as the
    // printed icon), so the reaction still fires while this card is a digivolution card.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Partition { specs: &SPECS })],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static YEL4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OSM",
        name: "OppSmall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p1 [Main] effect that returns iid 1 to hand (an effect-leave by the OPPONENT → triggers
    // ＜Partition＞, since it's not by the controller's effect and not a battle).
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dna_requirement_is_two_material_and() {
        assert_eq!(CARD.dna.len(), 1);
        let req = &CARD.dna[0];
        assert_eq!(req.left.color, Some(Color::Red));
        assert_eq!(req.left.level, Some(4));
        assert_eq!(req.right.color, Some(Color::Yellow));
        assert_eq!(req.right.level, Some(4));
        assert_eq!(req.cost, 0);
    }

    // DNA digivolve (red Lv.4 + yellow Lv.4) → [When Digivolving] −7000 DP + delete ≤4000.
    #[test]
    fn dna_digivolve_debuffs_and_deletes() {
        static OPP_LARGE: CardDef = CardDef {
            number: "T-OLG",
            name: "OppLarge",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(10000),
            play_cost: CardNumber::new(10),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED4, &YEL4, &OPP_LARGE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-R4"])); // red Lv.4 source
        g.players[0].battle.push(inst(2, &["T-Y4"])); // yellow Lv.4 source
        g.players[0].hand = vec!["BT16-012".into()];
        g.players[0].deck = vec!["T-R4".into(); 3];
        g.players[1].battle.push(inst(9, &["T-OLG"])); // 10000 → 3000 survives the rule check.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.events().iter().any(|event| matches!(
                event,
                crate::ClientEvent::Deleted { cause: Cause::Effect, by: Some(source), .. }
                    if source == "BT16-012"
            )),
            "the second effect deletes the surviving 3000 DP target"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the ≤4000 opponent was deleted"
        );
    }

    // ＜Partition＞: when the DNA Silphymon would leave by the OPPONENT's effect (not a battle), you
    // may replay BOTH material cards (red Lv.4 + yellow Lv.4) from under it for free. The leave still
    // happens (no prevent), but both materials re-enter as fresh Digimon.
    #[test]
    fn partition_replays_both_materials_on_opponent_effect_leave() {
        let reg = Registry::new(vec![&CARD, &RED4, &YEL4, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — p1's effect bounces p0's Silphymon
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        // DNA Silphymon (top) with the two materials underneath (bottom = red Lv.4, then yellow Lv.4).
        g.players[0]
            .battle
            .push(inst(1, &["T-R4", "T-Y4", "BT16-012"]));
        g.players[1].battle.push(inst(20, &["T-BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut partition_gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                || e.decision().is_some_and(|d| {
                    matches!(d.kind, DecisionKind::ChooseMaterials { optional: true, .. })
                })
            {
                partition_gate_seen = true;
            }
            r = match d.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    partition_gate_seen = true;
                    e.answer_choice(Answer::Bool(true)) // replay the materials
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            partition_gate_seen,
            "the ＜Partition＞ replay gate was offered"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Silphymon still left (no prevent)"
        );
        // Both materials replayed as their own battle Digimon.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-R4".to_string()]),
            "the red Lv.4 material re-entered"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-Y4".to_string()]),
            "the yellow Lv.4 material re-entered"
        );
    }

    // ＜Partition＞ does NOT trigger when the leave is caused by YOUR OWN effect.
    #[test]
    fn partition_skipped_on_own_effect_leave() {
        // p0's own effect (a self-bounce) leaves → ＜Partition＞ must NOT offer.
        static SELF_BOUNCER: CardDef = CardDef {
            number: "T-SBNC",
            name: "SelfBouncer",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED4, &YEL4, &SELF_BOUNCER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn — p0's own effect bounces p0's Silphymon
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-R4", "T-Y4", "BT16-012"]));
        g.players[0].battle.push(inst(2, &["T-SBNC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut partition_gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                partition_gate_seen = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !partition_gate_seen,
            "＜Partition＞ must not offer on a leave by your own effect"
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-R4".to_string()]),
            "no material was replayed"
        );
    }

    // box2 [When Attacking]: attacking with Silphymon also deletes a ≤4000 opponent.
    #[test]
    fn when_attacking_deletes_le4000() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT16-012"])); // unsuspended attacker
        g.players[1].battle.push(inst(9, &["T-OSM"])); // 4000 → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the ≤4000 opponent was deleted"
        );
    }

    // box4 [Inherited]＜Partition＞: fires the same way when the DNA Silphymon is buried under another
    // card (the Inherited registration, not the Top one from box3's test).
    #[test]
    fn partition_inherited_fires_when_buried() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED4, &YEL4, &BOUNCER, &TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — p1's effect bounces p0's host
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        // Silphymon buried under a further digivolution (T-TOP): materials still sit under it.
        g.players[0]
            .battle
            .push(inst(1, &["T-R4", "T-Y4", "BT16-012", "T-TOP"]));
        g.players[1].battle.push(inst(20, &["T-BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut partition_gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                || e.decision().is_some_and(|d| {
                    matches!(d.kind, DecisionKind::ChooseMaterials { optional: true, .. })
                })
            {
                partition_gate_seen = true;
            }
            r = match d.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    partition_gate_seen = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            partition_gate_seen,
            "the ＜Partition＞ replay gate was offered while buried"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-R4".to_string()]),
            "the red Lv.4 material re-entered"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-Y4".to_string()]),
            "the yellow Lv.4 material re-entered"
        );
    }

    // §15-10 / §15-11-1: when a ＜Partition＞ slot has more than one specified card under the
    // host, WHICH one is played is the player's choice. Slot 0 is a non-qualifying filler, so the
    // second candidate is the THIRD slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_specified_card_partition_plays() {
        static PART_A1: CardDef = CardDef {
            number: "PBT16012A1",
            name: "PartmonA1",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_A2: CardDef = CardDef {
            number: "PBT16012A2",
            name: "PartmonA2",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_B: CardDef = CardDef {
            number: "PBT16012B",
            name: "Partmon2B",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static PART_FILL: CardDef = CardDef {
            number: "PBT16012F",
            name: "Partmon2F",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        // A p1 [Main] Digimon that bounces p0's iid 1 — an opponent-effect, non-battle leave.
        static PART_BOUNCER: CardDef = CardDef {
            number: "PBT16012BNC",
            name: "Partbouncermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &PART_A1,
            &PART_A2,
            &PART_B,
            &PART_FILL,
            &PART_BOUNCER,
        ]);
        let mk = |iid: crate::Iid, cards: &[&str]| {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        };
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — their effect makes the host leave
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 60;
        g.players[0].battle.push(mk(
            1,
            &[
                "PBT16012F",
                "PBT16012A1",
                "PBT16012A2",
                "PBT16012B",
                "BT16-012",
            ],
        ));
        g.players[1].battle.push(mk(20, &["PBT16012BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut offered_piles: Vec<crate::Iid> = Vec::new();
        let mut offered_positions: Vec<usize> = Vec::new();
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    options,
                    constraints,
                    min,
                    locations,
                    ..
                } if options.contains(&"PBT16012A1".to_string())
                    && options.contains(&"PBT16012A2".to_string()) =>
                {
                    candidates = options
                        .iter()
                        .filter(|card| {
                            card.as_str() == "PBT16012A1" || card.as_str() == "PBT16012A2"
                        })
                        .cloned()
                        .collect();
                    let chosen = options
                        .iter()
                        .position(|card| card == "PBT16012A2")
                        .unwrap();
                    let selected_locations: Vec<_> = options
                        .iter()
                        .enumerate()
                        .filter(|(_, card)| candidates.contains(card))
                        .filter_map(|(index, _)| locations.get(index).and_then(Option::as_ref))
                        .collect();
                    offered_piles = selected_locations
                        .iter()
                        .map(|location| location.iid)
                        .collect();
                    offered_positions = selected_locations
                        .iter()
                        .filter_map(|location| location.position)
                        .collect();
                    e.answer_choice(Answer::Indices(
                        constraints.complete_selection(&[chosen], min).unwrap(),
                    ))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["PBT16012A1".to_string(), "PBT16012A2".to_string()],
            "both cards the slot admits were offered"
        );
        assert_eq!(
            offered_piles,
            vec![1, 1],
            "every option carries the host pile, so the UI can show each one's depth"
        );
        assert_eq!(
            offered_positions,
            vec![1, 2],
            "…and its REAL slot: the non-qualifying card at slot 0 is not offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16012A2".to_string()]),
            "the specified card the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16012A1".to_string()]),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["PBT16012B".to_string()]),
            "the other slot's card was played too (＜Partition＞ is all-or-nothing)"
        );
    }

    // §16-29 all-or-nothing is decided over EVERY distinct assignment, not a greedy first match.
    // Slot 0 is red AND yellow, slot 1 is red only: taking the lowest red for the first slot
    // leaves the yellow slot empty although red→slot 1 / yellow→slot 0 fills both.
    #[test]
    fn partition_activates_when_only_a_non_greedy_assignment_fills_both_slots() {
        static DUAL_RY: CardDef = CardDef {
            number: "T-DUAL",
            name: "Dualmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red, Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DUAL_RY, &RED4, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-DUAL", "T-R4", "BT16-012"]));
        g.players[1].battle.push(inst(20, &["T-BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut gate_seen = false;
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e)
                || e.decision().is_some_and(|d| {
                    matches!(d.kind, DecisionKind::ChooseMaterials { optional: true, .. })
                })
            {
                gate_seen = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate_seen = true;
                    e.answer_choice(Answer::Bool(true))
                }
                kind @ DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            gate_seen,
            "a complete assignment exists, so ＜Partition＞ must be offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-DUAL".to_string()]),
            "the dual-colour card filled the yellow slot"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-R4".to_string()]),
            "the red-only card filled the red slot"
        );
    }
}
