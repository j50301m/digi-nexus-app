//! EX2-014 IceDevimon（アイスデビモン） — Digimon / Blue / Lv.4 / DP 4000 / play 4 /
//!   digivolve Blue 2 from Lv.3 / Champion / Virus / [Fallen Angel].
//! [Effect] [When Attacking] Return 1 of your opponent's level 4 or lower Digimon with no
//!   digivolution cards to its owner's hand.
//! [Inherited] (none)
//! [Security] (none)
//!
//! `[When Attacking]` (`When::WhenAttacking` + `ActiveAt::Top`): a MANDATORY single-target bounce —
//! candidates = opponent field Digimon that are Lv.≤4 AND have NO digivolution cards
//! (`Filter::opponent_digimon().max_level(4).max_digivolution_cards(0)`). Return via
//! `Op::ReturnToHand` (§4-7-8: a bare top with no under-cards, so nothing extra is trashed). No valid
//! target ⇒ no-op (the pick returns `None`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_014::BOUNCE_PICK;

fn when_attacking_bounce(ctx: &Ctx) -> RunResult {
    let filter = Filter::opponent_digimon()
        .max_level(4)
        .max_digivolution_cards(0);
    Ok(
        match ctx.pick_digimon_prompt(filter, false, &BOUNCE_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX2-014",
    name: "アイスデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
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
            "[When Attacking] Return 1 of your opponent's level 4 or lower Digimon with no digivolution cards to its owner's hand.",
            "【アタック時】進化元を持たないLv.4以下の相手のデジモン1体を手札に戻す。",
            "【攻擊時】將對方1隻Lv.4以下未持有進化元的數碼寶貝放回手牌。",
            "【攻击时】将对方1只没有进化源的等级不高于Lv.4的数码宝贝放回到其手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_bounce(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV3_BARE: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV5_BARE: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &LV3_BARE, &LV5_BARE, &UNDER, &FILLER])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["EX2-014"])];
        g.players[1].security = vec!["T-FILL".into()];
        g
    }

    // A bare Lv.3 (no under-cards) is returned to hand.
    #[test]
    fn bounces_bare_low_level() {
        let reg = reg();
        let mut g = base();
        g.players[1].battle = vec![inst(10, &["T-LV3"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10), "returned");
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-LV3"),
            "back in hand"
        );
    }

    // A Lv.5 or a Digimon WITH digivolution cards is not a legal target.
    #[test]
    fn ignores_high_level_and_those_with_digivolution_cards() {
        let reg = reg();
        let mut g = base();
        g.players[1].battle = vec![inst(10, &["T-LV5"]), inst(11, &["T-UND", "T-LV3"])];
        let mut e = Engine::new(g, &reg);
        let mut offered = 0;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { options, .. } => {
                    offered = options.len();
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // Neither iid qualifies ⇒ no ChooseDigimon prompt at all.
        assert_eq!(offered, 0, "no legal bounce target");
        let c = e.committed();
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }
}
