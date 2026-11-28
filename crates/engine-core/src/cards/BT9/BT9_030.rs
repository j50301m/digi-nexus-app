//! BT9-030 MetalPiranimon（メタルピラニモン） — Blue Digimon, Lv.6, DP 11000, play cost 11, Mega, [Aquatic]/[X Antibody],
//! Virus.
//! Digivolve: Blue Lv.5: Cost 3.
//! Effect: [When Attacking] You may play 1 Digimon card with [Piranimon] in its name from this
//!         Digimon's digivolution cards without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §2-3-1-3.

use crate::card_query::catalog::bt9_030 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_030::PLAY_GATE;
use crate::decision::prompt::catalog::bt9_030::PLAY_PICK;

fn when_attacking_play_piranimon(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // Under-cards that are a Digimon with [Piranimon] in its name (contains, alias-aware).
    let cands: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| {
            d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_1.matches(d)
        })
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    // Optional "you may" — gated yes/no first (skip the whole clause if no eligible under-card).
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-030",
    name: "メタルピラニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUATIC, crate::TypeTrait::X_ANTIBODY],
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
            "[When Attacking] You may play 1 Digimon card with [Piranimon] in its name from this Digimon’s digivolution cards without paying its memory cost.",
            "【アタック時】このデジモンの進化元から、名称に「ピラニモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
            "【攻擊時】從此數碼寶貝的進化元，1張名稱包含「食人魚獸」的數碼寶貝卡不需耗費消耗值即可登場。",
            "【攻击时】可以从此数码宝贝的进化源中，不支付费用登场1张名称中包含“水虎鱼兽”的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_play_piranimon(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PIRANIMON: CardDef = CardDef {
        number: "T-PIR",
        name: "ピラニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static PLAIN_BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: a [Piranimon] under-card is played for free as a fresh Digimon.
    #[test]
    fn when_attacking_plays_piranimon_from_under() {
        let reg = Registry::new(vec![&CARD, &PIRANIMON, &PLAIN_BASE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        // MetalPiranimon over [Piranimon] (stack_index 0) over a plain base (stack_index ... ).
        g.players[0]
            .battle
            .push(stack_of(1, &["T-PIR", "T-BASE", "BT9-030"]));
        g.players[1].security = vec!["T-FILL".into()];
        let before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let i = options.iter().position(|c| c == "T-PIR").unwrap();
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let after = c.players[0].battle.len();
        assert_eq!(
            after,
            before + 1,
            "a new Digimon (Piranimon) entered from under"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-PIR")),
            "the played Piranimon is its own instance"
        );
    }

    // No [Piranimon] under-card → the gate is never offered.
    #[test]
    fn no_piranimon_under_no_offer() {
        let reg = Registry::new(vec![&CARD, &PLAIN_BASE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "BT9-030"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            assert!(
                !matches!(kind, DecisionKind::YesNo),
                "no play gate without a Piranimon under-card"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(e.committed().players[0].battle.len(), 1, "no extra Digimon");
    }
}
