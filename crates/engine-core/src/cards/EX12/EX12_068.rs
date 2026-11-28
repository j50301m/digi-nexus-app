//! EX12-068 Ruli Tsukiyono（月夜野瑠璃） — Tamer / Green / play cost 4 / [NSp].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Your Turn] When one of your Digimon with [Angoramon] in its text or the [NSp] trait attacks,
//!     by suspending this Tamer, activate 1 of the effects below:
//!     ・It may digivolve into a level 6 or lower card with [Angoramon] in its text or the [NSp]
//!       trait in the hand with the cost reduced by 1.
//!     ・You may use 1 Option card with [Angoramon] in its text or the [NSp] trait from your hand
//!       with the cost reduced by 2.
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q6873, Q6874, Q6875.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_068::MODE_PROMPT;
use crate::decision::prompt::catalog::ex12_068::SUSPEND_GATE;
// Mode labels matching the card's bullet lines (EN/JA/zh-Hant/zh-Hans).
use crate::decision::prompt::catalog::ex12_068::DV_PICK;
use crate::decision::prompt::catalog::ex12_068::MODE_DIGIVOLVE;
use crate::decision::prompt::catalog::ex12_068::MODE_USE_OPTION;
use crate::decision::prompt::catalog::ex12_068::OPT_PICK;

/// The spec: a card with [Angoramon] in its text OR the [NSp] trait.
fn angoramon_text_or_nsp(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_068::TEXT_ANGORAMON.matches(&d)
        || crate::card_query::catalog::ex12_068::TRAIT_EXACT_1.matches(&d)
}

/// effect[0] `[Start of Your Turn]`: if you have 2 or less memory, set it to 3.
fn start_of_turn_set_three(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// Mode A: the level-≤6 spec Digimon hand cards `attacker` can digivolve into.
fn dv_targets(ctx: &Ctx, attacker: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &attacker,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex12_068::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_level().matches(|l| l <= 6)
                && angoramon_text_or_nsp(d)
        },
    )
    .into_iter()
    .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
    .collect()
}

/// Mode B: a spec Option hand card whose §4-22 colour requirement is currently satisfied (a
/// discount waives no colour requirement).
fn usable_options(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.is_option_card() && angoramon_text_or_nsp(d))
                && ctx.option_usable_free(ctx.controller, c)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// effect[1] `[Your Turn]`: a spec-matching attacker → by suspending this Tamer, digivolve it
/// (cost −1) OR use 1 spec-matching Option from hand (cost −2).
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    let is_yours = ctx.all_digimons(Filter::your_digimon()).contains(&attacker);
    let text_half = top_card_def(ctx.game, ctx.registry, &attacker)
        .is_some_and(|d| crate::card_query::catalog::ex12_068::TEXT_ANGORAMON.matches(&d));
    let trait_half = ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::ex12_068::TRAIT_EXACT_1),
        )
        .contains(&attacker);
    is_yours && (text_half || trait_half)
}

