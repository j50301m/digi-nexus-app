//! ST10-01 Nyaromon（ニャロモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser].
//! Digivolve: (Digi-Egg — none)
//! Effect: (none)
//! Inherited: [When Attacking] If you have a yellow Digimon in play, ＜Draw 1＞. (Draw 1 card from
//!            your deck.) If you do, trash 1 card in your hand.
//! Security: (none)
//!
//! The inherited `[When Attacking]` gates the shared `draw_one_then_trash_one` body on "you have a
//! yellow Digimon in play". "If you do, trash 1" is conditional on the draw happening, so an empty
//! deck (no draw) ⇒ no trash either.

use crate::cards::prelude::*;

fn inherited_draw_then_trash(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::your_digimon().color(Color::Yellow))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, applied| {
            if applied.count(0) == 0 {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(trash_one_in_hand(ctx)?))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST10-01",
    name: "ニャロモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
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
            "[When Attacking] If you have a yellow Digimon in play, ＜Draw 1＞. (Draw 1 card from your deck.) If you do, trash 1 card in your hand.",
            "【アタック時】黄の自分のデジモンがいるとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。そうしたとき、自分の手札を1枚破棄する。",
            "【攻擊時】場上存在我方黃色數碼寶貝時，《1抽》（從我方的卡組中抽取1張卡片）。同時，廢除我方1張手牌。",
            "【攻击时】当我方的场上存在黄色数码宝贝时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。那样做时，丢弃我方的1张手牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_draw_then_trash(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Lv.3 carrier with Nyaromon as its bottom digivolution card.
    static CARRIER: CardDef = CardDef {
        number: "T-CARRIER",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURPLE: CardDef = CardDef {
        number: "T-PURPLE",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HANDC: CardDef = CardDef {
        number: "T-HAND",
        name: "Handmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static DRAWC: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &CARRIER, &PURPLE, &HANDC, &DRAWC])
    }

    #[test]
    fn attacking_with_a_yellow_in_play_draws_then_trashes() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Carrier (yellow) with Nyaromon as a digivolution card; the carrier IS the yellow Digimon.
        g.players[0]
            .battle
            .push(stack_of(1, &["ST10-01", "T-CARRIER"]));
        g.players[0].hand = vec!["T-HAND".into()];
        g.players[0].deck = vec!["T-DRAW".into()];
        g.players[1].security = vec!["T-PURPLE".into()]; // so attacking the player doesn't end it
        let mut e = Engine::new(g, &reg);
        // Attack the player → [When Attacking] fires: draw T-DRAW, then trash 1 (choice of the
        // current hand card T-HAND or the just-drawn T-DRAW).
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // Trash the original hand card (candidate index 0 = T-HAND).
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-DRAW")); // drew, then kept the drawn card
        assert!(c.players[0].trash.iter().any(|x| x == "T-HAND")); // trashed the original
        assert!(c.players[0].deck.is_empty()); // the deck card was drawn
    }

    #[test]
    fn no_actual_draw_keeps_the_existing_hand() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST10-01", "T-CARRIER"]));
        g.players[0].hand = vec!["T-HAND".into()];
        g.players[1].security = vec!["T-PURPLE".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand, vec!["T-HAND".to_string()]);
        assert_eq!(
            e.committed().players[0].trash,
            vec!["ST10-01".to_string(), "T-CARRIER".to_string()],
            "only the stack lost in the security battle goes to trash"
        );
    }

    #[test]
    fn no_yellow_in_play_does_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Purple carrier (no yellow Digimon anywhere) with Nyaromon underneath.
        g.players[0]
            .battle
            .push(stack_of(1, &["ST10-01", "T-PURPLE"]));
        g.players[0].hand = vec!["T-HAND".into()];
        g.players[0].deck = vec!["T-DRAW".into()];
        g.players[1].security = vec!["T-PURPLE".into()];
        let mut e = Engine::new(g, &reg);
        // No yellow Digimon ⇒ no draw/trash ⇒ the attack resolves with no decision.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-HAND")); // untouched
        assert_eq!(c.players[0].deck.len(), 1); // no draw
    }
}
