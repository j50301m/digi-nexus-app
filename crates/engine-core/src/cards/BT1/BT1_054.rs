//! BT1-054 Liamon（ライアモン） — Yellow Lv.4 Digimon, DP 4000, play cost 4, Champion, [Holy Beast], Vaccine.
//! Digivolve: Lv.3 Yellow: Cost 3.
//! Effect: [When Attacking] If you have 3 or more memory, 1 of your opponent's Digimon gets
//!         -2000 DP for the turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_054::DEBUFF_PROMPT;

fn when_attacking(ctx: &Ctx) -> RunResult {
    // "If you have 3 or more memory" — read from the controller's point of view (§A2).
    if ctx.memory_for(ctx.controller) < 3 {
        return Ok(Outcome::Nothing);
    }
    let target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PROMPT)?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-054",
    name: "ライアモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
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
            "[When Attacking] If you have 3 or more memory, 1 of your opponent's Digimon gets -2000 DP for the turn.",
            "【アタック時】メモリーが3以上のとき、このターンの間、相手のデジモン1体のDPを-2000する。",
            "【攻擊時】記憶體在3以上時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
            "【攻击时】当内存值为3或更多时，本回合中，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn setup(memory: i32) -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = memory;
        let mut liamon = stack_of(1, &["BT1-054"]);
        liamon.entered_turn = 0; // no summoning sickness
        g.players[0].battle.push(liamon);
        g.players[1].battle.push(stack_of(10, &["T-FOE"]));
        g.players[1].battle[0].suspended = true; // legal Digimon target
        (reg, g)
    }

    #[test]
    fn debuffs_when_three_or_more_memory() {
        let (reg, g) = setup(3);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        // 5000 - 2000 = 3000 effective DP.
        assert_eq!(effective_dp(e.committed(), &reg, 10), 3000);
    }

    #[test]
    fn no_debuff_below_three_memory() {
        let (reg, g) = setup(2);
        let mut e = Engine::new(g, &reg);
        // No pause: the condition fails, so no pick is offered.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(effective_dp(e.committed(), &reg, 10), 5000);
    }
}
