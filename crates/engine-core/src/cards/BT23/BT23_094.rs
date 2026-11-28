//! BT23-094 Nanomachine Break（ナノマシンブレイク） — Option / Yellow / play cost 5 / [CS].
//! [Effect]
//!   While you have a Digimon or Tamer with the [CS] trait on the field, you can ignore this
//!     card's color requirements.
//!   [Main] Until your opponent's turn ends, give 1 of their Digimon ＜Security A. -1＞ and it
//!     can't activate [When Digivolving] or [When Attacking] effects. Then, place this card in the
//!     battle area.
//!   [Your Turn] When one of your [CS] trait Digimon attacks, ＜Delay＞.
//!     ・Until your opponent's turn ends, give 1 of their Digimon ＜Security A. -1＞ and it can't
//!       activate [When Digivolving] or [When Attacking] effects.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] For the turn, give 1 of your opponent's Digimon ＜Security A. -1＞ and it
//!   can't activate [When Digivolving] or [When Attacking] effects. Then, place this card in the
//!   battle area.
//! Q&A: Q5368, Q5369, Q5371, Q5372, Q5370, Q5373.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_094::DELAY_GATE;
use crate::decision::prompt::catalog::bt23_094::TARGET_PICK;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt23_094::TRAIT_EXACT_1.matches(card)
}

/// The shared payload: 1 opponent Digimon gets ＜Security A. -1＞ + both effect suppressions for
/// `duration` (mandatory pick; an empty board fizzles).
fn debuff_payload(ctx: &Ctx, duration: Duration) -> Result<Vec<Op>, NeedDecision> {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TARGET_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Vec::new());
    };
    Ok(vec![
        Op::GrantKeyword {
            targets: vec![iid.clone()],
            keyword: Kw::SecurityAttack(-1),
            duration: duration.clone(),
        },
        Op::Restrict {
            iid: iid.clone(),
            restriction: Restriction::WhenDigivolvingEffects,
            duration: duration.clone(),
        },
        Op::Restrict {
            iid,
            restriction: Restriction::WhenAttackingEffects,
            duration,
        },
    ])
}

/// `[Main]`: the payload ("until your opponent's turn ends"), then place this Option in battle.
fn main_debuff_place(ctx: &Ctx) -> RunResult {
    let mut ops = debuff_payload(ctx, until_their_turn_end(ctx))?;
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
        d.is_digimon() && crate::card_query::catalog::bt23_094::TRAIT_EXACT_1.matches(&d)
    })
}

