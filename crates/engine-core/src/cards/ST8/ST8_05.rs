//! ST8-05 Veedramon（ブイドラモン） — Blue Digimon, Lv.4, DP 5000, play cost 4, Champion, [Mythical Dragon].
//! Digivolve: cost 2 from a Lv.3 Blue.
//! Effect: (none)
//! Inherited: [When Attacking] If you have 8 or more cards in your hand, return 1 of your
//!            opponent's level 3 Digimon to its owner's hand. Trash all of the digivolution
//!            cards of that Digimon.
//! Security: (none)
//!
//! Inherited `[When Attacking]` (live while Veedramon is a digivolution card under the
//! attacker): if the controller holds 8+ cards, bounce one opponent **level-3** Digimon via
//! `Op::ReturnToHand` — §4-7-8 trashes its digivolution + link cards automatically, so the
//! printed "Trash all of the digivolution cards" needs no extra op (template ST4-16).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st8_05::BOUNCE_LV3;

fn inherited_bounce_lv3(ctx: &Ctx) -> RunResult {
    if ctx.game.hand_len(ctx.controller) < 8 {
        return Ok(Outcome::Nothing);
    }
    // "level 3" = exactly 3.
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &BOUNCE_LV3,
    )?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::ReturnToHand { iid })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST8-05",
    name: "ブイドラモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MYTHICAL_DRAGON],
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
            "[When Attacking] If you have 8 or more cards in your hand, return 1 of your opponent's level 3 Digimon to its owner's hand. Trash all of the digivolution cards of that Digimon.",
            "【アタック時】自分の手札が8枚以上のとき、Lv.3の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
            "【攻擊時】我方手牌8張以上時，將對方1隻Lv.3的數碼寶貝放回手牌。廢除該數碼寶貝所持有的進化元。",
            "【攻击时】当我方持有8张或更多的手牌时，将对方1只Lv.3的数码宝贝放回到其手牌中。丢弃该数码宝贝的所有进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_bounce_lv3(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn run_attack(hand: usize) -> Game {
        let reg = Registry::new(vec![&CARD, &TOP, &LV3, &LV4, &EGG, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST8-05", "T-TOP"])); // Veedramon under attacker
        g.players[0].hand = vec![("T-FILL".to_string()).into(); hand];
        // opponent: a level-3 over an egg (so §4-7-8 trashing is observable), plus a level-4.
        g.players[1].battle.push(stack_of(10, &["T-EGG", "T-LV3"]));
        g.players[1].battle.push(stack_of(11, &["T-LV4"]));
        g.players[1].security = vec!["T-FILL".into()]; // resolves the attack cleanly
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // With a full hand the [When Attacking] bounce fires and prompts for its sole level-3
        // target (iid 10,); below 8 cards the effect no-ops and never asks.
        if hand >= 8 {
            assert_eq!(r, StepResult::AwaitDecision);
            assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        } else {
            assert_eq!(r, StepResult::Idle);
        }
        e.committed().clone()
    }

    #[test]
    fn bounces_a_level3_and_trashes_its_digivolution_cards_when_hand_is_8() {
        let c = run_attack(8);
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // level-3 bounced
        assert!(c.players[1].hand.iter().any(|x| x == "T-LV3")); // top → owner's hand
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG")); // §4-7-8 digivolution trashed
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11)); // level-4 untouched
    }

    #[test]
    fn no_bounce_when_hand_below_8() {
        let c = run_attack(7);
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10)); // level-3 still on field
    }
}
