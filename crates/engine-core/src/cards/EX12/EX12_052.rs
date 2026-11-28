//! EX12-052 Diarbbitmon.
//! digimon; green, black; play cost D; level 6; DP 12000.
//! Traits: Beast Knight, NSp.
//! Form: Mega. Attribute: Vaccine.
//! Digivolve:
//! green/black Lv.5: Cost 4.
//! DUAL: green; use cost 5.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Angoramon] in text or w/[NSp] trait: Cost 3
//! ＜Piercing＞ ＜Vortex＞[When Digivolving] Your opponent's Digimon effects don't affect 1 of your Digimon until their turn ends.[When Digivolving] [When Attacking] [Counter] [Once Per Turn] 1 of your Digimon may get +3000 DP until your opponent's turn ends and battle 1 of their Digimon.
//! [DUAL Effect] ＜Use Req. ([NSp] trait)＞ (Specified cards let you ignore color requirements.)[Main] 1 of your Digimon may unsuspend. Then, suspend 2 of your opponent's Digimon. 2 of their Digimon or Tamers can't unsuspend until their turn ends.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into this card without paying the cost.)
//! Inherited:
//! None.
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_052::BATTLE_PICK;
use crate::decision::prompt::catalog::ex12_052::BUFF_GATE;
use crate::decision::prompt::catalog::ex12_052::BUFF_PICK;
use crate::decision::prompt::catalog::ex12_052::IMMUNITY_PICK;
use crate::decision::prompt::catalog::ex12_052::LOCK_PICK;
use crate::decision::prompt::catalog::ex12_052::SUSPEND_PICK;
use crate::decision::prompt::catalog::ex12_052::UNSUSPEND_PICK;

fn nsp_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex12_052::TRAIT_EXACT_1.matches(&d)
}
fn use_requirement(card: &FieldCard<'_>) -> bool {
    nsp_trait(card)
}

/// box1 `[When Digivolving]`: opponent Digimon effects don't affect 1 of your Digimon until
/// their turn ends (mandatory pick).
fn grant_immunity(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &IMMUNITY_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![target],
        immunity: Immunity::OpponentDigimonEffects,
        duration: until_their_turn_end(ctx),
    }]))
}

