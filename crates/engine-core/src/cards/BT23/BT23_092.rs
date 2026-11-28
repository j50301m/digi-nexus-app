//! BT23-092 Ice Archery（アイスアーチェリー） — Option / Blue / play cost 5 / [CS].
//! [Effect]
//!   While you have a Digimon or Tamer with the [CS] trait on the field, you can ignore this
//!     card's color requirements.
//!   [Main] Until your opponent's turn ends, 1 of their Digimon and 1 of their Tamers can't
//!     suspend. Then, place this card in the battle area.
//!   [Your Turn] When one of your [CS] trait Digimon attacks, ＜Delay＞.
//!     ・Until your opponent's turn ends, 1 of their Digimon and 1 of their Tamers can't suspend.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] For the turn, 1 of your opponent's Digimon and 1 of their Tamers can't
//!   suspend. Then, place this card in the battle area.
//! Q&A: Q5365.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_092::DELAY_GATE;
use crate::decision::prompt::catalog::bt23_092::DIGIMON_PICK;
use crate::decision::prompt::catalog::bt23_092::TAMER_PICK;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt23_092::TRAIT_EXACT_1.matches(card)
}

/// The opponent's battle-area Tamer iids (the `Filter` is Digimon-typed, so hand-built).
fn opponent_tamers(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    ctx.game
        .battle(opp)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect()
}

/// The shared payload: 1 opponent Digimon AND 1 opponent Tamer each can't suspend for `duration`
/// (mandatory picks; an empty category fizzles that half — §4 do-what-you-can).
fn restrict_payload(ctx: &Ctx, duration: Duration) -> Result<Vec<Op>, NeedDecision> {
    let mut ops = Vec::new();
    let digimons = ctx.all_digimons(Filter::opponent_digimon());
    if let Some(iid) = ctx
        .pick_from_iids_prompt(digimons, 1, 1, &DIGIMON_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Suspend,
            duration: duration.clone(),
        });
    }
    if let Some(iid) = ctx
        .pick_from_iids_prompt(opponent_tamers(ctx), 1, 1, &TAMER_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Suspend,
            duration,
        });
    }
    Ok(ops)
}

/// `[Main]`: the payload ("until your opponent's turn ends"), then place this Option in battle.
fn main_restrict_place(ctx: &Ctx) -> RunResult {
    let mut ops = restrict_payload(ctx, until_their_turn_end(ctx))?;
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// `[Your Turn]` triggered ＜Delay＞: your [CS] Digimon attacks → trash this Option → the payload.
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    top_card_def(ctx.game, ctx.registry, attacker).is_some_and(|d| {
        d.is_digimon() && crate::card_query::catalog::bt23_092::TRAIT_EXACT_1.matches(&d)
    })
}

