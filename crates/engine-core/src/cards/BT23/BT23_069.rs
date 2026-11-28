//! BT23-069 Necromon（ネクロモン） — Digimon / Purple / Lv.6 / DP 11000 / play 11 / Mega / Virus /
//!   [Ghost]·[LIBERATOR].
//! Digivolve: Purple Lv.5: Cost 3.
//! [Effect]
//!   ＜Execute＞
//!   [On Play] [On Deletion] You may play 1 level 5 or lower Digimon card with the [Ghost] trait
//!     from your trash without paying the cost.
//!   [All Turns] When another Digimon attacks, by deleting this Digimon, delete 1 of your
//!     opponent's level 6 or lower Digimon. If this effect didn't delete your opponent's Digimon,
//!     you may end that attack.
//! [Security] (none)
//! Q&A: Q5337 — if the opponent HAS a ≤Lv.6 Digimon you MUST choose and delete it (you can't
//!   decline the pick to reach "didn't delete"). Q5338 — choosing a target whose deletion is then
//!   PREVENTED still counts as "didn't delete" (judged by the actual leave). Q5339 — "end the
//!   attack" = a timing transition straight to the end-of-attack timing (no block/battle/security).
//!   Q5340 — it ends even an effect-immune Digimon's attack (a timing change, not targeting).
//!
//! References: §15-7, §15-7-2, §16-38.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_069::DELETE_PICK;
use crate::decision::prompt::catalog::bt23_069::END_ATTACK_GATE;
use crate::decision::prompt::catalog::bt23_069::PLAY_GATE;
use crate::decision::prompt::catalog::bt23_069::SELF_DELETE_GATE;

