//! ST22-04 Taomon（タオモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Wizard], Data.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: [On Play] [When Digivolving] Until your opponent's turn ends, 1 of their Digimon
//!           can't activate [When Digivolving] effects and gets -3000 DP.
//!         [When Attacking] [Once Per Turn] You may use 1 Option card with the [Onmyōjutsu] or
//!           [Plug-In] trait from your hand or under your Tamers without paying the cost.
//! Inherited: [End of Attack] [Once Per Turn] By trashing your top security card, 1 of your
//!           Digimon with [Sakuyamon] in its name unsuspends.
//! Security: (none)
//!
//! References: §4-22.

use crate::card_query::catalog::st22_04 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_04::OPTION_GATE;
use crate::decision::prompt::catalog::st22_04::OPTION_PICK;
use crate::decision::prompt::catalog::st22_04::TARGET_PROMPT;
use crate::decision::prompt::catalog::st22_04::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::st22_04::UNSUSPEND_PICK;

// [On Play] [When Digivolving]: one mandatory pick — the SAME opponent Digimon gets both the
// [When Digivolving] restriction and the -3000 DP, until THEIR turn ends.
fn restrict_and_debuff(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PROMPT)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon → skip
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: target.clone(),
            restriction: Restriction::WhenDigivolvingEffects,
            duration: dur.clone(),
        },
        Op::ModifyDp {
            iid: target,
            delta: -3000,
            duration: dur,
        },
    ]))
}

// [When Attacking] [Once Per Turn]: declining (or no candidate) returns Nothing, so the
// §15-14-1 OPT is only spent on an actual use.
fn when_attacking_free_option(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    gated_free_option_use(
        ctx,
        FreeOptionSources::HandOrUnderTamer,
        &mut ops,
        |d| {
            onmyojutsu_or_plug_in(
                &d,
                &crate::card_query::catalog::st22_04::TRAIT_EXACT_1,
                &crate::card_query::catalog::st22_04::TRAIT_EXACT_2,
            )
        },
        &OPTION_GATE,
        &OPTION_PICK,
    )?;
    if ops.is_empty() {
        Ok(Outcome::Nothing)
    } else {
        Ok(Outcome::Sequence(ops))
    }
}