const DELAY_RESTRICT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // §15-7-5: the payload's targets are read in the continuation; the §16-17 trash cost is always
        // payable, so the gate is offered whenever the same-turn lock is clear.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            ops.extend(restrict_payload(ctx, until_their_turn_end(ctx))?);
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// `[Security]`: the payload "for the turn", then place this Option in battle.
fn security_restrict_place(ctx: &Ctx) -> RunResult {
    let mut ops = restrict_payload(ctx, Duration::ThisTurn)?;
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-092",
    name: "アイスアーチェリー",
    card_type: CardType::Option,
    colors: &[Color::Blue],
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
                "[Main] Until your opponent's turn ends, 1 of their Digimon and 1 of their Tamers can't suspend. Then, place this card in the battle area.",
                "【メイン】相手のターン終了まで、相手のデジモンとテイマー1体ずつはレストできない。その後、このカードをバトルエリアに置く。",
                "【主要】在對方回合結束前，對方的數碼寶貝和馴獸師各1隻無法休息。之後，將這張卡片放置在戰鬥區。",
                "【主要】直到对方的回合结束为止，对方的1只数码宝贝和1张驯兽师无法转换为休息状态。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] For the turn, 1 of your opponent's Digimon and 1 of their Tamers can't suspend. Then, place this card in the battle area.",
                "【セキュリティ】ターン終了まで、相手のデジモンとテイマー1体ずつはレストできない。その後、このカードをバトルエリアに置く。",
                "【安全區】在回合結束前，對方的數碼寶貝和馴獸師各1隻無法休息。之後，將這張卡片放置在戰鬥區。",
                "【安防】直到回合结束为止，对方的1只数码宝贝和1张驯兽师无法转换为休息状态。此后，将此卡牌置于战斗区。",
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
                "[Your Turn] When one of your [CS] trait Digimon attacks, ＜Delay＞.・Until your opponent's turn ends, 1 of their Digimon and 1 of their Tamers can't suspend.",
                "【自分のターン】特徴に「CS」を持つ自分のデジモンがアタックしたとき、≪ディレイ≫。・相手のターン終了まで、相手のデジモンとテイマー1体ずつはレストできない。",
                "【我方回合】我方擁有「CS」特徵的數碼寶貝攻擊時，《延遲》。・在對方回合結束前，對方的數碼寶貝和馴獸師各1隻無法休息。",
                "【我方的回合】当我方拥有“CS”特征的数码宝贝进行攻击时，《延迟》。\n·直到对方的回合结束为止，对方的1只数码宝贝和1张驯兽师无法转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_restrict_place(ctx),
        }),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &DELAY_RESTRICT_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_restrict_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS_DIGI: CardDef = CardDef {
        number: "T-CSD",
        name: "CSmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static OPP_DIGI: CardDef = CardDef {
        number: "T-OD",
        name: "OppDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn suspend_locked(g: &Game, iid: crate::Iid) -> bool {
        g.players
            .iter()
            .flat_map(|p| p.battle.iter())
            .find(|i| i.iid == iid)
            .is_some_and(|i| {
                i.buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Restrict(Restriction::Suspend))
            })
    }

    // [Main]: pick 1 opponent Digimon + 1 opponent Tamer → both suspend-locked; the Option placed.
    #[test]
    fn main_restricts_digimon_and_tamer_then_places() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &OPP_DIGI, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-CSD"])); // [CS] on field → the waiver
        g.players[0].hand = vec!["BT23-092".into()];
        g.players[1].battle.push(inst(10, &["T-OD"]));
        g.players[1].battle.push(inst(11, &["T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // Both picks are ChooseDigimon — route by the per-step prompt label.
            let d = e.decision().expect("d");
            r = if d.prompt.label.as_ref() == Some(&TAMER_PICK) {
                e.answer_choice(Answer::Iids(vec![11]))
            } else {
                e.answer_choice(Answer::Iids(vec![10]))
            };
        }
        let c = e.committed();
        assert!(suspend_locked(c, 10), "the opponent Digimon can't suspend");
        assert!(suspend_locked(c, 11), "the opponent Tamer can't suspend");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-092")),
            "the Option placed in battle"
        );
    }

    // §4 do-what-you-can: no opponent Tamer → the Digimon half still applies.
    #[test]
    fn main_digimon_only_still_restricts() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &OPP_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-CSD"]));
        g.players[0].hand = vec!["BT23-092".into()];
        g.players[1].battle.push(inst(10, &["T-OD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            suspend_locked(c, 10),
            "the Digimon half applied without a Tamer on board"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-092")),
            "the Option still placed"
        );
    }

    // [Your Turn] ＜Delay＞: a [CS] Digimon attacks (a turn after placement) → trash the Option and
    // apply the suspend locks.
    #[test]
    fn delay_restricts_on_cs_attack() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &OPP_DIGI, &OPP_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-092"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, &["T-CSD"])); // the [CS] attacker
        g.players[1].battle.push(inst(10, &["T-OD"]));
        g.players[1].battle.push(inst(11, &["T-OT"]));
        g.players[1].security = vec![SecCard::down(("T-FILL".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = if d.prompt.label.as_ref() == Some(&DELAY_GATE) {
                saw_gate = true;
                e.answer_choice(Answer::Bool(true))
            } else if d.prompt.label.as_ref() == Some(&TAMER_PICK) {
                e.answer_choice(Answer::Iids(vec![11]))
            } else if d.prompt.label.as_ref() == Some(&DIGIMON_PICK) {
                e.answer_choice(Answer::Iids(vec![10]))
            } else {
                e.answer_choice(Answer::Bool(false))
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered on the [CS] attack"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
        assert!(suspend_locked(c, 10), "the opponent Digimon can't suspend");
        assert!(suspend_locked(c, 11), "the opponent Tamer can't suspend");
    }

    // §15-7-4/-5: the opponent has neither a Digimon nor a Tamer → the gate is still offered;
    // answering yes really trashes the Option (the §16-17 cost) and the payload is skipped.
    #[test]
    fn the_delay_gate_is_offered_with_no_opponent_targets() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-092"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, &["T-CSD"]));
        g.players[1].security = vec![SecCard::down(("T-FILL".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = if d.prompt.label.as_ref() == Some(&DELAY_GATE) {
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                saw_gate = true;
                e.answer_choice(Answer::Bool(true))
            } else {
                e.answer_choice(Answer::Bool(false))
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to restrict");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid — the Option was trashed"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "BT23-092"));
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Security]: the payload "for the turn", then place this Option in battle.
    #[test]
    fn security_restricts_and_places() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-OD"]));
        g.players[0].security = vec!["BT23-092".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-092")),
            "the Option was placed in the battle area"
        );
    }
}
