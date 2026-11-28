//! BT17-003 Bibimon（ビビモン） — Digimon (Digi-Egg) / Yellow / Lv.2 / In-Training / [Lesser]/[Abadin
//! Electronics].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When an effect places a Tamer card in this Digimon's
//!            digivolution cards, gain 1 memory.
//! Security: (none)
//! Q&A:
//!   Q2703: you may gain the memory even when the effect that placed the Tamer was activated ON a
//!          digivolution card of the very Digimon that has Bibimon in its digivolution cards (the
//!          self-stack case still counts) — naturally handled, the host self-trigger fires regardless
//!          of which of the controller's effects placed the Tamer.

use crate::cards::prelude::*;

fn inherited_tamer_under_placed(ctx: &Ctx) -> RunResult {
    let Event::UnderPlaced { host, tamer, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The placing effect may belong to either player.
    if ctx.game.turn() != ctx.controller || ctx.self_iid.clone() != Some(host) || !tamer {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-003",
    name: "ビビモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::ABADIN_ELECTRONICS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When an effect places a Tamer card in this Digimon's digivolution cards, gain 1 memory.",
            "【自分のターン】[ターンに1回]効果でこのデジモンの進化元にテイマーカードが置かれたとき、メモリー+1。",
            "【我方回合】［每回合1次］馴獸師卡因效果放置在此數碼寶貝的進化元時，記憶體+1。",
            "【我方的回合】[每回合1次]当此数码宝贝的进化源中因效果被放置驯兽师卡牌时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1, // [Once Per Turn]
            condition: None,
            run: |ctx| inherited_tamer_under_placed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static DIGIMON_UNDER: CardDef = CardDef {
        number: "T-DUN",
        name: "Digiundermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A `[Main]` driver: Mind-Links the Tamer iid 2 under the carrier iid 1 (Tamer → Digimon's
    // bottom digivolution cards), so the placed card IS a Tamer (`Event::UnderPlaced.tamer = true`).
    static TAMER_DRIVER: CardDef = CardDef {
        number: "T-TDRV",
        name: "Tamerdrivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MindLink {
                            tamer: ctx.game.test_reference(2),
                            host: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A `[Main]` driver: places the trash Digimon (index 0) UNDER the carrier iid 1 (a non-Tamer
    // under-card → `tamer = false`).
    static DIGI_DRIVER: CardDef = CardDef {
        number: "T-DDRV",
        name: "Digidrivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: ctx.controller,
                            host: ctx.game.test_reference(1),
                            indices: vec![0],
                            below_top: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 30;
        g
    }

    // A TAMER placed under the Bibimon carrier (Mind Link) → +1 memory.
    #[test]
    fn tamer_placed_under_carrier_gains_memory() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER, &TAMER_DRIVER]);
        let mut g = base();
        // iid 1: a carrier with Bibimon buried (the inherited self-trigger is live).
        g.players[0]
            .battle
            .push(on_field(1, &["BT17-003", "T-HOST"]));
        g.players[0].battle.push(on_field(2, &["T-TMR"])); // the Tamer to place under
        g.players[0].battle.push(on_field(3, &["T-TDRV"])); // the driver
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory - before,
            1,
            "a Tamer placed in this carrier's stack → +1 memory"
        );
    }

    // REVERT-PROOF: placing a DIGIMON under the carrier (not a Tamer) must NOT gain memory.
    #[test]
    fn digimon_placed_under_carrier_no_memory() {
        let reg = Registry::new(vec![&CARD, &HOST, &DIGIMON_UNDER, &DIGI_DRIVER]);
        let mut g = base();
        g.players[0]
            .battle
            .push(on_field(1, &["BT17-003", "T-HOST"]));
        g.players[0].battle.push(on_field(3, &["T-DDRV"]));
        g.players[0].trash = vec!["T-DUN".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            before,
            "a Digimon under-card → no memory (tamer flag false)"
        );
    }
}
