//! BT1-043 SaberLeomon（サーベルレオモン） — Blue Lv.6 Digimon, DP 10000, play cost 11, Mega, [Ancient Animal], Data.
//! Digivolve: cost 3 from a Lv.5 Blue.
//! Effect: [When Digivolving] Trash 4 digivolution cards under 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! Printed `[When Digivolving]` (`ActiveAt::Top`): pick 1 opponent Digimon (mandatory if any),
//! then trash 4 of its BOTTOM digivolution cards (`Op::TrashBottomDigivolution { count: Declared::Fixed(4), digiburst: false }` —
//! the op trashes from the bottom of the stack; it removes as many as exist if fewer than 4).
//! No opponent Digimon ⇒ no-op.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_043::TRASH_4_PROMPT;

fn when_digivolving_trash_4(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_4_PROMPT)? {
            Some(iid) => Outcome::Sequence(vec![Op::TrashBottomDigivolution {
                iid,
                count: Declared::Fixed(4),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT1-043",
    name: "サーベルレオモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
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
    traits: &[crate::TypeTrait::ANCIENT_ANIMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Trash 4 digivolution cards under 1 of your opponent's Digimon.",
            "【進化時】相手のデジモン1体の進化元を、下から4枚破棄する。",
            "【進化時】從最下面廢除對方1隻數碼寶貝的進化元卡4張。",
            "【进化时】丢弃对方1只数码宝贝最下方的4张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_trash_4(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 blue source so SaberLeomon can digivolve onto it (cost 3).
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A tall opponent stack with 4+ digivolution cards under its top.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_digivolving_trashes_4_bottom_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &SRC, &TOP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-SRC"])); // digivolve source
        g.players[0].hand = vec!["BT1-043".into()];
        // Opponent stack: 4 FILL digivolution cards + TOP (5-card stack).
        g.players[1].battle.push(stack_of(
            10,
            &["T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-TOP"],
        ));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        // The sole opponent Digimon (iid 10) is the forced target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        // The 4 bottom digivolution cards were trashed; only TOP remains.
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(opp.stack(), vec!["T-TOP"]);
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-FILL").count(),
            4
        );
    }
}
