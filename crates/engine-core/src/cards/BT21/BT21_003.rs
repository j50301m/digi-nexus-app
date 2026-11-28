//! BT21-003 Yokomon（ピョコモン） — Digi-Egg / Blue / Lv.2 / In-Training / [Bulb]/[WG].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When any of your [WG] trait Digimon are played, ＜Draw 1＞.
//! Security: (none)

use crate::cards::prelude::*;

fn is_wg(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt21_003::TRAIT_EXACT_1.matches(&d)
}

fn when_wg_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller {
            return false; // "any of YOUR [WG] Digimon"
        }
        if !top_card_def(ctx.game, ctx.registry, iid.clone()).is_some_and(|d| is_wg(&d)) {
            return false;
        }
        true
    })
}

fn when_wg_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-003",
    name: "ピョコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BULB, crate::TypeTrait::WG],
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
            "[Your Turn] [Once Per Turn] When any of your [WG] trait Digimon are played, ＜Draw 1＞.",
            "【自分のターン】[ターンに1回]特徴に「WG」を持つ自分のデジモンが登場したとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］我方擁有「WG」特徵的數碼寶貝登場時，《1抽》。",
            "【我方的回合】[每回合1次]当我方拥有“WG”特征的数码宝贝登场时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(when_wg_played_trigger)),
            run: |ctx| when_wg_played(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WG_DIGI: CardDef = CardDef {
        number: "T-WG",
        name: "WGmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn run_play(card: &'static str) -> usize {
        let reg = Registry::new(vec![&CARD, &CARRIER, &WG_DIGI, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-003", "T-CAR"])); // carrier with Yokomon buried
        g.players[0].hand = vec![card.into()];
        g.players[0].deck = vec!["T-CAR".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        e.committed().players[0].hand.len()
    }

    #[test]
    fn draws_when_playing_wg_digimon() {
        assert_eq!(run_play("T-WG"), 1, "playing a [WG] Digimon drew 1");
    }

    #[test]
    fn no_draw_when_playing_non_wg() {
        assert_eq!(run_play("T-PL"), 0, "a non-[WG] Digimon → no draw");
    }
}