const DELAY_DEBUFF_STAGES: EffectStage = EffectStage::If {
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
        // §15-7-5: the payload's target is read in the continuation; the §16-17 trash cost is always
        // payable, so the gate is offered whenever the same-turn lock is clear.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            ops.extend(debuff_payload(ctx, until_their_turn_end(ctx))?);
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// `[Security]`: the payload "for the turn", then place this Option in battle.
fn security_debuff_place(ctx: &Ctx) -> RunResult {
    let mut ops = debuff_payload(ctx, Duration::ThisTurn)?;
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-094",
    name: "ナノマシンブレイク",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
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
                "[Main] Until your opponent's turn ends, give 1 of their Digimon ＜Security A. -1＞ and it can't activate",
                "【メイン】相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与え、【進化時】効果と【アタック時】効果は発揮しない。その後、このカードをバトルエリアに置く。",
                "【主要】在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》、不會發揮【進化時】效果和【攻擊時】效果。之後，將這張卡片放置在戰鬥區。",
                "【主要】直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果，且其不发动【进化时】效果和【攻击时】效果。此后，将此卡牌置于战斗区。",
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
                "[Your Turn] When one of your [CS] trait Digimon attacks, ＜Delay＞.・Until your opponent's turn ends, give 1 of their Digimon ＜Security A. -1＞ and it can't activate",
                "【自分のターン】特徴に「CS」を持つ自分のデジモンがアタックしたとき、≪ディレイ≫。・相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与え、【進化時】効果と【アタック時】効果は発揮しない。",
                "【我方回合】我方擁有「CS」特徵的數碼寶貝攻擊時，《延遲》。・在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》、不會發揮【進化時】效果和【攻擊時】效果。",
                "【我方的回合】当我方拥有“CS”特征的数码宝贝进行攻击时，《延迟》。\n·直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果，且其不发动【进化时】效果和【攻击时】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-registration-2",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] For the turn, give 1 of your opponent's Digimon ＜Security A. -1＞ and it can't activate [When Digivolving] or [When Attacking] effects. Then, place this card in the battle area.",
                "【セキュリティ】ターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与え、【進化時】効果と【アタック時】効果は発揮しない。その後、このカードをバトルエリアに置く。",
                "【安全區】在回合結束前，造成對方1隻數碼寶貝《S攻擊-1》、不會發揮【進化時】效果和【攻擊時】效果。之後，將這張卡片放置在戰鬥區。",
                "【安防】直到回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果，且其不发动【进化时】效果和【攻击时】效果。此后，将此卡牌置于战斗区。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_debuff_place(ctx),
        }),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &DELAY_DEBUFF_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_debuff_place(ctx),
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
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn has_buffs(g: &Game, iid: crate::Iid) -> (bool, bool, bool) {
        let inst = g
            .players
            .iter()
            .flat_map(|p| p.battle.iter())
            .find(|i| i.iid == iid);
        match inst {
            Some(i) => (
                i.buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Keyword(Kw::SecurityAttack(-1))),
                i.buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Restrict(Restriction::WhenDigivolvingEffects)),
                i.buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Restrict(Restriction::WhenAttackingEffects)),
            ),
            None => (false, false, false),
        }
    }

    // [Main]: pick 1 opponent Digimon → ＜Security A. -1＞ + both suppressions; the Option placed.
    #[test]
    fn main_debuffs_and_places() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &OPP_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-CSD"])); // [CS] on field → the yellow colour waiver
        g.players[0].hand = vec!["BT23-094".into()];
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
        let (seca, no_dv, no_atk) = has_buffs(c, 10);
        assert!(seca, "＜Security A. -1＞ granted");
        assert!(no_dv, "[When Digivolving] suppressed");
        assert!(no_atk, "[When Attacking] suppressed");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-094")),
            "the Option placed in battle"
        );
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "the granted ＜Security A. -1＞ is live on the modifier read"
        );
    }

    // [Your Turn] ＜Delay＞: a [CS] Digimon attacks (a turn after placement) → trash the Option and
    // debuff the opponent Digimon.
    #[test]
    fn delay_debuffs_on_cs_attack() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &OPP_DIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-094"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, &["T-CSD"])); // the [CS] attacker
        g.players[1].battle.push(inst(10, &["T-OD"]));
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
            } else if d.prompt.label.as_ref() == Some(&TARGET_PICK) {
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
        let (seca, no_dv, no_atk) = has_buffs(c, 10);
        assert!(seca && no_dv && no_atk, "the full debuff payload landed");
    }

    // §15-7-4/-5: the opponent has no Digimon → the gate is still offered; answering yes really
    // trashes the Option (the §16-17 cost) and the payload is skipped.
    #[test]
    fn the_delay_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-094"]).with_effect_placement()); // placed a previous turn (lock clear)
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
        assert!(saw_gate, "the gate was offered with nothing to debuff");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid — the Option was trashed"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "BT23-094"));
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // A non-[CS] attacker never opens the ＜Delay＞ window.
    #[test]
    fn non_cs_attacker_no_gate() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-094"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-FILL"])); // NOT [CS]
        g.players[1].battle.push(inst(10, &["T-OD"]));
        g.players[1].security = vec![SecCard::down(("T-FILL".to_string()).into())];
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
            if d.prompt.label.as_ref() == Some(&DELAY_GATE) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !saw_gate,
            "a non-[CS] attacker doesn't trigger the ＜Delay＞"
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in battle"
        );
    }

    // [Security]: the payload "for the turn", then place this Option in battle.
    #[test]
    fn security_debuffs_and_places() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-OD"]));
        g.players[0].security = vec!["BT23-094".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-094")),
            "the Option was placed in the battle area"
        );
    }
}
