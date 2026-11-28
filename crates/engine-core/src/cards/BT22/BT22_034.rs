//! BT22-034 Reppamon（レッパモン） — Digimon / Yellow / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Holy Beast][CS].
//! Digivolve: Yellow Lv.3: Cost 2. [Special Digivolution Condition] [Digivolve] Lv.3 w/[CS] trait:
//!   Cost 2.
//! [Effect]
//!   When effects trash this card from the security stack, you may play this card without paying the
//!     cost.
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP until their turn ends. By
//!     trashing your top security card, instead 1 of your opponent's Digimon gets -6000 DP until their
//!     turn ends.
//! [Inherited] [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the
//!   turn.
//! [Security] (none)
//! Q&A: Q4880 — "instead" REPLACES the standard processing (the -6000 upgrade is not stacked on top of
//!   the -3000; it substitutes for it).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_034::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt22_034::INHERITED_PICK;
use crate::decision::prompt::catalog::bt22_034::PLAY_SELF_GATE;
use crate::decision::prompt::catalog::bt22_034::UPGRADE_GATE;

/// `[On Play]/[When Digivolving]`: -3000 DP to 1 opponent Digimon until their turn ends, upgradable to
/// -6000 by trashing your top security card ("instead", Q4880).
static ON_PLAY: EffectStage = EffectStage::Instead {
    clause: CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UPGRADE_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| debuff(ctx, -6000)),
    },
    otherwise: &EffectStage::Process(|ctx, _| debuff(ctx, -3000)),
};

/// "1 of your opponent's Digimon gets `delta` DP until the end of their turn."
fn debuff(ctx: &Ctx, delta: i32) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta,
        duration: until_their_turn_end(ctx),
    }]))
}

/// N9c head box: only on the EFFECT-trash carrier — "you may play this card" from the trash for free.
fn security_box(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { .. } = &ctx.event else {
        return Ok(Outcome::Nothing); // not the effect-trash path (a §13 reveal makes it a Security Digimon)
    };
    let p = ctx.controller;
    let Some(idx) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&PLAY_SELF_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: p,
        zone: Zone::Trash,
        index: idx,
        payment: Payment::WithoutPaying,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

/// inherited `[When Attacking][OPT]`: 1 opponent Digimon -2000 DP for the turn.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &INHERITED_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT22-034",
    name: "レッパモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::CS],
    security_effects_on_effect_trash: true,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP until their turn ends. By trashing your top security card, instead 1 of your opponent's Digimon gets -6000 DP until their turn ends.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体をDP-3000。自分のセキュリティを上から1枚破棄することで、代わりに相手のターン終了まで、相手のデジモン1体をDP-6000。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝的DP值-3000。從我方安全區最上面廢除1張卡片，則替換成在對方回合結束前，對方1隻數碼寶貝的DP值-6000。",
                "【登场时】【进化时】直到对方的回合结束为止，对方1只数码宝贝的DP-3000。可丢弃我方安防区最上方的1张卡牌，并改为直到对方的回合结束为止，对方1只数码宝贝的DP-6000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from the security stack, you may play this card without paying the cost.",
                "このカードがセキュリティから効果で破棄されたとき、このカードをコストを支払わずに登場できる。",
                "這張卡片因效果而從安全區中被廢除時，這張卡片不需耗費消耗值即可登場。",
                "当此卡牌因效果从安防区中被丢弃时，可以不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_box(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: upgrade to -6000 by trashing the top security card ("instead").
    #[test]
    fn on_play_upgrades_to_minus_6000() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-034".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(e.game().players[0].security.is_empty());
                    assert_eq!(e.game().players[0].trash, vec!["T-FILL".to_string()]);
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "top security trashed for the upgrade"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            12000 - 6000,
            "-6000 instead of -3000"
        );
    }

    // [On Play]: declining the upgrade → -3000 and security untouched.
    #[test]
    fn on_play_declines_upgrade() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-034".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "security kept");
        assert_eq!(crate::effective_dp(c, &reg, 20), 12000 - 3000, "-3000 base");
    }

    // [When Digivolving] (effect index 1): same debuff body, driven via a digivolve.
    #[test]
    fn when_digivolving_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // yellow Lv.3 [CS] source
        g.players[0].hand = vec!["BT22-034".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Yellow") && labels[1].en.contains("CS"))
        );
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle); // no security → no upgrade gate
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 20), 12000 - 3000);
    }

    // Inherited [When Attacking][Once Per Turn] (effect index 3): attacking gives 1 opponent
    // Digimon -2000 DP for the turn.
    #[test]
    fn inherited_when_attacking_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &FILL, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["BT22-034", "T-FILL"])); // buried under a top card
        g.players[1].battle.push(inst(20, &["T-OPP"])); // 12000 DP
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 20), 10000, "12000 - 2000");
    }

    // N9c: an EFFECT trash of Reppamon from security lets its owner play it for free.
    #[test]
    fn effect_trash_from_security_plays_self() {
        static OPP_TRASH: CardDef = CardDef {
            number: "T-OPPTRASH",
            name: "Opptrashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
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
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_TRASH, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 40;
        g.players[1].battle.push(inst(20, &["T-OPPTRASH"]));
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("BT22-034".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-034")),
            "Reppamon played itself for free when effect-trashed from security"
        );
    }
    #[test]
    fn upgrade_cost_can_be_accepted_or_declined_without_an_enemy() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 10;
            g.next_iid = 40;
            g.players[0].hand = vec!["BT22-034".into()];
            g.players[0].security = vec!["T-FILL".into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::Optional { .. }
            ));
            assert_eq!(e.game().players[0].security.len(), 1);
            e = Engine::restore(e.snapshot(), &reg);
            assert_eq!(e.answer_choice(Answer::Bool(accept)), StepResult::Idle);
            assert_eq!(
                e.committed().players[0].security.len(),
                usize::from(!accept)
            );
            assert_eq!(e.committed().players[0].trash.len(), usize::from(accept));
            assert_eq!(e.committed().memory, 5);
        }
    }
}
