//! BT22-005 Tsumemon（ツメモン） — Digi-Egg / Black / Lv.2 / In-Training / [Unidentified]/[CS].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When any of your Digimon with the [Unidentified] or [CS]
//!            trait are played, ＜Draw 1＞.
//! Security: (none)
//!
//! - "Unidentified" is the §2-7 TYPE here (the attribute field is blank), so it lives in `traits`.

use crate::cards::prelude::*;

fn is_unidentified_or_cs(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt22_005::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt22_005::TRAIT_EXACT_2.matches(&d)
}

fn when_unidentified_or_cs_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller {
            return false; // "any of YOUR [Unidentified]/[CS] Digimon"
        }
        if !top_card_def(ctx.game, ctx.registry, iid.clone())
            .is_some_and(|d| is_unidentified_or_cs(&d))
        {
            return false;
        }
        true
    })
}

fn when_unidentified_or_cs_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-005",
    name: "ツメモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::UNIDENTIFIED, crate::TypeTrait::CS],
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
            "[Your Turn] [Once Per Turn] When any of your Digimon with the [Unidentified] or [CS] trait are played, ＜Draw 1＞.",
            "【自分のターン】[ターンに1回]特徴に「種族不明」/「CS」を持つ自分のデジモンが登場したとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］我方擁有「種族不明」/「CS」特徵的數碼寶貝登場時，《1抽》。",
            "【我方的回合】[每回合1次]当我方拥有“种族不明”/“CS”特征的数码宝贝登场时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                when_unidentified_or_cs_played_trigger,
            )),
            run: |ctx| when_unidentified_or_cs_played(ctx),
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
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CS_DIGI: CardDef = CardDef {
        number: "T-CS",
        name: "CSmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn run_play(card: &'static str) -> usize {
        let reg = Registry::new(vec![&CARD, &CARRIER, &CS_DIGI, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-005", "T-CAR"])); // carrier with Tsumemon buried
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
    fn draws_when_playing_cs_digimon() {
        assert_eq!(run_play("T-CS"), 1, "playing a [CS] Digimon drew 1");
    }

    #[test]
    fn no_draw_when_playing_plain() {
        assert_eq!(
            run_play("T-PL"),
            0,
            "a non-[Unidentified]/[CS] Digimon → no draw"
        );
    }
}