/// box2 (`[When Digivolving][When Attacking][Counter][OPT]`, one shared key): 1 of yours may get
/// +3000 DP until the opponent's turn ends and battle 1 of their Digimon (Q6836: mandatory once
/// the buff is taken; no opponent Digimon ⇒ the buff stands alone).
fn buff_then_battle(ctx: &ActivationCtx) -> RunResult {
    if ctx.all_digimons(Filter::your_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&BUFF_GATE, |ctx| {
        let Some(attacker) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::ModifyDp {
                iid: attacker.clone(),
                delta: 3000,
                duration: until_their_turn_end(ctx),
            }],
            move |ctx, _| {
                Ok(
                    match ctx.pick_digimon_prompt(
                        Filter::opponent_digimon(),
                        false,
                        &BATTLE_PICK,
                    )? {
                        Some(target) => Outcome::Sequence(vec![Op::BattleByEffect {
                            attacker,
                            target,
                            comparison: BattleComparison::Rules,
                        }]),
                        None => Outcome::Nothing,
                    },
                )
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// DUAL `[Main]`: 1 of yours may unsuspend; then suspend 2 of theirs; then 2 of their
/// Digimon-or-Tamers can't unsuspend until their turn ends (Q6849: pools are independent).
fn dual_main(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // §1-3-3: an already-active Digimon remains a legal choice.
    let suspended_yours: Vec<Iid> = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .map(|i| i.iid())
        .collect();
    if !suspended_yours.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(suspended_yours, 0, 1, &UNSUSPEND_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Unsuspend { iid });
    }
    // "Then, suspend 2 of your opponent's Digimon." — mandatory, as many as available (≤2).
    let opp = 1 - ctx.controller;
    let unsuspended_theirs: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .map(|i| i.iid())
        .collect();
    let n = unsuspended_theirs.len().min(2) as u8;
    if n > 0 {
        let batch_targets = ctx.pick_from_iids_prompt(unsuspended_theirs, n, n, &SUSPEND_PICK)?;
        ops.extend(
            Simultaneous::Suspend {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    // "2 of their Digimon or Tamers can't unsuspend …" — an independent card-type-OR pool.
    let lockable: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    let m = lockable.len().min(2) as u8;
    if m > 0 {
        {
            let batch_targets = ctx.pick_from_iids_prompt(lockable, m, m, &LOCK_PICK)?;
            ops.extend(
                Simultaneous::Restrict {
                    targets: batch_targets.clone(),
                    restriction: Restriction::Unsuspend,
                    duration: until_their_turn_end(ctx),
                }
                .into_ops(),
            );
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX12-052",
    name: "ディルビットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    traits: &[crate::TypeTrait::BEAST_KNIGHT, crate::TypeTrait::NSP],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[NSp] trait: Cost 3 (the trait half).
        DigivolveReq {
            traits: &["NSp"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Angoramon] in text: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            in_text: Some(TextToken::Angoramon),
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[
        Property::Piercing,
        Property::Vortex,
        Property::ArtsDigivolve,
    ],
    dual: Some(DualSide {
        name: "トラスゲイン",
        colors: &[Color::Green],
        use_cost: CardNumber::new(5),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dual_main(ctx),
        })],
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Counter] [Once Per Turn]",
                "【進化時】【アタック時】【カウンター】[ターン1回]",
                "【進化時】【攻擊時】【反擊】［每回合1次］",
                "【进化时】【攻击时】【反击】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Counter] [Once Per Turn] 1 of your Digimon may get +3000 DP until your opponent's turn ends and battle 1 of their Digimon.",
                "【進化時】【アタック時】【カウンター】[ターン1回]相手のターン終了まで、自分のデジモン1体をDP+3000し、そのデジモンと相手のデジモン1体でバトルできる。",
                "【進化時】【攻擊時】【反擊】［每回合1次］在對方回合結束前，我方1隻數碼寶貝的DP值+3000、該數碼寶貝可以與對方1隻數碼寶貝對戰。",
                "【进化时】【攻击时】【反击】[每回合1次]直到对方的回合结束为止，我方的1只数码宝贝可以DP+3000，并用该数码宝贝和对方的1只数码宝贝进行战斗。\n选项：胜利斩击\n《使用条件《特征“NSp”》》（我方存在指定的卡牌也可以无视颜色条件）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-5",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your Digimon may unsuspend. Then, suspend 2 of your opponent's Digimon. 2 of their Digimon or Tamers can't unsuspend until their turn ends.",
                "【メイン】自分のデジモン1体をアクティブにできる。その後、相手のデジモン2体をレストさせる。相手のターン終了まで、相手のデジモン/テイマー2体はアクティブにならない。",
                "【主要】我方1隻數碼寶貝可置為活動狀態。之後，使對方2隻數碼寶貝休息。在對方回合結束前，對方2隻數碼寶貝/馴獸師無法為活動狀態。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除。）",
                "【主要】可以将我方的1只数码宝贝转换为活跃状态。此后，将对方的2只数码宝贝转换为休息状态。直到对方的回合结束为止，对方的2只数码宝贝/驯兽师无法转换为活跃状态。",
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
                "[When Digivolving] Your opponent's Digimon effects don't affect 1 of your Digimon until their turn ends.",
                "【進化時】相手のターン終了まで、自分のデジモン1体は相手のデジモンの効果を受けない。",
                "【進化時】在對方回合結束前，我方1隻數碼寶貝不受對方數碼寶貝的效果影響。",
                "【进化时】直到对方的回合结束为止，我方1只数码宝贝不受到对方数码宝贝的效果影响。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| buff_then_battle(ctx),
        };
        &[
            Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| grant_immunity(ctx),
                },
            ),
            BOX_0.at(When::WhenDigivolvingOrAttacking),
            // The [Counter] timing of the same printed box (an ACTIVATION — can't ride the union).
            BOX_0.at(When::Counter),
        ]
    },
    use_requirement: Some(use_requirement),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    // A RED Lv.5 [NSp] — only the SDC trait line matches (no colour-line ambiguity).
    static NSP5: CardDef = CardDef {
        number: "T-NSP552",
        name: "T-NSP552",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    // A green Lv.3 — a §4-22 colour source for the DUAL use that can never Arts-Digivolve
    // (Lv.3 fails every Lv.5 line, keeping the use test pause-free).
    static GRN3: CardDef = CardDef {
        number: "T-GRN352",
        name: "T-GRN352",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLK52: CardDef = CardDef {
        number: "T-BLK52",
        name: "T-BLK52",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL52",
        name: "T-SMALL52",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-TAMER52",
        name: "T-TAMER52",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &NSP5, &GRN3, &SMALL, &OPP_TAMER, &BLK52])
    }

    // box1 (immunity) + box2 (+3000 then a mandatory BattleByEffect) both fire on digivolving;
    // the effect-battle win deletes the smaller opponent (Q6836/Q6843).
    #[test]
    fn digivolving_grants_immunity_then_buffs_and_battles() {
        let reg = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-NSP552"]));
        g.players[0].hand = vec!["EX12-052".into()];
        g.players[0].deck = vec!["T-GRN352".into(); 3]; // the §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-SMALL52"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Queue order: box1 immunity pick → box2 gate → buff pick → battle pick.
        let answers = [
            Answer::Iids(vec![1]),
            Answer::Optional(Some(Box::new(Answer::Iids(vec![1])))),
            Answer::Iids(vec![10]),
        ];
        let mut i = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            assert!(i < answers.len(), "unexpected extra decision");
            r = e.answer_choice(answers[i].clone());
            i += 1;
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5 - 3, "the [NSp] SDC line costs 3");
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "box1 granted the don't-affect immunity"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12000 + 3000,
            "+3000 until the opponent's turn ends"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the mandatory effect-battle deleted the 4000-DP opponent"
        );
    }

    // Box coverage: the [Counter] registration (effect[2], same handler as box2) —
    // activated during the opponent's attack, buffs and mandatory-battles the attacker.
    #[test]
    fn counter_timing_buffs_and_battles() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        let mut target = inst(4, &["EX12-052"]);
        target.suspended = true;
        g.players[0].battle.push(target);
        g.players[1].battle.push(inst(10, &["T-SMALL52"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(4),
        });
        assert_eq!(r, StepResult::AwaitDecision, "the counter offer pauses");
        let mut r = e.answer_choice(Answer::Indices(vec![0])); // activate the sole field [Counter]
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the buff gate
                _ if label == Some(BUFF_PICK.text().clone()) => {
                    e.answer_choice(Answer::Iids(vec![4]))
                }
                _ if label == Some(BATTLE_PICK.text().clone()) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the mandatory effect-battle (12000+3000 vs 4000) deleted the attacker"
        );
    }

    // DUAL [Main]: unsuspend 1 of yours, suspend 2 of theirs, and lock 2 DIFFERENT cards
    // (a Tamer among them — Q6849's independent pool).
    #[test]
    fn dual_main_unsuspends_suspends_two_and_locks_two_others() {
        let reg = registry();
        let mut g = game();
        g.memory = 10;
        let mut mine = inst(1, &["T-GRN352"]); // Meets the Option face color requirement.
        mine.suspended = true;
        g.players[0].battle.push(mine);
        g.players[0].battle.push(inst(2, &["T-BLK52"]));
        g.players[0].hand = vec!["EX12-052".into()];
        g.players[1].battle = vec![
            inst(10, &["T-SMALL52"]),
            inst(11, &["T-SMALL52"]),
            inst(12, &["T-TAMER52"]),
            inst(13, &["T-SMALL52"]),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let answers = [
            Answer::Bool(true),         // unsuspend gate
            Answer::Iids(vec![1]),      // unsuspend mine
            Answer::Iids(vec![10, 11]), // suspend 2 of their Digimon
            Answer::Iids(vec![12, 13]), // lock 2 DIFFERENT cards (Tamer + third Digimon)
        ];
        let mut i = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            assert!(i < answers.len(), "unexpected extra decision");
            r = e.answer_choice(answers[i].clone());
            i += 1;
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 5, "the Option side pays the use cost 5");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "my Digimon unsuspended"
        );
        for iid in [10, 11] {
            assert!(
                c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == iid)
                    .is_some_and(|i| i.suspended),
                "opponent Digimon {iid} was suspended"
            );
        }
        for iid in [12, 13] {
            assert!(
                crate::collect_modifiers(c, &reg, iid)
                    .contains(&Modifier::Restrict(Restriction::Unsuspend)),
                "{iid} can't unsuspend until their turn ends (Q6849: differs from the suspended)"
            );
        }
        assert!(
            c.players[0].trash.iter().any(|t| t == "EX12-052"),
            "no arts source → the used card was trashed (§9-1-5)"
        );
    }

    #[test]
    fn static_shape() {
        assert!(!(CARD.play_cost).exists());
        assert_eq!(
            CARD.dual
                .as_ref()
                .map_or(CardNumber::ABSENT, |d| d.use_cost),
            5
        );
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(CARD.properties.contains(&Property::Vortex));
        assert!(CARD.properties.contains(&Property::ArtsDigivolve));
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "two colour lines + the [NSp] SDC line + the [Angoramon]-text line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::Angoramon)
                    && r.level == Some(5)
                    && r.cost == 3),
            "the [Angoramon]-in-text SDC half"
        );
        assert!(CARD.effects[1].shares_box_with(&CARD.effects[2]));
    }

    // The in-text line, actually taken: it is a claim about a real digivolution, so it is proved
    // by completing one. The source deliberately FAILS every printed requirement, so the line that
    // got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "アンゴラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].hand = vec!["EX12-052".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Iids(vec![1]),
                Answer::Bool(false),
            ],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the cost-3 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX12-052"),
            "digivolved onto the source"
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
    fn selection_b_dual_choices_keep_both_states_and_independent_lock() {
        let plain = &crate::cards::card_st1_03::CARD;
        // GRN3 is a green color fixture; OPP_TAMER is an explicit ordinary Tamer fixture.
        let registry = Registry::new(vec![&CARD, &GRN3, &OPP_TAMER, plain]);
        for (unsuspend, suspend) in [
            (Some(2), vec![10, 13]),
            (Some(3), vec![10, 11]),
            (None, vec![10, 13]),
        ] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(1, &[GRN3.number], false),
                selection_b_instance(2, &[plain.number], false),
                selection_b_instance(3, &[plain.number], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[1].battle = vec![
                selection_b_instance(10, &[plain.number], true),
                selection_b_instance(11, &[plain.number], false),
                selection_b_instance(12, &[OPP_TAMER.number], false),
                selection_b_instance(13, &[plain.number], true),
            ];
            let mut engine = Engine::new(game, &registry);
            let (mut own, mut opp, mut lock) = (false, false, false);
            selection_b_drive(
                &mut engine,
                &registry,
                Action::UseOption {
                    player: 0,
                    hand_idx: 0,
                },
                |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        own = true;
                        selection_b_options(d, &[1, 2, 3]);
                        selection_b_pick(unsuspend)
                    } else if d.prompt.label.as_ref() == Some(SUSPEND_PICK.text()) {
                        opp = true;
                        selection_b_options(d, &[10, 11, 13]);
                        Answer::Iids(suspend.clone())
                    } else if d.prompt.label.as_ref() == Some(LOCK_PICK.text()) {
                        lock = true;
                        selection_b_options(d, &[10, 11, 12, 13]);
                        Answer::Iids(vec![11, 12])
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(own && opp && lock);
            assert_eq!(engine.game().memory, 5);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (unsuspend != Some(3)))
            );
            assert!(
                engine.game().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && i.suspended == suspend.contains(&11))
            );
            for iid in [11, 12] {
                assert!(
                    crate::collect_modifiers(engine.game(), &registry, iid)
                        .contains(&Modifier::Restrict(Restriction::Unsuspend))
                );
            }
            assert!(
                engine.game().players[0]
                    .trash
                    .iter()
                    .any(|c| c == CARD.number)
            );
        }
    }
}
