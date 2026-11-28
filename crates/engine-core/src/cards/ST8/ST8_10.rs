//! ST8-10 UlforceVeedramon（アルフォースブイドラモン） — Blue Digimon, Lv.6, DP 12000, play cost 12, Mega,
//! [Holy Warrior][Royal Knight].
//! Digivolve: cost 4 from a Lv.5 Blue.
//! Effect: [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to its
//!         owner's hand. Trash all of the digivolution cards of that Digimon.
//!         [When Attacking][Once Per Turn] If you have 8 or more cards in your hand, unsuspend
//!         this Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st8_10::BOUNCE_LV4;

fn when_digivolving_bounce(ctx: &Ctx) -> RunResult {
    let target =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &BOUNCE_LV4)?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::ReturnToHand { iid })
            .collect(),
    ))
}

fn when_attacking_unsuspend_self(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.hand_len(ctx.controller) >= 8 {
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST8-10",
    name: "アルフォースブイドラモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    colors: &[Color::Blue],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If you have 8 or more cards in your hand, unsuspend this Digimon.",
                "【アタック時】［ターンに1回］自分の手札が8枚以上のとき、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］我方手牌8張以上時，此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]当我方持有8张或更多的手牌时，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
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
                "[When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to its owner's hand. Trash all of the digivolution cards of that Digimon.",
                "【進化時】Lv.4以下の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
                "【進化時】將對方1隻Lv.4以下的數碼寶貝放回手牌。廢除該數碼寶貝所持有的進化元。",
                "【进化时】将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。丢弃该数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_bounce(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_unsuspend_self(ctx),
            },
        ),
    ],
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
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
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

    #[test]
    fn when_digivolving_bounces_a_level4_or_lower_and_trashes_digivolution() {
        let reg = Registry::new(vec![&CARD, &BASE, &LV4, &LV5, &EGG, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for the cost-4 digivolve
        g.players[0].battle.push(stack_of(1, &["T-BASE"])); // Lv.5 base
        g.players[0].hand = vec!["ST8-10".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(stack_of(10, &["T-EGG", "T-LV4"])); // level-4 over an egg
        g.players[1].battle.push(stack_of(11, &["T-LV5"])); // level-5 — out of range
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // Sole level-≤4 opponent (iid 10) is the forced bounce target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // level-4 bounced
        assert!(c.players[1].hand.iter().any(|x| x == "T-LV4")); // top → owner's hand
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG")); // §4-7-8 digivolution trashed
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11)); // level-5 untouched
    }

    fn unsuspended_after_attack(hand: usize) -> bool {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST8-10"])); // on field, unsuspended
        g.players[0].hand = vec![("T-FILL".to_string()).into(); hand];
        g.players[1].security = vec!["T-FILL".into()]; // resolves the attack cleanly
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let inst = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        !inst.suspended
    }

    #[test]
    fn when_attacking_unsuspends_self_with_eight_cards() {
        assert!(unsuspended_after_attack(8)); // [When Attacking] unsuspended it
    }

    #[test]
    fn no_unsuspend_with_seven_cards() {
        assert!(!unsuspended_after_attack(7)); // stays suspended (declared attack §11-2)
    }

    /// `[Once Per Turn]`: a second attack in the same turn does NOT unsuspend again — proving
    /// the `once_per_turn: true` flag (reverting it to `false` would re-unsuspend → this fails).
    #[test]
    fn once_per_turn_no_second_unsuspend_same_turn() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST8-10"]));
        g.players[0].hand = vec![("T-FILL".to_string()).into(); 8];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()]; // one per attack
        let mut e = Engine::new(g, &reg);
        // Attack #1: [When Attacking] unsuspends it (hand 8).
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let suspended_after_1 = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker")
            .suspended;
        assert!(!suspended_after_1); // unsuspended by the first [When Attacking]
        // Attack #2 same turn: [Once Per Turn] already spent ⇒ no second unsuspend.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let suspended_after_2 = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker")
            .suspended;
        assert!(suspended_after_2); // stays suspended — once-per-turn blocked the re-unsuspend
    }
}
