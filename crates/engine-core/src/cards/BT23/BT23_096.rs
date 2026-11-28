//! BT23-096 Comet Hammer（コメットハンマー） — Option / Black / play cost 5 / [CS].
//! [Effect]
//!   While you have a Digimon or Tamer with the [CS] trait on the field, you can ignore this card's
//!     color requirements.
//!   [Main] ＜De-Digivolve 4＞ 1 of your opponent's Digimon. Then, place this card in the battle area.
//!   [Your Turn] When one of your [CS] trait Digimon attacks, ＜Delay＞.
//!     ・＜De-Digivolve 4＞ 1 of your opponent's Digimon.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] ＜De-Digivolve 4＞ 1 of your opponent's Digimon. Then, place this card in
//!   the battle area.
//! Q&A: Q5384.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_096::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt23_096::DELAY_GATE;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt23_096::TRAIT_EXACT_1.matches(card)
}

/// effect[0] `[Main]` / effect[2] `[Security]`: ＜De-Digivolve 4＞ 1 opponent Digimon, then place
/// this Option in battle.
fn main_dedigivolve_place(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 4,
        });
    }
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// effect[1] `[Your Turn]` triggered ＜Delay＞: when your [CS] Digimon attacks, trash this Option to
/// ＜De-Digivolve 4＞ 1 opponent Digimon.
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
        d.is_digimon() && crate::card_query::catalog::bt23_096::TRAIT_EXACT_1.matches(&d)
    })
}

const DELAY_DEDIGIVOLVE_STAGES: EffectStage = EffectStage::If {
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
        // "by trashing this card" is optional (§15-7). §15-7-5: the target is read in the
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
            let cands = ctx.all_digimons(Filter::opponent_digimon());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &DEDIGIVOLVE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::DeDigivolve {
                iid: target,
                max: 4,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-096",
    name: "コメットハンマー",
    card_type: CardType::Option,
    colors: &[Color::Black],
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
                "[Main] ＜De-Digivolve 4＞ 1 of your opponent's Digimon. Then, place this card in the battle area.",
                "【メイン】相手のデジモン1体を≪退化4≫。その後、このカードをバトルエリアに置く。",
                "【主要】將對方1隻數碼寶貝《退化4》。之後，將這張卡片放置在戰鬥區。",
                "【主要】将对方的1只数码宝贝《退化4》。此后，将此卡牌置于战斗区。",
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
                "[Security] ＜De-Digivolve 4＞ 1 of your opponent's Digimon. Then, place this card in the battle area.",
                "【セキュリティ】相手のデジモン1体を≪退化4≫。その後、このカードをバトルエリアに置く。",
                "【安全區】將對方1隻數碼寶貝《退化4》。之後，將這張卡片放置在戰鬥區。",
                "【安防】将对方的1只数码宝贝《退化4》。此后，将此卡牌置于战斗区。",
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
                "[Your Turn] When one of your [CS] trait Digimon attacks, ＜Delay＞.・＜De-Digivolve 4＞ 1 of your opponent's Digimon.",
                "【自分のターン】特徴に「CS」を持つ自分のデジモンがアタックしたとき、≪ディレイ≫。・相手のデジモン1体を≪退化4≫。",
                "【我方回合】我方擁有「CS」特徵的數碼寶貝攻擊時，《延遲》。・將對方1隻數碼寶貝《退化4》。",
                "【我方的回合】我方拥有“CS”特征的数码宝贝进行攻击时，《延迟》。\n·将对方的1只数码宝贝《退化4》。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_dedigivolve_place(ctx),
        }),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &DELAY_DEDIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_dedigivolve_place(ctx),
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
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static BLACK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "ThreeMon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "FourMon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static L5: CardDef = CardDef {
        number: "T-L5",
        name: "FiveMon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: ＜De-Digivolve 4＞ strips the stack down to the Lv.3 (§16-12 stops at Lv.3), then the
    // Option is placed in battle.
    #[test]
    fn main_dedigivolves_and_places() {
        let reg = Registry::new(vec![&CARD, &BLACK, &L3, &L4, &L5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BLK"], false)); // §4-22 black field card
        g.players[0].hand = vec!["BT23-096".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-L3", "T-L4", "T-L5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target survives");
        assert_eq!(
            target.stack(),
            vec!["T-L3".to_string()],
            "de-digivolved down to the Lv.3"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-L4".to_string())
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-L5".to_string())
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-096")),
            "the Option placed in battle"
        );
    }

    // [Your Turn] ＜Delay＞: a [CS] Digimon attacks → trash the Option, ＜De-Digivolve 4＞ the target.
    #[test]
    fn delay_dedigivolves_on_cs_attack() {
        let reg = Registry::new(vec![&CARD, &CS_ATTACKER, &L3, &L4, &L5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-096"], false).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, &["T-CSA"], false)); // the [CS] attacker (DP 1000 — loses the battle)
        g.players[1]
            .battle
            .push(inst(10, &["T-L3", "T-L4", "T-L5"], true)); // suspended — legal target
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
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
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
                .any(|card| card.number() == &"BT23-096".to_string()),
            "the ＜Delay＞ trashed the Option"
        );
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target survives the battle");
        assert_eq!(
            target.stack(),
            vec!["T-L3".to_string()],
            "de-digivolved to the Lv.3 before the battle"
        );
    }

    // §15-7-4/-5: the opponent has no Digimon → the gate is still offered; answering yes really
    // trashes the Option (the §16-17 cost) and the ＜De-Digivolve＞ is skipped.
    #[test]
    fn the_delay_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &CS_ATTACKER, &L3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT23-096"], false).with_effect_placement()); // placed a previous turn
        g.players[0].battle.push(inst(2, &["T-CSA"], false));
        g.players[1].security = vec![SecCard::down(("T-L3".to_string()).into())];
        g.players[1].deck = vec!["T-L3".into()];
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
        assert!(
            saw_gate,
            "the gate was offered with nothing to de-digivolve"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT23-096".to_string()),
            "the cost was really paid — the Option was trashed"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Security]: ＜De-Digivolve 4＞ 1 opponent Digimon, then place this Option in the battle area.
    #[test]
    fn security_dedigivolves_and_places() {
        let reg = Registry::new(vec![&CARD, &L3, &L4, &L5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1]
            .battle
            .push(inst(1, &["T-L3", "T-L4", "T-L5"], false));
        g.players[0].security = vec!["BT23-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                _ => e.answer_choice(Answer::Iids(vec![1])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("target survives");
        assert_eq!(
            target.stack(),
            vec!["T-L3".to_string()],
            "de-digivolved down to the Lv.3"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-096")),
            "the Option was placed in the battle area"
        );
    }
}
