//! ST9-05 Paildramon（パイルドラモン） — Blue/Green Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Dragonkin],
//! Free.
//! Digivolve: cost 4 from a Lv.4 Blue or Green.
//! Effect: [Special Digivolution Condition] [DNA Digivolve] 0 from blue Lv.4 + green Lv.4.
//!         [When Digivolving] When DNA digivolving, return 1 of your opponent's Digimon with
//!         6000 DP or less to the bottom of its owner's deck.
//!         [When Attacking][Once Per Turn] Unsuspend this Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §8-1, §8-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st9_05::RETURN_TO_DECK;

fn when_digivolving_dna_return(ctx: &Ctx) -> RunResult {
    if !matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        return Ok(Outcome::Nothing); // only "When DNA digivolving"
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(6000),
            false,
            &RETURN_TO_DECK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToDeckBottom { iid, top: false }]),
            None => Outcome::Nothing,
        },
    )
}

fn when_attacking_unsuspend_self(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST9-05",
    name: "パイルドラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Free,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】［每回合1次］",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] Unsuspend this Digimon.",
                "【アタック時】［ターンに1回］このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］此數碼寶貝置為活動狀態。",
                "【攻击时】［每回合1次］将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] When DNA digivolving, return 1 of your opponent's Digimon with 6000 DP or less to the bottom of its owner's deck.",
                "【進化時】ジョグレス進化していたとき、DP6000以下の相手のデジモン1体をデッキの下に戻す。",
                "【進化時】合體進化時，將對方1隻DP值6000以下的數碼寶貝放回手牌。",
                "【进化时】当进行了合步进化时，将对方1只DP不高于6000的数码宝贝放回到其卡组最下方。",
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
                run: |ctx| when_digivolving_dna_return(ctx),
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

    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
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
    fn dna_digivolve_returns_a_6000_or_less_opponent_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &GREEN4, &OPP6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100; // the DNA-merged instance must not reuse a manual source iid
        g.players[0].battle.push(stack_of(1, &["T-B4"])); // blue Lv.4 source
        g.players[0].battle.push(stack_of(2, &["T-G4"])); // green Lv.4 source
        g.players[0].hand = vec!["ST9-05".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-2-3 draw
        g.players[1].battle.push(stack_of(10, &["T-O6"])); // 6000 ⇒ eligible
        let mut e = Engine::new(g, &reg);
        // DNA digivolve: sources [blue, green]; sole ≤6000 opponent (iid 10) ⇒ forced return.
        assert_eq!(
            e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // left play
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-O6")
        );
        // deck bottom
    }

    #[test]
    fn normal_digivolve_does_not_return_anything() {
        // Reverting D's `dna` flag (so this branch fires on a normal digivolve) makes this fail.
        let reg = Registry::new(vec![&CARD, &BLUE4, &OPP6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for the cost-4 normal digivolve
        g.players[0].battle.push(stack_of(1, &["T-B4"])); // a Lv.4 blue to digivolve from
        g.players[0].hand = vec!["ST9-05".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-O6"]));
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
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10)); // untouched (not DNA)
        assert!(c.players[1].deck.is_empty());
    }

    #[test]
    fn when_attacking_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST9-05"])); // on field, unsuspended
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let me = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("self");
        assert!(!me.suspended); // [When Attacking] unsuspended it
    }
}
