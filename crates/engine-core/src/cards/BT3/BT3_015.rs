//! BT3-015 MetalGreymon（メタルグレイモン） — Red Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Cyborg], Virus.
//! Digivolve: Red Lv.4: Cost 3.
//! Effect: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and survives
//!         the battle, it performs any security checks it normally would.)
//!         [When Digivolving] You may return 1 level 7 Digimon card with [Virus] in its attribute
//!         from your trash to your hand.
//! Inherited: (none)
//! Security: (none)
//!
//! - printed ＜Piercing＞ icon (`properties: &[Property::Piercing]`, §16-7).
//! - `[When Digivolving]` "you may return 1 …" (ST21-01 idiom): a single optional pick → labeled
//!   yes/no gate FIRST, then a mandatory labeled pick of 1 Lv.7 Virus Digimon card from trash →
//!   `Op::MoveToHand{Trash}`. No candidate ⇒ the whole optional step skips silently.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_015::RETURN_GATE;
use crate::decision::prompt::catalog::bt3_015::RETURN_PICK;

fn when_digivolving_return(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let matching: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_level().equal_to(7)
                    && crate::card_query::catalog::bt3_015::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if matching.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "you may" gate first.
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let options: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
        let chosen = ctx.pick_from_cards_prompt(options, 1, 1, &RETURN_PICK)?;
        let indices: Vec<usize> = chosen
            .iter()
            .filter_map(|&j| matching.get(j).map(|(i, _)| *i))
            .collect();
        if indices.is_empty() {
            return Ok(Outcome::Nothing);
        }
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-015",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Piercing],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may return 1 level 7 Digimon card with [Virus] in its attribute from your trash to your hand.",
            "【進化時】自分のトラッシュから、特徴に「ウィルス種」を持つLv.7のデジモンカード1枚を手札に戻せる。",
            "【進化時】從我方廢卡區中，可將1張擁有「病毒種」特徵的Lv.7數碼寶貝放卡回手牌。",
            "【进化时】可以从我方的废弃区中，将1张拥有“病毒种”特征的Lv.7数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_return(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The red Lv.4 MetalGreymon digivolves from.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static VIRUS7: CardDef = CardDef {
        number: "T-V7",
        name: "Virus7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Virus,
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static VACCINE7: CardDef = CardDef {
        number: "T-VAC7",
        name: "Vaccine7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Filler",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolving_returns_a_lv7_virus_from_trash() {
        let reg = Registry::new(vec![&CARD, &BASE, &VIRUS7, &VACCINE7, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["T-BASE"])); // digivolve base
        g.players[0].hand = vec!["BT3-015".into()];
        g.players[0].deck = vec!["T-F".into()]; // §8-1-3 bonus draw source
        // Only the Lv.7 Virus is a candidate; the Lv.7 Vaccine is not.
        g.players[0].trash = vec!["T-VAC7".into(), "T-V7".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            target: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 1, "only the Lv.7 Virus is eligible");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-V7".to_string()),
            "Lv.7 Virus returned to hand"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-VAC7".to_string()),
            "the Vaccine stayed in trash"
        );
    }

    #[test]
    fn declining_returns_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &VIRUS7, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT3-015".into()];
        g.players[0].deck = vec!["T-F".into()];
        g.players[0].trash = vec!["T-V7".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            target: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-V7".to_string()),
            "stayed in trash"
        );
    }
}
