//! BT22-002 Kyaromon（キャロモン） — Digi-Egg / Yellow / Lv.2 / In-Training / [Lesser]/[LIBERATOR].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When any of your Tokens or other [Puppet] trait Digimon
//!            are deleted, ＜Draw 1＞.
//! Security: (none)

use crate::card_query::catalog::bt22_002 as query;
use crate::cards::prelude::*;

fn on_your_token_or_puppet_deleted(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && (ctx.registry.get(&m.top).is_some_and(|d| d.is_token())
                || (ctx.self_iid.clone() != Some(m.iid.clone())
                    && m.facts.as_ref().is_some_and(|f| {
                        f.is_digimon && f.matches_trait(&query::TRAIT_EXACT_PUPPET)
                    })))
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-002",
    name: "キャロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIBERATOR],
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
            "[Your Turn] [Once Per Turn] When any of your Tokens or other [Puppet] trait Digimon are deleted, ＜Draw 1＞.",
            "【自分のターン】[ターンに1回]自分のトークンか特徴に「パペット型」を持つ他の自分のデジモンが消滅したとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］我方的指示物或我方其他擁有「玩偶型」特徵的數碼寶貝消滅時，《1抽》。",
            "【我方的回合】[每回合1次]当我方的替代卡或我方其它拥有“玩偶型”特征的数码宝贝被消灭时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_your_token_or_puppet_deleted(ctx),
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
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Puppet] Digimon the controller owns (the "other [Puppet]" branch).
    static PUPPET: CardDef = CardDef {
        number: "T-PUP",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A non-Puppet, non-token Digimon (deleting it must NOT draw).
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A helper Digimon whose [Main] deletes the chosen battle instance (drives the trigger).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn run(victim: &'static str) -> usize {
        let reg = Registry::new(vec![&CARD, &CARRIER, &PUPPET, &PLAIN, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-002", "T-CAR"])); // carrier with Kyaromon buried
        g.players[0].battle.push(inst(2, &[victim])); // the Digimon to delete (iid 2)
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        g.players[0].deck = vec!["T-CAR".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        e.committed().players[0]
            .hand
            .len()
            .saturating_sub(hand_before)
    }

    #[test]
    fn draws_on_your_puppet_digimon_deleted() {
        assert_eq!(
            run("T-PUP"),
            1,
            "an owned [Puppet] Digimon being deleted drew 1"
        );
    }

    #[test]
    fn no_draw_on_plain_digimon_deleted() {
        assert_eq!(
            run("T-PL"),
            0,
            "a non-Token, non-[Puppet] Digimon → no draw"
        );
    }
}
