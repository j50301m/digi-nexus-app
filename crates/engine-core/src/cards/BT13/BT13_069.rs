//! BT13-069 KingSukamon（スカモン大王） — Digimon / Black·Yellow / Lv.5 / DP 6000 / play 6 / digivolve
//!   Black·Yellow Lv.4 cost 4 · [Special Digivolution Condition] 3 from Lv.4 w/[Sukamon] in name.
//! Traits: Mutant · Form Ultimate · Attribute Virus
//! [Effect] [When Attacking] You may play 1 level 4 or lower Digimon card with [Sukamon] in its name
//!   from your hand without paying the cost.
//! [Inherited] [All Turns] When this Digimon would be deleted, by deleting 1 other Digimon with
//!   [Sukamon] in its name, prevent that deletion.
//! [Security] (none)
//! Q&A: Q2309 the inherited prevent MAY delete an OPPONENT's [Sukamon]. Q2310 §15-14-1: each "would"
//!   immediate activates only once until the 1st resolves (engine OPT key).
//!
//! - digivolve: printed Black·Yellow Lv.4 cost 4 line + the special "3 from Lv.4 w/[Sukamon] in
//!   name" line (cost 3, `name: Some("スカモン")` contains/alias-aware).
//! - `[When Attacking]`: an optional "you may play 1 Lv≤4 [Sukamon] from hand free" — labeled yes/no
//!   gate then a mandatory labeled pick (skipped when no candidate).
//! - inherited `[All Turns]` self-prevent: the shared BT13-065 `sukamon_would_be_deleted_prevent`.

use crate::card_query::catalog::bt13_069 as query;
use crate::cards::card_bt13_065::SUKAMON_WOULD_BE_DELETED_PREVENT_STAGES;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_069::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_069::PLAY_PICK;

fn when_attacking_play_sukamon(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.is_digimon_card() && d.matches_name(&query::PRINTED_1) && d.is_level_at_most(4)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-069",
    name: "スカモン大王",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] 3 from a Lv.4 w/[Sukamon] in name.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("スカモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may play 1 level 4 or lower Digimon card with [Sukamon] in its name from your hand without paying the cost.",
                "【アタック時】自分の手札から、名称に「スカモン」を含むLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】從我方手牌中，1張名稱包含「大便獸」Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】可以从我方的手牌中，不支付费用登场1张名称中包含“大便兽”且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would be deleted, by deleting 1 other Digimon with [Sukamon] in its name, prevent that deletion.",
                "【お互いのターン】このデジモンが消滅するとき、名称に「スカモン」を含む他のデジモン1体を消滅させることで、消滅しない。",
                "【雙方回合】此數碼寶貝將消滅時，消滅1隻其他名稱包含「大便獸」的數碼寶貝，即不會消滅。",
                "【双方的回合】当此数码宝贝将要被消灭时，可消灭另1只名称中包含“大便兽”的数码宝贝，并使此数码宝贝不会被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_play_sukamon(ctx),
            },
        ),
        Effect::staged(
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &SUKAMON_WOULD_BE_DELETED_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SUKAMON: CardDef = CardDef {
        number: "T-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_sukamon_digivolve_line() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("スカモン") && r.cost == 3)
        );
    }

    // [When Attacking]: play a Lv.4 [Sukamon] from hand for free.
    #[test]
    fn when_attacking_plays_lv4_sukamon_free() {
        let reg = Registry::new(vec![&CARD, &SUKAMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-069"])); // the attacker
        g.players[0].hand = vec!["T-SUKA".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-SUKA")),
            "a Lv.4 [Sukamon] was played free when attacking"
        );
    }

    // Inherited [All Turns]: an effect delete is prevented by deleting another [Sukamon].
    #[test]
    fn inherited_prevents_by_deleting_another_sukamon() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SUKAMON, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-069", "T-CAR"])); // KingSukamon buried
        g.players[0].battle.push(inst(2, &["T-SUKA"])); // the prevent cost
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && !options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier survived (prevented)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other [Sukamon] was deleted (cost)"
        );
    }
}
