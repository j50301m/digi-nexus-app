//! BT1-041 Zudomon（ズドモン） — Blue Lv.5 Digimon, DP 6000, play cost 7, Ultimate, [Sea Beast], Vaccine.
//! Digivolve: cost 3 from a Lv.4 Blue.
//! Effect: [On Play] Trigger ＜Draw 2＞. (Draw 2 cards from your deck.)
//! Inherited: [When Attacking] If your opponent has a Digimon with no digivolution cards in play,
//!            gain 1 memory.
//! Security: (none)
//!
//! - effect[0] `[On Play]` (`ActiveAt::Top`): ＜Draw 2＞ (`Op::Draw { n: 2 }`). No pick.
//! - effect[1] inherited `[When Attacking]` (`ActiveAt::Inherited`): live under a carrier; when
//!   it attacks, if the opponent has ≥1 Digimon with no digivolution cards
//!   (`Filter::opponent_digimon().max_digivolution_cards(0)`), gain 1 memory. No pick.

use crate::cards::prelude::*;

fn on_play_draw_two(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 2,
    }]))
}

fn inherited_attack_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::opponent_digimon().max_digivolution_cards(0))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-041",
    name: "ズドモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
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
    traits: &[crate::TypeTrait::SEA_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Trigger ＜Draw 2＞. (Draw 2 cards from your deck.)",
                "【登場時】≪2ドロー≫（自分のデッキからカードを2枚引く）",
                "【登場時】《2抽》（從我方的卡組中抽取2張卡片）。",
                "【登场时】《抽2张卡》（从我方的卡组上方抽取2张卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If your opponent has a Digimon with no digivolution cards in play, gain 1 memory.",
                "【アタック時】進化元を持たない相手のデジモンがいるとき、メモリーを+1する。",
                "【攻擊時】場上存在對方未持有進化元的數碼寶貝時，記憶體+1。",
                "【攻击时】当对方场上存在没有进化源的数码宝贝时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_draw_two(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_attack_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier sitting over Zudomon (the inherited box is live under it).
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A lone opponent Digimon with no digivolution cards (the inherited memory condition).
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A non-Digimon security card so the player attack doesn't trigger a win.
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_draws_two() {
        // [On Play] fires on a hard PLAY (not a digivolve — that fires [When Digivolving]).
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7; // afford Zudomon's play cost
        g.players[0].hand = vec!["BT1-041".into()];
        g.players[0].deck = vec!["F-A".into(), "F-B".into(), "F-C".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].deck.len(), 1); // 3 → 1 ([On Play] ＜Draw 2＞)
    }

    #[test]
    fn inherited_when_attacking_gains_1_memory() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        // Zudomon as a digivolution card under the carrier (so the inherited box is live).
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-041", "T-CARR"]));
        g.players[1].battle.push(stack_of(10, &["T-FOE"])); // no digivolution cards
        g.players[1].security = vec!["T-OPT".into()]; // non-Digimon security
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(crate::memory_from(e.committed(), 0), before + 1); // gained 1 memory
    }

    #[test]
    fn inherited_no_memory_when_opponent_has_no_eligible_digimon() {
        // The opponent's only Digimon has a digivolution card under it ⇒ condition fails.
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-041", "T-CARR"]));
        g.players[1].battle.push(stack_of(10, &["T-FOE", "T-CARR"])); // has 1 digivolution card
        g.players[1].security = vec!["T-OPT".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(crate::memory_from(e.committed(), 0), before); // no memory gained
    }
}
