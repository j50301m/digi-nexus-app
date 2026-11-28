//! AD1-008 Gallantmon（デュークモン） — digimon / red / Lv.6 / DP 12000 / play 12 / Mega / Virus / [Holy Warrior]·[Royal Knight]·[Hero].
//! Digivolve: colors red; cost 4; level 5.
//! Effect: [特殊進化] 〔進化〕名称に「メガログラウモン」を含むLv.5/特徴に「ヒーロー」を持つLv.5:コスト3
//! ≪速攻≫≪突進≫≪貫通≫【進化時】DP合計10000まで、相手のデジモンを消滅させる。その後、このデジモンでアタックできる。【進化時】【アタック時】[ターンに1回]最もDPの低い相手のデジモン1体を消滅させる。【自分のターン】進化元に「松田啓人」があるこのデジモンは相手の効果を受けず、DP+5000。
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::ad1_008 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_008::LOWEST_PICK;
use crate::decision::prompt::catalog::ad1_008::MASS_DELETE_PICK;

/// box1 `[When Digivolving]`: delete up to 10000 total effective DP worth of opponent Digimon,
/// then this Digimon may attack (unrestricted optional attack — decline allowed).
fn when_digivolving_mass_delete_then_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let targets = ctx.pick_digimons_sum_capped_prompt(
        Filter::opponent_digimon(),
        CardNumber::new(10000_i32).plus(ctx.dp_deletion_cap_bonus()),
        &MASS_DELETE_PICK,
    )?;
    let mut ops: Vec<Op> = Simultaneous::Delete { targets }.into_ops();
    // "Then, this Digimon may attack." — independent of the delete (offered even on an empty pick).
    ops.push(Op::OptionalDigimonAttack {
        attacker: me,
        scope: OptionalAttackScope::Any,
        end_of_turn: false,
    });
    Ok(Outcome::Sequence(ops))
}

/// box2 `[When Digivolving][When Attacking][Once Per Turn]`: delete 1 of the opponent's lowest
/// EFFECTIVE-DP Digimon (forced when unique, labeled pick among ties).
fn delete_lowest(ctx: &Ctx) -> RunResult {
    delete_one_lowest_opponent(
        ctx,
        // Ruling 57 invariant A (§2-5-3 / Q6480 / Q6267): a DP-LESS Digimon has no DP, so it
        // neither sets nor ties the extreme — `NoDP` is not `DP(0)`.
        |ctx, i| ctx.dp(&i),
        &LOWEST_PICK,
    )
}

/// box3 `[Your Turn]`: while a card named [Takato Matsuki] sits among this Digimon's digivolution
/// cards, it isn't affected by the opponent's effects and gets +5000 DP.
fn immune_and_dp_with_takato_under_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance().is_some_and(|inst| {
        inst.under_cards(pctx.registry)
            .any(|(_, d)| query::PRINTED_1.matches(&d))
    })
}