// Inherited [End of Attack] [Once Per Turn]: by trashing the own top security card, unsuspend
// 1 of your [Sakuyamon]-named Digimon (the just-suspended attacker itself usually qualifies).
const END_OF_ATTACK_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.security_len(ctx.controller) == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let saku = Filter::your_digimon().matches_name(&query::NAME_CONTAINS_SAKUYAMON);

            let Some(target) = ctx.pick_digimon_prompt(saku, false, &UNSUSPEND_PICK)? else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: target }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST22-04",
    name: "タオモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::WIZARD],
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
                "[On Play] [When Digivolving] Until your opponent's turn ends, 1 of their Digimon can't activate [When Digivolving] effects and gets -3000 DP.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体の【進化時】効果は発揮せず、DP-3000。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝不會發揮【進化時】效果、DP值-3000。",
                "【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝不发动【进化时】效果，且其DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may use 1 Option card with the [Onmyōjutsu] or [Plug-In] trait from your hand or under your Tamers without paying the cost.",
                "【アタック時】[ターンに1回]自分の手札かテイマーの下から、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚をコストを支払わずに使用できる。",
                "【攻擊時】［每回合1次］從我方手牌中或馴獸師下面，1張擁有「陰陽術」/「外掛程式」特徵的行動卡不需耗費消耗值即可使用。",
                "【攻击时】[每回合1次]可以从我方手牌中或驯兽师的下方，不支付费用使用1张拥有“阴阳术”/“插件”特征的选项卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] By trashing your top security card, 1 of your Digimon with [Sakuyamon] in its name unsuspends.",
                "【アタック終了時】[ターンに1回]自分のセキュリティを上から1枚破棄することで、名称に「サクヤモン」を含む自分のデジモン1体をアクティブにする。",
                "【攻擊結束時】［每回合1次］從我方安全區最上面廢除1張卡片，並將我方1隻名稱包含「沙古牙獸」的數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]可丢弃我方安防区最上方的1张卡牌，并将我方1只名称中包含“咲耶兽”的数码宝贝转换为活跃状态。",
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
                run: |ctx| restrict_and_debuff(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| restrict_and_debuff(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_free_option(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_ATTACK_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The restricted target's NEXT form: blue Lv.5 with a [When Digivolving] draw-2 canary.
    static UP5: CardDef = CardDef {
        number: "T-UP5",
        name: "Upmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 2,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static VICTIM: CardDef = CardDef {
        number: "T-VIC",
        name: "Victmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A yellow [Plug-In] Option — the free-use candidate; [Main] draw 1 is the on-use canary.
    static OPT_PLUG: CardDef = CardDef {
        number: "T-PLUG",
        name: "Plug Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::PLUG_IN],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A yellow Option WITHOUT the trait — must be filtered out of the candidates.
    static OPT_PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plain Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static TAMER_Y: CardDef = CardDef {
        number: "T-TMY",
        name: "Yellow Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Sakuyamon]-named top so Taomon's inherited box is live AND the name filter matches.
    static SAKU_TOP: CardDef = CardDef {
        number: "T-SAKU",
        name: "Test サクヤモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TGT: CardDef = CardDef {
        number: "T-TGT",
        name: "Targmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &UP5, &VICTIM, &OPT_PLUG, &OPT_PLAIN, &TAMER_Y, &SAKU_TOP, &TGT, &FILLER,
        ])
    }

    fn drive_to_idle(e: &mut Engine<'_>, mut r: StepResult) {
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
    }

    // [On Play]: the picked opponent Digimon gets BOTH the WhenDigivolvingEffects restriction
    // and -3000 DP, each until THEIR turn ends (UntilNextTurn when fired on your own turn);
    // next turn, digivolving the restricted Digimon keeps its [When Digivolving] canary silent
    // (N7 cross-mechanism) while an UNRESTRICTED sibling still fires it (positive control).
    #[test]
    fn on_play_restricts_and_debuffs_then_silences_when_digivolving() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50; // keep the played Taomon's iid clear of the hand-built 2/3
        g.players[0].hand = vec!["ST22-04".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(stack_of(2, &["T-VIC"]));
        g.players[1].battle.push(stack_of(3, &["T-VIC"])); // the unrestricted control
        g.players[1].hand = vec!["T-UP5".into(), "T-UP5".into()];
        g.players[1].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3, "play cost 7 paid (10 → 3)");
        let mods = crate::collect_modifiers(c, &reg, 2);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "the picked Digimon can't activate [When Digivolving] effects"
        );
        assert_eq!(crate::effective_dp(c, &reg, 2), 4000, "7000 - 3000");
        let vic = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert!(
            vic.buffs()
                .iter()
                .all(|b| matches!(b.duration, crate::DurationData::UntilNextTurn)),
            "fired on your turn → both halves last until the OPPONENT's turn ends"
        );
        // Cross to the opponent's Main: §6-1-4 — the turn only ends when memory crosses to
        // the other side, so Pass (not AdvancePhase) is what hands the turn over.
        let r = e.act(Action::Pass);
        drive_to_idle(&mut e, r);
        assert_eq!(e.committed().turn, 1, "the turn passed to the opponent");
        assert_eq!(e.committed().phase, Phase::Main);
        // p1 deck: 5 − 1 (draw phase) = 4. Digivolve the RESTRICTED Digimon → only the
        // §8-1-3 draw; the canary's draw-2 must stay silent.
        let r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 2,
        });
        drive_to_idle(&mut e, r);
        assert_eq!(
            e.committed().players[1].deck.len(),
            3,
            "restricted: §8-1-3 draw only, no canary (4 − 1)"
        );
        // Positive control: the unrestricted sibling fires the canary (−1 −2).
        let r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 3,
        });
        drive_to_idle(&mut e, r);
        assert_eq!(
            e.committed().players[1].deck.len(),
            0,
            "unrestricted: §8-1-3 draw + the draw-2 canary (3 − 3)"
        );
    }

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // effect[1] [When Digivolving]: same restrict-and-debuff body, driven by a real digivolve.
    #[test]
    fn when_digivolving_restricts_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &SRC4, &VICTIM, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-S4"])); // Lv.4 yellow digivolve source
        g.players[0].hand = vec!["ST22-04".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(stack_of(2, &["T-VIC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 2);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::WhenDigivolvingEffects)),
            "can't activate [When Digivolving] effects via [When Digivolving]"
        );
        assert_eq!(crate::effective_dp(c, &reg, 2), 4000, "7000 - 3000");
    }

    // [When Attacking][OPT] from the HAND: only the [Plug-In]/[Onmyōjutsu] Option is offered
    // (the trait-less one is filtered out), the use pays nothing, and the §9-1-5 trash + the
    // option's own [Main] still apply.
    #[test]
    fn when_attacking_uses_free_option_from_hand() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["ST22-04"]));
        g.players[0].hand = vec!["T-PLAIN".into(), "T-PLUG".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut tgt = stack_of(2, &["T-TGT"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().expect("gate").prompt.processing_label.as_ref(),
            Some(OPTION_GATE.text()),
            "the labeled yes/no gate comes first"
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-PLUG".to_string()],
                    "the trait-less Option is not a candidate"
                );
            }
            other => panic!("unexpected decision {other:?}"),
        }
        let r = e.answer_choice(Answer::Indices(vec![0]));
        drive_to_idle(&mut e, r);
        let c = e.committed();
        assert_eq!(c.memory, 3, "used without paying the cost");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLUG"),
            "§9-1-5: the used Option is trashed"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-PLAIN".to_string(), "T-FILL".to_string()],
            "T-PLUG left the hand; its [Main] drew 1"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the 7000-vs-3000 battle deleted the target"
        );
    }

    // [When Attacking][OPT] from UNDER A TAMER: the stored Option is consumed (the Tamer top
    // stays), again for free.
    #[test]
    fn when_attacking_uses_free_option_from_under_tamer() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["ST22-04"]));
        g.players[0].battle.push(stack_of(3, &["T-PLUG", "T-TMY"])); // stored below the Tamer
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut tgt = stack_of(2, &["T-TGT"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision
        );

        let r = e.answer_choice(Answer::Indices(vec![0]));
        drive_to_idle(&mut e, r);
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-TMY".to_string()],
            "the Tamer top stays"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLUG"),
            "the stored Option was used and trashed"
        );
        assert_eq!(c.memory, 3, "free use");
        assert_eq!(c.players[0].hand.len(), 1, "the option's [Main] drew 1");
    }

    // Inherited [End of Attack]: trash the own top security card → the [Sakuyamon]-named
    // attacker (suspended by its own attack) unsuspends.
    #[test]
    fn inherited_end_of_attack_unsuspends_sakuyamon_by_trashing_security() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST22-04", "T-SAKU"]));
        g.players[0].security = vec!["T-FILL".into()];
        let mut tgt = stack_of(2, &["T-TGT"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().expect("gate").prompt.label.as_ref(),
            Some(UNSUSPEND_GATE.text())
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        let r = e.answer_choice(Answer::Iids(vec![1]));
        drive_to_idle(&mut e, r);
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the cost: top security trashed"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-FILL"));
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(!atk.suspended, "the [Sakuyamon]-named attacker unsuspended");
    }

    // The inherited box is [Once Per Turn]: after the paid unsuspend, a SECOND attack the same
    // turn must not offer the gate again — the attacker stays suspended, the security stays.
    #[test]
    fn inherited_opt_does_not_refire_on_a_second_attack() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST22-04", "T-SAKU"]));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        for iid in [2, 3] {
            let mut tgt = stack_of(iid, &["T-TGT"]);
            tgt.suspended = true;
            g.players[1].battle.push(tgt);
        }
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        // First attack: pay the cost, unsuspend self.
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![1])),
            };
        }
        assert_eq!(e.committed().players[0].security.len(), 1);
        // Second attack: the OPT is spent — no decision at all.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(3),
            }),
            StepResult::Idle,
            "no gate on the second attack"
        );
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "no second security trash");
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(atk.suspended, "stays suspended — the OPT was already used");
    }

    // §15-7-2 fail-closed: with NO security card the by-cost is unpayable — the gate is never
    // offered and the attacker stays suspended.
    #[test]
    fn inherited_skips_entirely_when_security_is_empty() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST22-04", "T-SAKU"]));
        let mut tgt = stack_of(2, &["T-TGT"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle,
            "cost unpayable → no gate"
        );
        let c = e.committed();
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(atk.suspended);
    }

    // §15-7-5 (ruling 99): with a security card to trash the gate is offered even when no
    // [Sakuyamon]-named Digimon is suspended. Opting in really trashes the security top, the
    // unsuspend half finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_inherited_gate_is_offered_with_no_suspended_sakuyamon() {
        // A carrier whose name does NOT contain [Sakuyamon] — it suspends by attacking, but is
        // never an unsuspend candidate.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["ST22-04", "T-UP5"]));
        g.players[0].security = vec!["T-FILL".into()];
        let mut tgt = stack_of(2, &["T-TGT"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&UNSUSPEND_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&UNSUSPEND_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the cost really was paid — the security top was trashed"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
    #[test]
    fn free_use_keeps_hand_and_exact_tamer_sources_in_one_pick() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].hand = vec!["ST22-08".into()];
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["ST22-04".into()]));
        for iid in [2, 3] {
            g.players[0]
                .battle
                .push(Instance::new(iid, vec!["ST22-08".into(), "ST22-07".into()]));
        }
        g.players[1].security = vec!["ST1-03".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // Both Rika effects and Taomon trigger; choose Taomon explicitly.
        if let DecisionKind::ChoosePendingEffect { options } =
            e.decision().unwrap().kind.selection_kind()
        {
            let pos = options.iter().position(|o| o.card == "ST22-04").unwrap();
            e.answer_choice(Answer::Number(pos as i32));
        }
        if matches!(
            e.decision().unwrap().kind,
            DecisionKind::YesNo | DecisionKind::Confirm
        ) {
            e.answer_choice(Answer::Bool(true));
        }
        match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseCards {
                options,
                zones,
                locations,
                ..
            } => {
                assert_eq!(options, &["ST22-08", "ST22-08", "ST22-08"]);
                assert_eq!(zones[0], CardZone::Hand);
                assert_eq!(
                    locations,
                    &vec![
                        None,
                        Some(crate::PickLocationData {
                            iid: 2,
                            position: Some(0)
                        }),
                        Some(crate::PickLocationData {
                            iid: 3,
                            position: Some(0)
                        })
                    ]
                );
            }
            other => panic!("unexpected decision: {other:?}"),
        }
        let mut r = e.answer_choice(Answer::Indices(vec![2]));
        for _ in 0..15 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    let n = options.len();
                    e.answer_choice(Answer::Number(n as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    let iid = options[0];
                    e.answer_choice(Answer::Iids(vec![iid]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().players[0].hand, vec!["ST22-08"]);
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack()
                .len(),
            2
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .stack(),
            vec!["ST22-07"]
        );
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    fn selection_b_pick(chosen: Option<crate::Iid>) -> Answer {
        Answer::Iids(chosen.into_iter().collect())
    }

    #[test]
    fn selection_b_security_payment_keeps_active_sakuyamon_and_actual_opt() {
        // Explicit repeatable unsuspend driver permits a second legal attack by the same inherited host.
        static DRIVER: CardDef = CardDef {
            number: "T-SELECTION-SAKU-DRIVER",
            name: "Saku Driver",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Unsuspend {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let saku = &crate::cards::card_bt5_044::CARD;
        let plain = &crate::cards::card_st1_03::CARD;
        assert_eq!(
            (saku.name, saku.card_type, saku.dp),
            ("サクヤモン", CardType::Digimon, CardNumber::new(11000))
        );
        let registry = Registry::new(vec![&CARD, saku, plain, &DRIVER]);
        for chosen in [Some(2), Some(3), None] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[CARD.number, saku.number], false),
                selection_b_instance(2, &[saku.number], false),
                selection_b_instance(3, &[saku.number], true),
                selection_b_instance(4, &[plain.number], true),
                selection_b_instance(5, &[DRIVER.number], false),
            ];
            game.players[0].security = vec![SecCard::down(plain.number.into()); 2];
            game.players[1].security = vec![SecCard::down(plain.number.into()); 4];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        Answer::Bool(chosen.is_some())
                    } else if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        saw = true;
                        selection_b_options(d, &[1, 2, 3]);
                        selection_b_pick(chosen)
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert_eq!(saw, chosen.is_some());
            assert_eq!(
                engine.game().players[0].security.len(),
                if chosen.is_some() { 1 } else { 2 }
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != Some(3)))
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 4 && i.suspended)
            );
            selection_b_drive(
                &mut engine,
                &registry,
                Action::ActivateMain { iid: 5 },
                |d, _| selection_b_default(d),
            );
            let mut second = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        second = true;
                        Answer::Bool(true)
                    } else if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        second = true;
                        Answer::Iids(vec![1])
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert_eq!(second, chosen.is_none());
        }
        let mut game = selection_b_game();
        game.players[0].battle = vec![selection_b_instance(1, &[CARD.number, saku.number], false)];
        game.players[1].security = vec![SecCard::down(plain.number.into()); 2];
        let mut engine = Engine::new(game, &registry);
        let mut offered = false;
        selection_b_drive(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            |d, _| {
                offered |= d.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text())
                    || d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text());
                selection_b_default(d)
            },
        );
        assert!(!offered, "empty security cannot pay the printed cost");
    }
}
