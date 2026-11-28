//! BT4-035 MirageGaogamon（ミラージュガオガモン） — Blue Digimon, Lv.6, DP 12000, play cost 12, Mega, [Beast Knight],
//! Data, rarity SR.
//! Digivolve: Blue Lv.5: Cost 4.
//! Effect: [When Digivolving] Gain 1 memory for every 4 cards in your opponent's hand.
//!         [Your Turn] This Digimon is unblockable.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1202, Q1203.

use crate::cards::prelude::*;

fn when_digivolving_gain(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let hand = ctx.game.hand_len(opp);
    let gain = (hand / 4) as i32; // "1 memory for every 4 cards" — integer floor (Q1202)
    if gain == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: gain,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-035",
    name: "ミラージュガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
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
    traits: &[crate::TypeTrait::BEAST_KNIGHT],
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
            "[When Digivolving] Gain 1 memory for every 4 cards in your opponent's hand.",
            "【進化時】相手の手札4枚ごとに、メモリーを+1する。",
            "【進化時】對方手牌每有4張卡片，記憶體+1。",
            "【进化时】对方每持有4张手牌，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_gain(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::Unblockable)],
        },
    }],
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
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn gains_one_memory_per_four_opponent_hand_cards() {
        let reg = Registry::new(vec![&CARD, &BASE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT4-035".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        g.players[1].hand = vec!["T-FILL".into(); 9]; // 9 / 4 = 2
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        // Paid 4 to digivolve, then gained 9/4 = 2 memory.
        assert_eq!(
            crate::memory_from(e.committed(), 0) - mem_before,
            -4 + 2,
            "cost 4 then +2 memory (9 hand / 4)"
        );
    }

    #[test]
    fn three_or_fewer_in_hand_gains_nothing() {
        // Q1202: with ≤3 in the opponent's hand the floor division is 0 — no memory.
        let reg = Registry::new(vec![&CARD, &BASE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10; // headroom to read the delta
        g.players[0].battle.push(stack_of(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT4-035".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].hand = vec!["T-FILL".into(); 3]; // 3 / 4 = 0
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            10 - 4,
            "only the cost 4 was paid, no gain"
        );
    }

    #[test]
    fn unblockable_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &BLOCKER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT4-035"]));
        g.players[1].battle.push(stack_of(10, &["T-BLK"])); // eligible blocker
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle, // unblockable ⇒ no block timing offered
        );
    }
}
