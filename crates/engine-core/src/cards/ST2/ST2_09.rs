//! ST2-09 Zudomon（ズドモン） — Blue Digimon, Lv.5, DP 7000, play cost 6, [Sea Beast].
//! Digivolve: cost 3 from Lv.4 Blue.
//! Effect: [When Digivolving] Trash 2 digivolution cards at the bottom of 1 of your
//!         opponent's Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! Top-box `[When Digivolving]` (§8-1 trigger): pick 1 opponent Digimon and trash the
//! 2 bottommost digivolution cards (`Op::TrashBottomDigivolution { count: Declared::Fixed(2), digiburst: false }` — it
//! stops early if fewer than 2 remain, never touching the top).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st2_09::TRASH_BOTTOM_PROMPT;

pub static CARD: CardDef = CardDef {
    number: "ST2-09",
    name: "ズドモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    colors: &[Color::Blue],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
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
    traits: &[crate::TypeTrait::SEA_BEAST],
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
            "[When Digivolving] Trash 2 digivolution cards at the bottom of 1 of your opponent's Digimon.",
            "【進化時】相手のデジモン1体の進化元を、下から2枚破棄する。",
            "【進化時】從最下面廢除對方1隻數碼寶貝的進化元2張。",
            "【进化时】丢弃对方1只数码宝贝最下方的2张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let target = ctx.pick_digimon_prompt(
                    Filter::opponent_digimon(),
                    false,
                    &TRASH_BOTTOM_PROMPT,
                )?;
                Ok(Outcome::Sequence(
                    target
                        .into_iter()
                        .map(|iid| Op::TrashBottomDigivolution {
                            iid,
                            count: Declared::Fixed(2),
                        })
                        .collect(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 Blue base to digivolve Zudomon onto (satisfies the blue/Lv.4 line).
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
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

    #[test]
    fn when_digivolving_trashes_two_bottom_cards() {
        // Digivolve Zudomon onto p0's Lv.4 base; [When Digivolving] trashes the 2 bottom
        // digivolution cards of p1's 3-card stack ([Egg, Mid, Top] → [Top]).
        let reg = Registry::new(vec![&CARD, &BASE, &EGG, &MID, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5; // headroom so paying the cost-3 doesn't flip/end the turn
        g.players[0].battle.push(stack_of(1, &["T-BASE"]));
        g.players[0].hand = vec!["ST2-09".into()];
        g.players[1]
            .battle
            .push(stack_of(2, &["T-EGG", "T-MID", "T-TOP"])); // 2 digivolution cards
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // p1's only Digimon (iid 2) is the forced trash-bottom target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].battle[0].stack(), vec!["T-TOP"]); // Egg + Mid trashed
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG"));
        assert!(c.players[1].trash.iter().any(|x| x == "T-MID"));
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-BASE", "ST2-09"]); // digivolved
    }
}
