//! BT23-091 Wolkenapalm（ヴォルケナパーム） — Option / Red / play cost 5 / [CS].
//! [Effect]
//!   While you have a Digimon or Tamer with the [CS] trait on the field, you can ignore this
//!     card's color requirements.
//!   [Main] Delete 1 of your opponent's Digimon with the lowest DP. Then, place this card in the
//!     battle area.
//!   [Your Turn] When one of your [CS] trait Digimon attacks, ＜Delay＞.
//!     ・Delete 1 of your opponent's Digimon with the lowest DP.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Delete 1 of your opponent's Digimon with the lowest DP. Then, place this
//!   card in the battle area.
//! Q&A: Q5364.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_091::DELAY_GATE;
use crate::decision::prompt::catalog::bt23_091::DELETE_PICK;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt23_091::TRAIT_EXACT_1.matches(card)
}

/// "Delete 1 of your opponent's Digimon with the lowest DP" — effective DP (§2-5); a single lowest
/// is auto-taken, a tie is a labeled pick; an empty board fizzles (no op).
fn delete_lowest_op(ctx: &Ctx) -> Result<Option<Op>, NeedDecision> {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
    if !min_dp.exists() {
        return Ok(None);
    }
    let cands: Vec<Iid> = opps
        .into_iter()
        .filter(|iid| ctx.dp(iid) == min_dp)
        .collect();
    if let [only] = cands.as_slice() {
        return Ok(Some(Op::Delete { iid: only.clone() }));
    }
    Ok(ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
        .map(|iid| Op::Delete { iid: iid.clone() }))
}

/// `[Main]` / `[Security]`: delete 1 opponent lowest-DP Digimon, then place this Option in battle.
fn main_delete_place(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(del) = delete_lowest_op(ctx)? {
        ops.push(del);
    }
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// `[Your Turn]` triggered ＜Delay＞: one of your [CS] Digimon attacks → trash this Option, then
/// delete 1 opponent lowest-DP Digimon.
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    top_card_def(ctx.game, ctx.registry, attacker).is_some_and(|d| {
        d.is_digimon() && crate::card_query::catalog::bt23_091::TRAIT_EXACT_1.matches(&d)
    })
}

const DELAY_DELETE_STAGES: EffectStage = EffectStage::If {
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
        // §15-7-5: the delete's targets are read in the continuation; the §16-17 trash cost is always
        // payable, so the gate is offered whenever the same-turn lock is clear.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            if let Some(del) = delete_lowest_op(ctx)? {
                ops.push(del);
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-091",
    name: "ヴォルケナパーム",
    card_type: CardType::Option,
    colors: &[Color::Red],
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
                "[Main] Delete 1 of your opponent's Digimon with the lowest DP. Then, place this card in the battle area.",
                "【メイン】最もDPの低い相手のデジモン1体を消滅させる。その後、このカードをバトルエリアに置く。",
                "【主要】消滅對方1隻DP值最低的數碼寶貝。之後，將這張卡片放置在戰鬥區。",
                "【主要】消灭对方1只DP最低的数码宝贝。此后，将此卡牌置于战斗区。",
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
                "[Security] Delete 1 of your opponent's Digimon with the lowest DP. Then, place this card in the battle area.",
                "【セキュリティ】最もDPの低い相手のデジモン1体を消滅させる。その後、このカードをバトルエリアに置く。",
                "【安全區】消滅對方1隻DP值最低的數碼寶貝。之後，將這張卡片放置在戰鬥區。",
                "【安防】消灭对方1只DP最低的数码宝贝。此后，将此卡牌置于战斗区。",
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
                "[Your Turn] When one of your [CS] trait Digimon attacks, ＜Delay＞.・Delete 1 of your opponent's Digimon with the lowest DP.",
                "【自分のターン】特徴に「CS」を持つ自分のデジモンがアタックしたとき、≪ディレイ≫。・最もDPの低い相手のデジモン1体を消滅させる。",
                "【我方回合】我方擁有「CS」特徵的數碼寶貝攻擊時，《延遲》。・消滅對方1隻DP值最低的數碼寶貝。",
                "【我方的回合】当我方拥有“CS”特征的数码宝贝进行攻击时，《延迟》。\n·消灭对方1只DP最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete_place(ctx),
        }),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &DELAY_DELETE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_delete_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [CS] field Digimon: the colour waiver + the ＜Delay＞ attacker.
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
    static OPP_LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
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
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: with the [CS] waiver, delete the single lowest-DP opponent Digimon (auto — no pick),
    // then place the Option in battle (§16-17 entered_turn recorded).
    #[test]
    fn main_deletes_lowest_and_places() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-CSD"])); // [CS] on field → the red colour waiver
        g.players[0].hand = vec!["BT23-091".into()];
        g.players[1].battle.push(inst(10, &["T-LOW"]));
        g.players[1].battle.push(inst(11, &["T-HIGH"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-DP Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the higher-DP one stayed"
        );
        let opt = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT23-091"))
            .expect("the Option in the battle area");
        assert_eq!(opt.entered_turn, 3, "§16-17: the placing turn is recorded");
    }

    // [Your Turn] ＜Delay＞: a [CS] Digimon attacks (a turn after placement) → trash the Option,
    // delete the opponent's lowest-DP Digimon.
    #[test]
    fn delay_deletes_on_cs_attack() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &OPP_LOW, &OPP_HIGH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-091"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, &["T-CSD"])); // the [CS] attacker
        g.players[1].battle.push(inst(10, &["T-LOW"]));
        g.players[1].battle.push(inst(11, &["T-HIGH"]));
        g.players[1].security = vec![SecCard::down(("T-FILL".to_string()).into())]; // the checked card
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
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "BT23-091"));
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-DP Digimon deleted"
        );
    }

    // §15-7-4/-5: the opponent has no Digimon → the gate is still offered; answering yes really
    // trashes the Option (the §16-17 cost) and the delete clause is simply skipped.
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
            .push(inst(1, &["BT23-091"]).with_effect_placement()); // placed a previous turn (lock clear)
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
        assert!(saw_gate, "the gate was offered with nothing to delete");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid — the Option was trashed"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "BT23-091"));
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // §16-17 same-turn lock: an Option placed THIS turn can't be trashed by the trigger.
    #[test]
    fn delay_locked_on_placement_turn() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &OPP_LOW, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        let mut opt = inst(1, &["BT23-091"]).with_effect_placement();
        opt.entered_turn = 4; // placed THIS turn
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, &["T-CSD"]));
        g.players[1].battle.push(inst(10, &["T-LOW"]));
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
            if d.prompt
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
            "the ＜Delay＞ is locked on its placement turn (§16-17)"
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in battle"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no delete happened"
        );
    }

    // [Security]: the same body — delete the lowest-DP Digimon of the checking player's opponent
    // (the ATTACKER's side), then place the Option in the OWNER's battle area.
    #[test]
    fn security_deletes_and_places() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks p0
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5; // p0-view axis: p1 acts
        g.next_iid = 50;
        g.players[0].security = vec![SecCard::down(("BT23-091".to_string()).into())];
        g.players[1].battle.push(inst(10, &["T-HIGH"])); // the attacker (also the lowest-DP target?)
        g.players[1].battle.push(inst(11, &["T-LOW"])); // the lowest-DP Digimon on the attacker's side
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the attacker's lowest-DP Digimon deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-091")),
            "the security Option placed in the OWNER's battle area"
        );
    }
}
