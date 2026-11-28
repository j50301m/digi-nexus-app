//! BT9-073 Sangloupmon（サングルゥモン） — Purple Digimon, Lv.4, DP 5000, play cost 5, Champion, [Dark Animal], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [When Attacking] This Digimon may digivolve into a Digimon card with [Undead] or
//!         [Dark Animal] in its traits from your trash for its digivolution cost.
//! Security: (none)
//!
//! References: Q1864, Q1866.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_073::DIGIVOLVE_PICK;

/// "[Undead] or [Dark Animal] in its traits" (the §A7 rule-trait view).
fn undead_or_dark_animal(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt9_073::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt9_073::TRAIT_EXACT_2.matches(&d)
}

fn inherited_when_attacking_digivolve_from_trash(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // A trash Digimon card with [Undead] or [Dark Animal] whose printed line accepts the carrier
    // (Q1866: the digivolution requirements are NOT ignored).
    let trash: Vec<CardId> = ctx.game.trash(p).to_vec();
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt9_073::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| undead_or_dark_animal(d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands
        .iter()
        .filter_map(|&i| trash.get(i).cloned())
        .collect();
    let Some(&j) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&trash_index) = cands.get(j) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
        controller: ctx.controller,
        target: me,
        trash_index,
        payment: Payment::PrintedCost { discount: 0 }, // "for its digivolution cost"
        requirements: crate::effect_evolution::catalog::bt9_073::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-073",
    name: "サングルゥモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] This Digimon may digivolve into a Digimon card with [Undead] or [Dark Animal] in its traits from your trash for its digivolution cost.",
            "【アタック時】このデジモンを、自分のトラッシュの特徴に「アンデッド型」か「魔獣型」を持つデジモンカード1枚に進化コストを支払って進化できる。",
            "【攻擊時】此數碼寶貝，可以耗費進化消耗值進化成我方廢卡區中1張擁有「不死型」或「魔獸型」特徵的數碼寶貝卡。",
            "【攻击时】可以支付进化费用，将此数码宝贝进化成我方废弃区中1张拥有“不死型”或“魔兽型”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_when_attacking_digivolve_from_trash(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dark Animal]-trait Lv.5 Digimon that accepts a Lv.4 source for cost 2.
    static DA5: CardDef = CardDef {
        number: "T-DA5",
        name: "Darkanimalmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.4 carrier the inherited box rides.
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lvfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // inherited [When Attacking]: digivolve the Lv.4 carrier into a [Dark Animal] trash card (cost 2).
    #[test]
    fn inherited_digivolves_from_trash_for_printed_cost() {
        let reg = Registry::new(vec![&CARD, &DA5, &LV4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT9-073", "T-LV4"])); // Lv.4 carrier over buried Sangloupmon
        g.players[0].trash = vec!["T-DA5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let before = crate::memory_from(&g, 0);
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
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-DA5"),
            "digivolved into the trash [Dark Animal] card"
        );
        assert_eq!(
            before - crate::memory_from(c, 0),
            2,
            "paid the printed digivolve cost (2)"
        );
    }

    // Q1866: the requirements are NOT ignored. With both trash cards present, the one whose only
    // line wants a GREEN Lv.4 is not offered and the accepting one is what lands.
    #[test]
    fn a_source_the_printed_line_rejects_is_not_offered() {
        static DA5_GREEN_LINE: CardDef = CardDef {
            number: "T-DA5G",
            name: "Darkanimalgreenmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::DARK_ANIMAL],
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(4),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DA5_GREEN_LINE, &DA5, &LV4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT9-073", "T-LV4"]));
        g.players[0].trash = vec!["T-DA5G".into(), "T-DA5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let before = crate::memory_from(&g, 0);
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
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-DA5".to_string()],
                        "the green-line [Dark Animal] is not a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-DA5"),
            "the accepted [Dark Animal] is the one that landed"
        );
        assert_eq!(
            c.players[0].trash,
            ["T-DA5G"],
            "the rejected card stayed in the trash"
        );
        assert_eq!(
            before - crate::memory_from(c, 0),
            2,
            "paid the accepted line's printed cost"
        );
    }

    // inherited [When Attacking]: no req-meeting trash card → the gate is never offered.
    #[test]
    fn inherited_no_offer_without_valid_target() {
        let reg = Registry::new(vec![&CARD, &LV4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT9-073", "T-LV4"]));
        g.players[0].trash = vec!["T-FILL".into()]; // not a trait Digimon
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            assert!(
                !matches!(kind, DecisionKind::YesNo),
                "no gate without a valid trash target"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-LV4"),
            "the carrier did not digivolve"
        );
    }
}
