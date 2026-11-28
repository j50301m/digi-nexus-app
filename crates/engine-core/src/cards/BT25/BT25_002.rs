//! BT25-002 Wanyamon（ワニャモン） — Digi-Egg / Blue / Lv.2 / In-Training / [Lesser]/[DATA SQUAD].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When any of your [DATA SQUAD] trait Tamers are played,
//!            both players ＜Draw 1＞.
//! Security: (none)
//! JA: 【自分のターン】[ターン1回]特徴「セイバーズ」を持つ自分のテイマーが登場したとき、お互いは≪1ドロー≫。
//! Q&A: none available (official Q&A site down at authoring time).

use crate::cards::prelude::*;

/// Inherited `[Your Turn][OPT]`: when your [DATA SQUAD] Tamer is played, both players draw 1.
fn inherited_on_data_squad_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "any of YOUR [DATA SQUAD] trait Tamers" — own side + the played Tamer's traits.
        if player != ctx.controller
            || !top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| crate::card_query::catalog::bt25_002::TRAIT_EXACT_1.matches(&d))
        {
            return false;
        }
        true
    })
}

fn inherited_on_data_squad_tamer_played(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::Sequence(vec![
        Op::Draw { player: p, n: 1 },
        Op::Draw {
            player: 1 - p,
            n: 1,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-002",
    name: "ワニャモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::DATA_SQUAD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターン1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When any of your [DATA SQUAD] trait Tamers are played, both players ＜Draw 1＞.",
            "【自分のターン】[ターン1回]特徴「セイバーズ」を持つ自分のテイマーが登場したとき、お互いは≪1ドロー≫。",
            "【我方回合】［每回合1次］我方擁有「拯救隊」特徵的馴獸師登場時，雙方《1抽》。",
            "【我方的回合】[每回合1次]当我方拥有“拯救队”特征的驯兽师登场时，双方《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                inherited_on_data_squad_tamer_played_trigger,
            )),
            run: |ctx| inherited_on_data_squad_tamer_played(ctx),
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
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [DATA SQUAD] Tamer (play cost 0 keeps the memory bookkeeping trivial).
    static DS_TAMER: CardDef = CardDef {
        number: "T-DS",
        name: "Dstamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A Tamer WITHOUT the trait → gate unmet.
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Plaintamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base(hand: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-002", "T-HOST"])); // carrier, Wanyamon buried
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].deck = vec!["T-FILL".into(); 4];
        g
    }

    // Your [DATA SQUAD] Tamer played on your turn → BOTH players draw 1.
    #[test]
    fn both_players_draw_on_data_squad_tamer_play() {
        let reg = Registry::new(vec![&CARD, &HOST, &DS_TAMER, &PLAIN_TAMER, &FILL]);
        let g = base(&["T-DS"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "you drew 1 (hand: played the Tamer, drew 1)"
        );
        assert_eq!(c.players[1].hand.len(), 1, "the opponent drew 1 too");
    }

    // A Tamer WITHOUT the [DATA SQUAD] trait → no draws.
    #[test]
    fn plain_tamer_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &HOST, &DS_TAMER, &PLAIN_TAMER, &FILL]);
        let g = base(&["T-PT"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 0, "no draw for you");
        assert_eq!(c.players[1].hand.len(), 0, "no draw for the opponent");
    }

    // [Once Per Turn]: a second [DATA SQUAD] Tamer the same turn does not double-fire.
    #[test]
    fn once_per_turn_caps_the_second_tamer() {
        let reg = Registry::new(vec![&CARD, &HOST, &DS_TAMER, &PLAIN_TAMER, &FILL]);
        let g = base(&["T-DS", "T-DS"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // Hand now: [the 2nd T-DS, the drawn card] — play index 0 again.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "only the first play drew (2 − 2 played + 1)"
        );
        assert_eq!(c.players[1].hand.len(), 1, "the opponent drew only once");
    }
}
