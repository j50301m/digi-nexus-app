//! BT6-026 Dragomon（ダゴモン） — Blue Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Aquabeast], Virus.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon with no
//!         digivolution cards to its owner's hand.
//! Inherited: (none)
//! Security: (none)
//!
//! `[When Digivolving]`: a labeled pick of 1 opponent Digimon that is BOTH level ≤4 AND has no
//! digivolution cards (`Filter::opponent_digimon().max_level(4).max_digivolution_cards(0)`), bounced
//! to its owner's hand (`Op::ReturnToHand`). Mandatory if a target exists; forced when exactly one.
//! `max_digivolution_cards(0)` = a freshly-played Digimon whose stack is just its top.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_026::RETURN_PROMPT;

fn when_digivolving_return(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_level(4)
            .max_digivolution_cards(0),
        false,
        &RETURN_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-026",
    name: "ダゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::AQUABEAST],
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
            "[When Digivolving] Return 1 of your opponent's level 4 or lower Digimon with no digivolution cards to its owner's hand.",
            "【進化時】進化元を持たないLv.4以下の相手のデジモン1体を手札に戻す。",
            "【進化時】將對方1隻Lv.4以下未持有進化元的數碼寶貝放回手牌。",
            "【进化时】将对方1只等级不高于Lv.4且没有进化源的数码宝贝放回到其手牌中。",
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

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV4_BARE: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn returns_lv4_bare_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE, &LV4_BARE, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].battle.push(stack_of(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT6-026".into()];
        // Two opponent Digimon: one eligible (Lv4 bare), one not (Lv5).
        g.players[1].battle.push(stack_of(10, &["T-LV4"]));
        g.players[1].battle.push(stack_of(11, &["T-LV5"]));
        let mut e = Engine::new(g, &reg);
        // Digivolve Dragomon onto the base ⇒ its [When Digivolving] prompts the return pick (a
        // labeled single-target pick still prompts,); answer with the only eligible iid 10.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv4 bare returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv5 untouched"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-LV4".to_string()),
            "returned to owner's hand"
        );
    }

    #[test]
    fn no_eligible_target_is_noop() {
        let reg = Registry::new(vec![&CARD, &BASE, &LV4_BARE, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].battle.push(stack_of(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT6-026".into()];
        // A Lv4 WITH a digivolution card (not eligible) and a Lv5 (not eligible).
        g.players[1].battle.push(stack_of(10, &["T-BASE", "T-LV4"])); // stack len 2 ⇒ has digi cards
        g.players[1].battle.push(stack_of(11, &["T-LV5"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv4-with-digi NOT returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv5 NOT returned"
        );
    }
}
