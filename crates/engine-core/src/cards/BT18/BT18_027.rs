//! BT18-027 Mermaimon（マーメイモン） — Digimon / Blue / Lv.5 / DP 8000 / play 8 / digivolve Blue 3 from Lv.4 /
//!   Ultimate / Data / [Aquabeast].
//! [Effect] [When Attacking] You may play 1 blue level 3 Digimon card or 1 Tamer card from this
//!   Digimon's digivolution cards without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2951 — this `[When Attacking]` plays a blue level 3 Digimon card, OR a Tamer card (one of the
//!   two — an OR over the union {blue Lv.3 Digimon} ∪ {any Tamer} among this Digimon's digivolution
//!   cards).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_027::PLAY_GATE;
use crate::decision::prompt::catalog::bt18_027::PLAY_PICK;

/// An under-card eligible for this effect: a blue Lv.3 Digimon card OR a Tamer card.
fn blue_lv3_digimon_or_tamer(d: LiveCard<'_>) -> bool {
    let blue_lv3_digimon = d.is_digimon_card()
        && d.printed_colors().contains(&Color::Blue)
        && d.printed_level().equal_to(3);
    blue_lv3_digimon || d.printed_card_type() == CardType::Tamer
}

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let accept = |d: LiveCard<'_>| blue_lv3_digimon_or_tamer(d);
    if !any_under_card(ctx, me.clone(), accept) {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_cards_where_prompt(&me, accept, 1, 1, &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let stack_index = card.position();
        let is_tamer = ctx
            .game
            .instance(&card.host())
            .and_then(|inst| inst.under(ctx.registry, stack_index))
            .is_some_and(|d| d.printed_card_type() == CardType::Tamer);
        let op = if is_tamer {
            Op::PlayUnderCardAsTamer {
                card,
                payment: Payment::WithoutPaying,
            }
        } else {
            Op::PlayUnderCardAsDigimon {
                card,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            }
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-027",
    name: "マーメイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUABEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] You may play 1 blue level 3 Digimon card or 1 Tamer card from this Digimon's digivolution cards without paying the cost.",
            "【アタック時】このデジモンの進化元から、青のLv.3のデジモンカード1枚かテイマーカード1枚をコストを支払わずに登場できる。",
            "【攻擊時】從此數碼寶貝的進化元中，1張藍色Lv.3的數碼寶貝卡或1張馴獸師卡不需耗費消耗值即可登場。",
            "【攻击时】可以从此数码宝贝的进化源中，不支付费用登场1张Lv.3的蓝色数码宝贝卡牌或1张驯兽师卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_LV3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_LV3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: a blue Lv.3 Digimon under-card is played as a new Digimon for free. (A red Lv.3
    // is NOT a candidate.)
    #[test]
    fn plays_blue_lv3_under_card_as_digimon() {
        let reg = Registry::new(vec![&CARD, &BLUE_LV3, &RED_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        // Mermaimon with a blue Lv.3 + a red Lv.3 under-card; only the blue is eligible.
        g.players[0]
            .battle
            .push(inst(1, &["T-R3", "T-B3", "BT18-027"]));
        g.players[1].battle.push(inst(30, &["T-R3"])); // an opponent to attack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut saw_options = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    saw_options = options.len();
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            saw_options, 1,
            "only the blue Lv.3 under-card is a candidate (red excluded)"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-B3")),
            "the blue Lv.3 under-card was played as a new Digimon"
        );
    }

    // [When Attacking]: a Tamer under-card is played as a Tamer instance (Q2951 OR branch).
    #[test]
    fn plays_tamer_under_card_as_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &RED_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-TM", "BT18-027"])); // a Tamer under-card
        g.players[1].battle.push(inst(30, &["T-R3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
        // The Tamer entered as a Tamer instance (its top is the Tamer card).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-TM")),
            "the Tamer under-card was played as a Tamer instance"
        );
    }

    // [When Attacking]: declining the gate plays nothing.
    #[test]
    fn declining_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &BLUE_LV3, &RED_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B3", "BT18-027"]));
        g.players[1].battle.push(inst(30, &["T-R3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid != 1),
            "nothing was played (declined)"
        );
    }
}
