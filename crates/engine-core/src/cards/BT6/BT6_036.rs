//! BT6-036 Mimicmon（ミミックモン） — Yellow Digimon, Lv.4, DP 3000, play cost 4, Champion, [Mutant], Virus.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [On Play] If you have 3 or fewer security cards, gain 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Play]` (`When::OnPlay`): a conditional `Op::GainMemory { delta: 2 }` — gated on the
//! controller having ≤ 3 security cards. No decision (a flat conditional gain).

use crate::cards::prelude::*;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let sec = ctx.game.security_len(p);
    if sec > 3 {
        return Ok(Outcome::Nothing); // "If you have 3 or fewer security cards"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: p,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-036",
    name: "ミミックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[EffectText {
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
            "[On Play] If you have 3 or fewer security cards, gain 2 memory.",
            "【登場時】自分のセキュリティが3枚以下のとき、メモリーを+2する。",
            "【登場時】我方安全區有3張卡片以下時，記憶體+2。",
            "【登场时】当我方持有的安防卡牌不多于3张时，内存值+2。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play] with ≤ 3 security → +2 memory (play cost 4: 6 → 2, then +2 = 4 on p0's side).
    #[test]
    fn on_play_gains_two_at_three_or_fewer_security() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT6-036".into()];
        g.players[0].security = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 4, "6 − 4 play + 2 gain");
    }

    // [On Play] with 4 security → no gain (6 → 2 from play cost only).
    #[test]
    fn on_play_no_gain_above_three_security() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT6-036".into()];
        g.players[0].security = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 2, "play cost only, no +2");
    }
}