const ON_SPEC_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Attacking { iid: _attacker, .. } = ctx.event.clone() else {
            return false;
        };
        // §15-7-2: the "by suspending this Tamer" cost must be payable.
        if common::is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: whether either mode has a candidate is the benefit's business, read after the cost.

        // §15-7-2 / §15-8-3-7: both candidate sets, the mode choice and the card pick all happen on the
        // board the suspend left behind — the cost is paid before anything it buys is chosen.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            let dv_cands = dv_targets(ctx, attacker.clone());
            let opt_cands = usable_options(ctx);
            if dv_cands.is_empty() && opt_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let use_option = if dv_cands.is_empty() {
                true
            } else if opt_cands.is_empty() {
                false
            } else {
                ctx.pick_mode_prompt(&[&MODE_DIGIVOLVE, &MODE_USE_OPTION], &MODE_PROMPT)? == 1
            };
            if use_option {
                let opts: Vec<CardId> = opt_cands.iter().map(|(_, c)| c.clone()).collect();
                let Some((idx, _)) = ctx
                    .pick_from_cards_prompt(opts, 0, 1, &OPT_PICK)?
                    .first()
                    .and_then(|&pick| opt_cands.get(pick).cloned())
                else {
                    return Ok(Outcome::Nothing);
                };
                return Ok(Outcome::Sequence(vec![Op::UseOptionFree {
                    player: ctx.controller,
                    source: OptionUseSource::Hand(idx),
                    payment: Payment::PrintedCost { discount: 2 },
                    used_to_security: false,
                    waive_color: false, // §4-22 still binds (pre-filtered above)
                }]));
            }
            let opts: Vec<CardId> = dv_cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((hand_index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DV_PICK)?
                .first()
                .and_then(|&pick| dv_cands.get(pick).cloned())
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: attacker,
                hand_index,
                payment: Payment::PrintedCost { discount: 1 },
                requirements: crate::effect_evolution::catalog::ex12_068::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX12-068",
    name: "月夜野瑠璃",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::NSP],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わず登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】若記憶體在2以下，增加至3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon with [Angoramon] in its text or the [NSp] trait attacks, by suspending this Tamer, activate 1 of the effects below:·It may digivolve into a level 6 or lower card with [Angoramon] in its text or the [NSp] trait in the hand with the cost reduced by 1.·You may use 1 Option card with [Angoramon] in its text or the [NSp] trait from your hand with the cost reduced by 2.",
                "【自分のターン】「アンゴラモン」の記述があるか特徴「NSp」を持つ自分のデジモンがアタックしたとき、このテイマーをレストさせることで、以下の効果から1つを発揮する。・そのデジモンを手札のLv.6以下の、「アンゴラモン」の記述があるか特徴「NSp」を持つカードに支払うコスト-1で進化できる。・自分の手札から、「アンゴラモン」の記述があるか特徴「NSp」を持つオプションカード1枚を支払うコスト-2で使用できる。",
                "【我方回合】我方有記載「安哥拉獸」或擁有「NSp」特徵的數碼寶貝攻擊時，使此馴獸師休息，發揮以下其中1種効果。・該數碼寶貝可以耗費進化消耗值-1進化成手牌中Lv.6以下、有記載「安哥拉獸」或擁有「NSp」特徵的卡片。・從我方手牌中，1張有記載「安哥拉獸」或擁有「NSp」特徵的行動卡耗費消耗值-2即可使用。",
                "【我方的回合】当我方记述有“安哥拉兽”或拥有“NSp”特征的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并发动以下的1个效果。\n·可以将该数码宝贝以需支付的费用-1进化成手牌中等级不高于Lv.6，且记述有“安哥拉兽”或拥有“NSp”特征的卡牌。\n·可以从我方的手牌中，以需支付的费用-2使用1张记述有“安哥拉兽”或拥有“NSp”特征的选项卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn_set_three(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &ON_SPEC_ATTACK_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A [NSp] lv.4 attacker (Green — also the Option's §4-22 colour source).
    static NSP4: CardDef = CardDef {
        number: "T-NSP468",
        name: "T-NSP468",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    // The lv.5 [NSp] digivolve target: printed Green Lv.4 line, cost 3 (→ 2 after the -1).
    static NSP5: CardDef = CardDef {
        number: "T-NSP568",
        name: "T-NSP568",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::NSP],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A [NSp] Option (makes BOTH modes available → the mode pick pauses).
    static NSPOPT: CardDef = CardDef {
        number: "T-NSPOPT68",
        name: "T-NSPOPT68",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    static VAN: CardDef = CardDef {
        number: "T-VAN68",
        name: "T-VAN68",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // Both modes available → the mode pick pauses; mode 0 = the digivolve route at line −1.
    #[test]
    fn both_modes_available_mode_pick_routes_digivolve() {
        let reg = Registry::new(vec![&CARD, &NSP4, &NSP5, &NSPOPT, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-068"]));
        g.players[0].battle.push(inst(2, &["T-NSP468"]));
        g.players[0].hand = vec!["T-NSP568".into(), "T-NSPOPT68".into()];
        g.players[0].deck = vec!["T-VAN68".into(); 3]; // the §8-1-3 digivolve draw
        g.players[1].security = vec!["T-VAN68".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_mode = false;
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => {
                    saw_mode = true;
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => {
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .is_some_and(|i| i.suspended)
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        assert!(saw_mode, "both modes available → the mode pick paused");
        let c = e.committed();
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(tamer.suspended, "the Tamer suspended as the cost");
        let atk = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            atk.stack_top().map(String::as_str),
            Some("T-NSP568"),
            "the attacker digivolved mid-attack"
        );
        assert_eq!(crate::memory_from(c, 0), 5 - 2, "line cost 3 − 1 = 2 paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-NSPOPT68"),
            "the Option stayed in hand (digivolve mode chosen)"
        );
    }

    // §15-7-5 (裁決 99): both modes' candidates are the BENEFIT, so an empty hand does not close
    // the gate — the suspend is still offered and still paid.
    #[test]
    fn the_gate_is_offered_with_neither_mode_available() {
        let reg = Registry::new(vec![&CARD, &NSP4, &NSP5, &NSPOPT, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-068"])); // the Tamer, unsuspended
        g.players[0].battle.push(inst(2, &["T-NSP468"])); // the [NSp] attacker
        g.players[0].hand = vec![]; // nothing to digivolve into, no Option to use
        g.players[1].security = vec!["T-VAN68".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the suspend cost was offered as a labeled gate");
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended — the cost really was paid"
        );
    }

    // Declining the suspend gate leaves everything untouched.
    #[test]
    fn declined_gate_changes_nothing() {
        let reg = Registry::new(vec![&CARD, &NSP4, &NSP5, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-068"]));
        g.players[0].battle.push(inst(2, &["T-NSP468"]));
        g.players[0].hand = vec!["T-NSP568".into()];
        g.players[1].security = vec!["T-VAN68".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(!tamer.suspended, "declined → the Tamer stayed unsuspended");
        let atk = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(atk.stack_top().map(String::as_str), Some("T-NSP468"));
        assert_eq!(crate::memory_from(c, 0), 5, "no cost paid");
    }

    // Box coverage: [Security] (effect[2]) — revealed as a security card, this Tamer
    // plays itself for free.
    #[test]
    fn security_plays_this_card_free() {
        let reg = Registry::new(vec![&CARD, &NSP4, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-NSP468"]));
        g.players[1].security = vec!["EX12-068".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX12-068")),
            "the Tamer played itself for free at the security check"
        );
        assert!(c.players[1].security.is_empty());
    }

    // [Start of Your Turn]: memory 1 (≤ 2) → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &VAN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX12-068"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }
}
