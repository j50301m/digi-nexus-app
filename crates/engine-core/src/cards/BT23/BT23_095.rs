//! BT23-095 Crescent Leaf（クレセントリーフ） — Option / Green / play cost 5 / [CS].
//! [Effect]
//!   While you have a Digimon or Tamer with the [CS] trait on the field, you can ignore this card's
//!     color requirements.
//!   [Main] Return 1 of your opponent's suspended Digimon to the bottom of the deck. Then, place this
//!     card in the battle area.
//!   [Your Turn] When one of your [CS] trait Digimon attacks, ＜Delay＞.
//!     ・Return 1 of your opponent's suspended Digimon to the bottom of the deck.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Return 1 of your opponent's suspended Digimon to the bottom of the deck.
//!   Then, place this card in the battle area.
//! Q&A: Q5383.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_095::DELAY_GATE;
use crate::decision::prompt::catalog::bt23_095::RETURN_PICK;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt23_095::TRAIT_EXACT_1.matches(card)
}

/// effect[0] `[Main]` / effect[2] `[Security]`: return 1 opponent suspended Digimon to the deck
/// bottom, then place this Option in battle.
fn main_return_place(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &RETURN_PICK,
    )? {
        ops.push(Op::ReturnToDeckBottom {
            iid: target,
            top: false,
        });
    }
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// effect[1] `[Your Turn]` triggered ＜Delay＞: when your [CS] Digimon attacks, trash this Option to
/// return 1 opponent suspended Digimon to the deck bottom.
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    if crate::find_instance(ctx.game, &attacker).is_none_or(|(owner, _)| owner != ctx.controller) {
        return false;
    }
    top_card_def(ctx.game, ctx.registry, attacker).is_some_and(|d| {
        d.is_digimon() && crate::card_query::catalog::bt23_095::TRAIT_EXACT_1.matches(&d)
    })
}

const DELAY_RETURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|i| i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // "by trashing this card" is optional (§15-7). §15-7-5: the return's targets are read in the
        // continuation; the §16-17 trash cost is always payable, so the gate is always offered here.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the board this Option's
            // own trash left behind.
            let cands = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
                iid: target,
                top: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-095",
    name: "クレセントリーフ",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::CS],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Return 1 of your opponent's suspended Digimon to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】レスト状態の相手のデジモン1体をデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】將對方1隻休息狀態的數碼寶貝放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】将对方1只休息状态的数码宝贝放回到其卡组最下方。此后，将此卡牌置于战斗区。",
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
                "[Security] Return 1 of your opponent's suspended Digimon to the bottom of the deck. Then, place this card in the battle area.",
                "【セキュリティ】レスト状態の相手のデジモン1体をデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【安全區】將對方1隻休息狀態的數碼寶貝放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【安防】将对方1只休息状态的数码宝贝放回到其卡组最下方。此后，将此卡牌置于战斗区。",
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
                "[Your Turn] When one of your [CS] trait Digimon attacks, ＜Delay＞.・Return 1 of your opponent's suspended Digimon to the bottom of the deck.",
                "【自分のターン】特徴に「CS」を持つ自分のデジモンがアタックしたとき、≪ディレイ≫。・レスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【我方回合】我方擁有「CS」特徵的數碼寶貝攻擊時，《延遲》。・將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【我方的回合】当我方拥有“CS”特征的数码宝贝进行攻击时，《延迟》。\n·将对方1只休息状态的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_return_place(ctx),
        }),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &DELAY_RETURN_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_return_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS_ATTACKER: CardDef = CardDef {
        number: "T-CSA",
        name: "CSAttackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: return the suspended opponent Digimon to its deck bottom, then place the Option.
    #[test]
    fn main_returns_suspended_and_places() {
        let reg = Registry::new(vec![&CARD, &GREEN, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GRN"], false)); // §4-22 green field card
        g.players[0].hand = vec!["BT23-095".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // suspended target
        g.players[1].battle.push(inst(11, &["T-OPP"], false)); // unsuspended — not a candidate
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only SUSPENDED opp Digimon"
                    );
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended Digimon left the field"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OPP"),
            "…to its owner's deck BOTTOM"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-095")),
            "the Option placed in battle"
        );
    }

    // [Your Turn] ＜Delay＞: a [CS] Digimon attacks → trash the Option, return the (suspended) attack
    // target to the deck bottom.
    #[test]
    fn delay_returns_on_cs_attack() {
        let reg = Registry::new(vec![&CARD, &CS_ATTACKER, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-095"], false).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, &["T-CSA"], false)); // the [CS] attacker
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // suspended — legal attack target
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered on the [CS] attack"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT23-095".to_string()),
            "the ＜Delay＞ trashed the Option"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the target left the field"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OPP"),
            "…to the deck bottom"
        );
    }

    // §15-7-4/-5: only an UNSUSPENDED opponent Digimon is on the board → no return target, yet the
    // gate is still offered; answering yes really trashes the Option and the return is skipped.
    #[test]
    fn the_delay_gate_is_offered_with_no_suspended_target() {
        let reg = Registry::new(vec![&CARD, &CS_ATTACKER, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-095"], false).with_effect_placement()); // placed a previous turn
        g.players[0].battle.push(inst(2, &["T-CSA"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // unsuspended — not a candidate
        g.players[1].security = vec![SecCard::down(("T-FILL".to_string()).into())];
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the gate was offered with no suspended target");
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT23-095".to_string()),
            "the cost was really paid — the Option was trashed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the unsuspended Digimon stayed on the field"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // §16-17 same-turn lock: an Option placed THIS turn offers no ＜Delay＞ gate on the attack.
    #[test]
    fn delay_locked_on_placement_turn() {
        let reg = Registry::new(vec![&CARD, &CS_ATTACKER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        let mut opt = inst(1, &["BT23-095"], false).with_effect_placement();
        opt.entered_turn = 4; // placed THIS turn → §16-17 lock
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, &["T-CSA"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.kind == DecisionKind::YesNo
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE)
            {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !saw_gate,
            "no ＜Delay＞ gate on the placement turn (§16-17)"
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stays in the battle area"
        );
    }

    // [Security]: return the suspended opponent (the attacker's controller's) Digimon to its deck
    // bottom, then place the Option.
    #[test]
    fn security_returns_suspended_and_places() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-OPP"], false)); // the attacker
        g.players[1].battle.push(inst(2, &["T-OPP"], true)); // suspended — the return target
        g.players[0].security = vec!["BT23-095".into()];
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-095")),
            "the Option was placed in the battle area"
        );
    }
}
