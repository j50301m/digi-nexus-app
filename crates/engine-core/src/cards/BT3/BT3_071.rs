//! BT3-071 MetalMamemon（メタルマメモン） — Black Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Cyborg], Data.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//!         [When Digivolving] Return 1 level 7 Digimon card with [Virus] in its attribute from your
//!         trash to your hand.
//! Inherited: (none)
//! Security: (none)
//!
//! Japanese text permits declining the return (§15-9-2); the English printing omits "may".

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_071::RETURN_PICK;

/// "1 level 7 Digimon card with [Virus] in its attribute" — the return-candidate predicate.
fn virus_lv7(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(7)
        && crate::card_query::catalog::bt3_071::TRAIT_EXACT_1.matches(&d)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(virus_lv7))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((idx, _)) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
        .first()
        .and_then(|&j| cands.get(j))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![*idx],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-071",
    name: "メタルマメモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    properties: &[Property::Reboot],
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
            "[When Digivolving] Return 1 level 7 Digimon card with [Virus] in its attribute from your trash to your hand.",
            "【進化時】自分のトラッシュから、特徴に「ウィルス種」を持つLv.7のデジモンカード1枚を手札に戻せる。",
            "【進化時】從我方廢卡區中，可將1張擁有「病毒種」特徵的Lv.7數碼寶貝卡放回手牌。",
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
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A level-7 Virus Digimon in the trash — the eligible return target.
    static VIRUS7: CardDef = CardDef {
        number: "T-V7",
        name: "Virus7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        attribute: Attribute::Virus,
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(16),
        ..CardDef::EMPTY
    };
    // A level-7 Vaccine Digimon — NOT eligible (wrong attribute).
    static VACCINE7: CardDef = CardDef {
        number: "T-VAC7",
        name: "Vaccine7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(16),
        ..CardDef::EMPTY
    };

    #[test]
    fn optional_return_can_be_declined_after_digivolving() {
        let reg = Registry::new(vec![&CARD, &BASE, &VIRUS7, &VACCINE7]);
        for owner in [0, 1] {
            for count in [0, 1, 2] {
                let mut game = Game::new();
                game.turn = owner;
                game.phase = Phase::Main;
                game.turn_count = 2;
                game.memory = if owner == 0 { 5 } else { -5 };
                game.next_iid = 30;
                game.players[owner].battle.push(inst(1, &[BASE.number]));
                game.players[owner].hand = vec![CARD.number.into()];
                game.players[owner].deck = vec![BASE.number.into(); 4];
                game.players[owner].trash = vec![VIRUS7.number.into(); count];
                game.players[owner].trash.push(VACCINE7.number.into());
                let mut engine = Engine::new(game, &reg);
                let result = engine.act(Action::Digivolve {
                    player: owner,
                    hand_idx: 0,
                    target: 1,
                });
                if count == 0 {
                    assert_eq!(result, StepResult::Idle);
                    assert_eq!(engine.committed().players[owner].trash.len(), 1);
                    continue;
                }
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(engine.decision().unwrap().chooser, owner);
                let tape = serde_json::to_string(&engine.snapshot()).unwrap();
                let mut declined = Engine::restore(serde_json::from_str(&tape).unwrap(), &reg);
                assert_eq!(declined.decision(), engine.decision());
                assert_eq!(declined.resume(Answer::Indices(vec![])), StepResult::Idle);
                assert_eq!(declined.committed().players[owner].trash.len(), count + 1);
                assert_eq!(declined.committed().players[owner].hand.len(), 1);
                assert_eq!(declined.committed().memory, if owner == 0 { 2 } else { -2 });
                assert_eq!(engine.resume(Answer::Indices(vec![0])), StepResult::Idle);
                assert_eq!(engine.committed().players[owner].trash.len(), count);
                assert!(
                    engine.committed().players[owner]
                        .hand
                        .iter()
                        .any(|card| card.number() == VIRUS7.number)
                );
            }
        }
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_reboot() {
        let reg = Registry::new(vec![&CARD, &BASE, &VIRUS7, &VACCINE7]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT3-071"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
    }

    // [When Digivolving]: a level-7 Virus card in trash is returned to hand; the Vaccine one is not.
    #[test]
    fn when_digivolving_returns_virus_lv7() {
        let reg = Registry::new(vec![&CARD, &BASE, &VIRUS7, &VACCINE7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT3-071".into()];
        g.players[0].deck = vec!["T-BASE".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-VAC7".into(), "T-V7".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Choose the eligible card; returning it is optional.
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-V7".to_string()),
            "the Virus Lv.7 returned to hand"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-VAC7".to_string()),
            "the Vaccine Lv.7 stayed in trash"
        );
    }

    // [When Digivolving]: no eligible card in trash → no decision, no-op.
    #[test]
    fn when_digivolving_no_candidate_is_noop() {
        let reg = Registry::new(vec![&CARD, &BASE, &VIRUS7, &VACCINE7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT3-071".into()];
        g.players[0].deck = vec!["T-BASE".into()];
        g.players[0].trash = vec!["T-VAC7".into()]; // only the wrong-attribute card
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle,
            "no eligible Virus Lv.7 → no decision"
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-VAC7".to_string())
        );
    }
}
