//! EX5-004 Frimon（フリモン） — Digi-Egg / Green / Lv.2 / In-Training / [Lesser].
//! Digivolve: (none)
//! [Effect] (none)
//! [Inherited] [When Attacking][Once Per Turn] If this Digimon has [Leomon] in its name, ＜Draw 1＞.
//! [Security] (none)

use crate::card_query::catalog::ex5_004 as query;
use crate::cards::prelude::*;

fn on_attacking_draw_if_leomon(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.matches_name(&me, &query::NAME_CONTAINS_LEOMON) {
        return Ok(Outcome::Nothing); // "If this Digimon has [Leomon] in its name"
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-004",
    name: "フリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If this Digimon has [Leomon] in its name, ＜Draw 1＞.",
            "【アタック時】［ターンに1回］このデジモンが名称に「レオモン」を含むなら、≪1ドロー≫。",
            "【攻擊時】［每回合1次］若此數碼寶貝的名稱包含「獅子獸」，《1抽》。",
            "【攻击时】[每回合1次]若此数码宝贝的名称中包含“狮子兽”，则《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_attacking_draw_if_leomon(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Leomon]-named Lv.3 host over the buried Frimon (name contains "Leomon").
    static LEOMON_HOST: CardDef = CardDef {
        number: "T-LEO",
        name: "レオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A host WITHOUT [Leomon] in its name.
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn attack_and_run(host_top: &'static CardDef) -> Game {
        let reg = Registry::new(vec![&CARD, &LEOMON_HOST, &PLAIN_HOST, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 20;
        // Frimon buried (index 0) under the attacking host (top).
        g.players[0]
            .battle
            .push(inst(1, &["EX5-004", host_top.number]));
        g.players[0].deck = vec!["T-OPP".into(); 2]; // the ＜Draw 1＞ target
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        e.committed().clone()
    }

    // Host name contains [Leomon] → ＜Draw 1＞ when attacking.
    #[test]
    fn leomon_host_draws_when_attacking() {
        let c = attack_and_run(&LEOMON_HOST);
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "[Leomon] name → drew 1 when attacking"
        );
    }

    // Host name lacks [Leomon] → no draw.
    #[test]
    fn plain_host_no_draw() {
        let c = attack_and_run(&PLAIN_HOST);
        assert_eq!(c.players[0].hand.len(), 0, "no [Leomon] in name → no draw");
    }
}