/// A ≤Lv.5 Digimon card with the [Ghost] trait (the trash-play target).
fn ghost_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && crate::card_query::catalog::bt23_069::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[On Deletion]`: play 1 ≤Lv.5 [Ghost] Digimon from the trash for free.
fn on_play_or_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], ghost_le5, &PLAY_GATE)
}

/// `[All Turns]`: when ANOTHER Digimon attacks, by deleting this Digimon, delete 1 opponent ≤Lv.6
/// Digimon; if this effect didn't delete, you may end that attack.
static ON_ANOTHER_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
            return false;
        };
        if attacker == me {
            return false; // "when ANOTHER Digimon attacks"
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SELF_DELETE_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let targets = ctx.all_digimons(Filter::opponent_digimon().max_level(6));
            // Q5337: a candidate exists → you MUST choose and delete it (no decline-to-end-attack).
            let target = match targets.is_empty() {
                true => None,
                false => ctx
                    .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
                    .first()
                    .cloned(),
            };
            // "If this effect didn't delete your opponent's Digimon" — read from the applied
            // report (Q5338: chosen but prevented still counts as "didn't delete").
            delete_or_else(ctx, target, |ctx| {
                Ok(match ctx.pick_yesno_prompt(&END_ATTACK_GATE)? {
                    true => Outcome::Sequence(vec![Op::EndTheAttack]),
                    false => Outcome::Nothing,
                })
            })
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-069",
    name: "ネクロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Execute],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] You may play 1 level 5 or lower Digimon card with the [Ghost] trait from your trash without paying the cost.",
                "【登場時】【消滅時】自分のトラッシュから、特徴に「ゴースト型」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】【消滅時】從我方廢卡區中，1張擁有「幽靈型」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“幽灵型”特征且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When another Digimon attacks, by deleting this Digimon, delete 1 of your opponent's level 6 or lower Digimon. If this effect didn't delete your opponent's Digimon, you may end that attack.",
                "【お互いのターン】他のデジモンがアタックしたとき、このデジモンを消滅させることで、Lv.6以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったなら、そのアタックを終了できる。",
                "【雙方回合】其他數碼寶貝攻擊時，消滅此數碼寶貝，並消滅對方1隻Lv.6以下的數碼寶貝。若以此效果沒有消滅對方的數碼寶貝，可以結束該攻擊。",
                "【双方的回合】当其它的数码宝贝进行攻击时，可消灭此数码宝贝，并消灭对方1只等级不高于Lv.6的数码宝贝。若通过此效果没有消灭对方的数码宝贝，则可以结束该次攻击。",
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
                run: |ctx| on_play_or_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_deletion(ctx),
            },
        ),
        // "[All Turns] when another Digimon attacks" — the own-side broadcast …
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_ANOTHER_ATTACK_STAGES,
            },
        ),
        // … and the opponent-side broadcast (one shared run; the attacker≠self gate covers both).
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_ANOTHER_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP7: CardDef = CardDef {
        number: "T-OPP7",
        name: "Oppsevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static GHOST5: CardDef = CardDef {
        number: "T-GH5",
        name: "Ghostlordmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Securitymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn structure_execute() {
        assert!(
            CARD.properties.contains(&Property::Execute),
            "printed ＜Execute＞"
        );
    }

    // The opponent's Lv.5 attacks the player: by deleting Necromon, the ≤Lv.6 attacker is deleted
    // (Q5337 mandatory) — the attack fizzles, security untouched, and NO end-attack gate appears.
    #[test]
    fn opponent_attack_delete_self_then_delete_attacker() {
        let reg = Registry::new(vec![&CARD, &OPP5, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-069"], false));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut yes_gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                yes_gates += 1;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yes_gates += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the ≤Lv.6 attacker is the only target");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Necromon deleted (the cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker deleted"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the attack never checked security"
        );
        assert_eq!(
            yes_gates, 1,
            "a deletable target existed → no end-attack gate (Q5337)"
        );
    }

    // Only a Lv.7 attacker (no ≤Lv.6 target): "didn't delete" → the attack may be ended — the
    // security check never happens and the attacker survives.
    #[test]
    fn didnt_delete_may_end_the_attack() {
        let reg = Registry::new(vec![&CARD, &OPP7, &SEC]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-069"], false));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP7"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Necromon deleted (the cost)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.7 attacker survives"
        );
        // Revert the EndTheAttack push → the attack proceeds → a security card is checked → fail.
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the attack was ended before the check"
        );
    }

    // Q5338: the only ≤Lv.6 target can't be deleted by effects. The pick is still
    // mandatory (Q5337), the deletion is prevented, and "if this effect didn't delete" is read
    // from the applied report ⇒ the end-attack gate is offered and the attack ends.
    #[test]
    fn prevented_deletion_still_reaches_the_end_attack_gate() {
        static IMMUNE5: CardDef = CardDef {
            number: "T-IMM5",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &IMMUNE5, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-069"], false));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-IMM5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_end_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&END_ATTACK_GATE)
            {
                saw_end_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10],
                        "the immune ≤Lv.6 attacker must be chosen"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_end_gate,
            "the chosen target survived ⇒ \"didn't delete\" ⇒ the end-attack gate is offered"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Necromon deleted (the cost)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune attacker survives"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the attack was ended before the security check"
        );
    }

    // Necromon's OWN attack is not "another Digimon" — no gate fires.
    #[test]
    fn own_attack_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &OPP5, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-069"], false));
        g.players[1].battle.push(inst(10, &["T-OPP5"], true)); // a suspended target
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut yes_gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yes_gates += 1;
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            yes_gates, 0,
            "no by-deleting gate for Necromon's own attack"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Necromon stays on the field"
        );
    }

    // [On Deletion] (printed, top): Necromon itself is deleted → play the ≤Lv.5 [Ghost] from the
    // trash for free.
    #[test]
    fn on_deletion_plays_ghost_from_trash() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(
                            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                                Some(iid) => {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: ctx.game.test_reference(iid),
                                    }])
                                }
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GHOST5, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-069"], false));
        g.players[0].trash = vec!["T-GH5".into()];
        g.players[1].battle.push(inst(10, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Necromon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GH5")),
            "the [Ghost] was played from the trash for free"
        );
    }

    // [When Attacking] (own side, "another Digimon"): a DIFFERENT own Digimon attacks the player
    // while Necromon is on the field → by deleting Necromon, delete the opponent's ≤Lv.6 attacker
    // target (here, any opponent Digimon within cap).
    #[test]
    fn when_you_attack_another_digimon_triggers() {
        static OWN_ATTACKER: CardDef = CardDef {
            number: "T-OA",
            name: "OwnAttackermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OWN_ATTACKER, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-069"], false));
        g.players[0].battle.push(inst(2, &["T-OA"], false));
        g.players[1].battle.push(inst(10, &["T-OPP5"], false));
        g.players[1].security = vec!["T-OPP5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&SELF_DELETE_GATE)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "the by-deleting gate was offered on another attack"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Necromon deleted (the cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent's ≤Lv.6 Digimon deleted"
        );
    }

    // [On Play]: play the ≤Lv.5 [Ghost] from the trash for free.
    #[test]
    fn on_play_plays_ghost_from_trash() {
        let reg = Registry::new(vec![&CARD, &GHOST5, &OPP7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT23-069".into()];
        g.players[0].trash = vec!["T-GH5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, vec!["T-GH5".to_string()], "only the [Ghost] ≤Lv.5");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GH5")),
            "the [Ghost] was played from the trash for free"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            1,
            "only Necromon's own play cost 11 was paid"
        );
    }
}
