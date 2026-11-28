//! BT24-004 Wanyamon（ワニャモン） — Digi-Egg / Green / Lv.2 / In-Training / [Lesser]/[Iliad]/[TS].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When any of your [Iliad] trait Digimon are played,
//!            ＜Draw 1＞.
//! Security: (none)

use crate::cards::prelude::*;

/// Inherited `[Your Turn][OPT]`: when any of your [Iliad] Digimon are played, ＜Draw 1＞.
fn inherited_on_iliad_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "any of YOUR … Digimon"
        }
        let Some(played) = top_card_def(ctx.game, ctx.registry, iid) else {
            return false;
        };
        if !crate::card_query::catalog::bt24_004::TRAIT_EXACT_1.matches(&played) {
            return false;
        }
        true
    })
}

fn inherited_on_iliad_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-004",
    name: "ワニャモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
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
            "[Your Turn] [Once Per Turn] When any of your [Iliad] trait Digimon are played, ＜Draw 1＞.",
            "【自分のターン】[ターンに1回]特徴に「イリアス」を持つ自分のデジモンが登場したとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］我方擁有「伊利亞斯」特徵的數碼寶貝登場時，《1抽》。",
            "【我方的回合】[每回合1次]当我方拥有“伊利亚斯”特征的数码宝贝登场时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                inherited_on_iliad_played_trigger,
            )),
            run: |ctx| inherited_on_iliad_played(ctx),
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
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ILIAD3: CardDef = CardDef {
        number: "T-IL3",
        name: "Iliadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ILIAD],
        ..CardDef::EMPTY
    };
    static PLAIN3: CardDef = CardDef {
        number: "T-PL3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].deck = vec!["T-PL3".into(); 3];
        g
    }

    // Playing an [Iliad] Digimon on your turn → ＜Draw 1＞ fires from the buried Wanyamon.
    #[test]
    fn draws_on_iliad_play() {
        let reg = Registry::new(vec![&CARD, &HOST, &ILIAD3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT24-004", "T-HOST"])); // carrier with Wanyamon buried
        g.players[0].hand = vec!["T-IL3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "played 1 away, drew 1");
        assert_eq!(c.players[0].deck.len(), 2, "the draw came off the deck");
    }

    // A non-[Iliad] play must NOT fire the draw.
    #[test]
    fn non_iliad_play_no_draw() {
        let reg = Registry::new(vec![&CARD, &HOST, &PLAIN3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT24-004", "T-HOST"]));
        g.players[0].hand = vec!["T-PL3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 0, "no draw for a non-[Iliad] play");
        assert_eq!(c.players[0].deck.len(), 3, "deck untouched");
    }
}
