//! ST18-03 Falcomon（ファルコモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Avian], Vaccine.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [When Attacking] Suspend 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Attacking]` (self-trigger): suspend 1 of the opponent's Digimon — mandatory
//!   (forced when exactly one, no-op when none).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st18_03::SUSPEND_PROMPT;

fn suspend_opponent(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PROMPT)?;
    Ok(match target {
        Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
        None => Outcome::Nothing,
    })
}

pub static CARD: CardDef = CardDef {
    number: "ST18-03",
    name: "ファルコモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::AVIAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Suspend 1 of your opponent's Digimon.",
            "【アタック時】相手のデジモン1体をレストさせる。",
            "【攻擊時】使對方1隻數碼寶貝休息。",
            "【攻击时】将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| suspend_opponent(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Falcomon (p0) attacks the player; its [When Attacking] suspends the opponent's OTHER Digimon.
    #[test]
    fn when_attacking_suspends_an_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST18-03"], false)];
        g.players[1].battle = vec![inst(2, &["T-OPP"], false)];
        g.players[1].security = vec!["T-OPP".into()]; // a card so the player-attack resolves
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            // The only choice is the (forced) single suspend target.
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the opponent's Digimon should be suspended by [When Attacking]"
        );
    }
}