pub static CARD: CardDef = CardDef {
    number: "AD1-008",
    name: "デュークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[WarGrowlmon] in name: Cost 3.
        DigivolveReq {
            name: Some("メガログラウモン"),
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Hero] trait: Cost 3.
        DigivolveReq {
            traits: &["ヒーロー"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::HERO,
    ],
    properties: &[Property::Rush, Property::Raid, Property::Piercing],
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
                "[When Digivolving] Delete up to 10000 DP total worth of your opponent's Digimon. Then, this Digimon may attack.",
                "【進化時】DP合計10000まで、相手のデジモンを消滅させる。その後、このデジモンでアタックできる。",
                "【進化時】消滅對方合計DP值10000以內的數碼寶貝。之後，可使用此數碼寶貝進行攻擊。",
                "【进化时】消灭对方DP合计最高为10000的数码宝贝。此后，可以用此数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Delete 1 of your opponent's lowest DP Digimon.",
                "【進化時】【アタック時】[ターンに1回]最もDPの低い相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊時】［每回合1次］消滅對方1隻DP值最低的數碼寶貝。",
                "【进化时】【攻击时】[每回合1次]消灭对方1只DP最低的数码宝贝。",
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
                run: |ctx| when_digivolving_mass_delete_then_attack(ctx),
            },
        ),
        // [When Digivolving] [When Attacking] [Once Per Turn] — ONE registration = one OPT key.
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| delete_lowest(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: immune_and_dp_with_takato_under_condition,
            grants: &[
                Modifier::Immune(Immunity::OpponentAllEffects),
                Modifier::Dp(5000),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WARG: CardDef = CardDef {
        number: "T-WARG",
        name: "メガログラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // blue on purpose: only the name-SDC line can match
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TAKATO: CardDef = CardDef {
        number: "T-TAK",
        name: "松田啓人",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static O4: CardDef = CardDef {
        number: "T-O4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static O6: CardDef = CardDef {
        number: "T-O6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static O7: CardDef = CardDef {
        number: "T-O7",
        name: "Sevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static O9: CardDef = CardDef {
        number: "T-O9",
        name: "Ninemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static CHAFF: CardDef = CardDef {
        number: "T-CHAFF",
        name: "Chaffmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A 9000 DP observer whose "[when my opponent attacks] delete iid 1" models an opponent effect
    // resolving during YOUR turn (the only window where the [Your Turn] immunity can matter).
    static OBS: CardDef = CardDef {
        number: "T-OBS",
        name: "ウォッチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        effects: &[Effect::new(
            When::WhenOpponentAttacks,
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

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &WARG, &TAKATO, &O4, &O6, &O7, &O9, &CHAFF, &OBS, &FILLER,
        ])
    }

    // box1: digivolve (the blue WarGrowlmon proves the name-SDC line: cost 3), sum-capped delete of
    // 4000+6000 (=10000), then the optional attack is offered and taken (the player). box2 fires
    // ONCE on the nested [When Attacking] and its own pending [When Digivolving] activation is then
    // OPT-capped — the 9000 DP Digimon must survive.
    #[test]
    fn when_digivolving_mass_delete_then_optional_attack_shares_opt_key() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-WARG"]));
        g.players[0].hand = vec!["AD1-008".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(20, &["T-O4"]));
        g.players[1].battle.push(inst(21, &["T-O6"]));
        g.players[1].battle.push(inst(22, &["T-O7"]));
        g.players[1].battle.push(inst(23, &["T-O9"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut attack_offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimonSumCapped { .. } => {
                    e.answer_choice(Answer::Iids(vec![20, 21]))
                }
                DecisionKind::ChooseMode { .. } => {
                    attack_offered = true;
                    e.answer_choice(Answer::Number(1)) // slot 0 = decline; slot 1 = the player
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - 3,
            "the blue source digivolved via the name-SDC line (cost 3)"
        );
        assert!(
            attack_offered,
            "\"Then, this Digimon may attack.\" was offered"
        );
        for gone in [20, 21, 22] {
            assert!(
                !c.players[1].battle.iter().any(|i| i.iid == gone),
                "iid {gone} deleted (box1 sum-capped pair + box2 lowest)"
            );
        }
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 23),
            "box2 is [Once Per Turn] across BOTH timings — having fired on [When Attacking], its \
             pending [When Digivolving] activation must not delete the 9000"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the granted attack hit security"
        );
    }

    // The 10000 cap rejects an over-cap subset: 6000+7000 (=13000) is refused and the same
    // sum-capped decision is raised again.
    #[test]
    fn mass_delete_rejects_over_cap_subset() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-WARG"]));
        g.players[0].hand = vec!["AD1-008".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(21, &["T-O6"]));
        g.players[1].battle.push(inst(22, &["T-O7"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(
            e.answer_choice(Answer::Number(2)),
            StepResult::AwaitDecision
        );
        let kind = e.decision().expect("d").kind.selection_kind().clone();
        let DecisionKind::ChooseDigimonSumCapped { dp_cap, .. } = kind else {
            panic!("expected the sum-capped delete pick, got {kind:?}");
        };
        assert_eq!(dp_cap, 10000);
        let r2 = e.answer_choice(Answer::Iids(vec![21, 22])); // 6000+7000 = 13000 > 10000
        assert_eq!(
            r2,
            StepResult::AwaitDecision,
            "an over-cap subset is rejected"
        );
        assert!(
            matches!(
                e.decision().map(|d| &d.kind),
                Some(DecisionKind::ChooseDigimonSumCapped { .. })
            ),
            "the same sum-capped pick is asked again"
        );
    }

    // box2 on a plain attack: declaring an attack deletes the opponent's lowest DP Digimon (the
    // unsuspended 1000 — forced, no pick) before the battle deletes the suspended 9000 target;
    // the printed ＜Piercing＞ then carries the won battle through to a security check.
    #[test]
    fn when_attacking_deletes_lowest_dp_opponent() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["AD1-008"]));
        g.players[1].battle.push(inst(20, &["T-CHAFF"])); // 1000, unsuspended — the lowest
        let mut target = inst(21, &["T-O9"]); // 9000, suspended — the attack target
        target.suspended = true;
        g.players[1].battle.push(target);
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(21),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = if matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChoosePendingEffect { .. }
            ) {
                e.answer_choice(Answer::Number(0))
            } else {
                e.answer_choice(Answer::Iids(vec![20]))
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "box2 deleted the lowest DP Digimon on [When Attacking]"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "the battle then deleted the 9000 target (12000 wins)"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker survived"
        );
        assert!(
            c.players[1].security.is_empty(),
            "＜Piercing＞ performed the security check after the won battle"
        );
    }

    // box3 modifier-level: [Your Turn] + [Takato Matsuki] under ⇒ +5000 DP and the opponent-effect
    // immunity; no Takato ⇒ neither; opponent's turn ⇒ neither even with the Takato.
    #[test]
    fn your_turn_takato_under_grants_dp_and_immunity() {
        let reg = reg();
        // With the Takato under, on your turn.
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-TAK", "AD1-008"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 17000);
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentAllEffects))
        );
        // Without the Takato.
        let mut g2 = base();
        g2.players[0].battle.push(inst(1, &["AD1-008"]));
        assert_eq!(crate::effective_dp(&g2, &reg, 1), 12000);
        assert!(
            !crate::collect_modifiers(&g2, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentAllEffects))
        );
        // With the Takato, but on the opponent's turn — [Your Turn] is off.
        let mut g3 = base();
        g3.turn = 1;
        g3.memory = -3;
        g3.players[0].battle.push(inst(1, &["T-TAK", "AD1-008"]));
        assert_eq!(crate::effective_dp(&g3, &reg, 1), 12000);
        assert!(
            !crate::collect_modifiers(&g3, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentAllEffects))
        );
    }

    // box3 engine-level: an opponent effect resolving during YOUR turn (their observer fires on
    // your attack) tries to delete this Digimon — with the Takato under it is NOT affected and the
    // attack carries through to security.
    #[test]
    fn opponent_effect_does_not_affect_with_takato_under() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-TAK", "AD1-008"]));
        g.players[1].battle.push(inst(20, &["T-OBS"])); // 9000 — deletes iid 1 on your attack
        g.players[1].battle.push(inst(21, &["T-CHAFF"])); // 1000 — eaten by box2, keeping OBS alive
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // The only surfaced pick is the attacker's own optional <Raid> retarget
            // (min 0) -- decline it so the attack stays on the player; every other
            // decision in this scenario is a single-candidate auto-take.
            r = if matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChoosePendingEffect { .. }
            ) {
                e.answer_choice(Answer::Number(0))
            } else {
                e.answer_choice(Answer::Iids(vec![]))
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the opponent's deletion effect did not affect the Takato-carrying Gallantmon"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "box2 ate the chaff"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the observer survived"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the attack carried through to security"
        );
    }

    // The control half: WITHOUT the Takato under, the same opponent effect deletes it and the
    // attack fizzles (security untouched) — reverting box3 makes the test above fail, this one pass.
    #[test]
    fn opponent_effect_deletes_without_takato_under() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["AD1-008"]));
        g.players[1].battle.push(inst(20, &["T-OBS"]));
        g.players[1].battle.push(inst(21, &["T-CHAFF"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = if matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChoosePendingEffect { .. }
            ) {
                e.answer_choice(Answer::Number(0))
            } else if e.decision().unwrap().prompt.label.as_ref()
                == Some(crate::decision::prompt::catalog::engine_sim_attack::RAID_RETARGET.text())
            {
                e.answer_choice(Answer::Iids(vec![]))
            } else {
                e.answer_choice(Answer::Iids(vec![21]))
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "without the Takato the opponent's effect deletes the attacker"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the attack fizzled before security"
        );
    }

    #[test]
    fn digivolve_lines_encode_base_and_sdc() {
        assert_eq!(CARD.digivolve.len(), 3);
        let base = &CARD.digivolve[0];
        assert!(base.colors == [Color::Red] && base.level == Some(5) && base.cost == 4);
        let by_name = &CARD.digivolve[1];
        assert_eq!(by_name.name, Some("メガログラウモン"));
        assert!(by_name.level == Some(5) && by_name.cost == 3 && by_name.colors.is_empty());
        let by_trait = &CARD.digivolve[2];
        assert_eq!(by_trait.traits, ["ヒーロー"]);
        assert!(by_trait.level == Some(5) && by_trait.cost == 3 && by_trait.colors.is_empty());
    }
}
