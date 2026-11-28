//! BT12-066 Mercurymon（メルキューレモン） — Digimon / Black / Lv.4 / DP 5000 / play 6
//! digivolve: Black Lv.3: cost 2 · [Special Digivolution Condition] [Digivolve] 0 from [Sephirothmon]
//! Form: Hybrid · Attribute: Variable · Traits: [Mutant]
//! [Effect] You may digivolve this card from your hand onto one of your black Tamers as if the Tamer
//!          is a level 3 black Digimon.
//!          [On Play][When Digivolving] Until the end of your opponent's turn, 1 of your Digimon
//!          gains ＜Blocker＞.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2200-2206 spirit-evolution rulings (handled by the shared machinery); Q4656: once declared
//!      the spirit-evolution is mandatory.
//!
//! - E2 spirit-evolution (colour form): `digivolve_onto_tamer: Some(SpiritEvolution { color: Black })`.
//! - special digivolve line "[Digivolve] 0 from [Sephirothmon]": `name_exact` line, cost 0.
//! - `[On Play][When Digivolving]` (two `Effect`s sharing one `run`): grant a chosen FRIENDLY Digimon
//!   (incl. self) ＜Blocker＞ until the end of the opponent's turn (`Op::GrantKeyword`, duration via
//!   `until_their_turn_end`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_066::GRANT_BLOCKER_TARGET;

fn grant_blocker(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_BLOCKER_TARGET)?
    else {
        return Ok(Outcome::Nothing); // no friendly Digimon to grant to
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::Blocker,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-066",
    name: "メルキューレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Sephirothmon].
        DigivolveReq {
            cost: 0,
            name_exact: Some("セフィロトモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Black),

        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Until the end of your opponent's turn, 1 of your Digimon gains ＜Blocker＞.",
            "【登場時】【進化時】次の相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫を得る。",
            "【登場時】【進化時】在下一個對方回合結束前，我方1隻數碼寶貝獲得《格擋》。",
            "【登场时】【进化时】直到下个对方的回合结束为止，我方的1只数码宝贝获得《阻挡者》效果。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_blocker(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_blocker(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FRIEND4: CardDef = CardDef {
        number: "T-FR4",
        name: "Friend4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_digivolve_and_spirit_form_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("セフィロトモン") && r.cost == 0)
        );
        assert!(matches!(
            CARD.digivolve_onto_tamer,
            [SpiritEvolution {
                method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
                color: Some(Color::Black),
                ..
            }]
        ));
    }

    // [On Play] (played from hand): grant a chosen friendly Digimon ＜Blocker＞.
    #[test]
    fn on_play_grants_blocker_to_friendly() {
        let reg = Registry::new(vec![&CARD, &FRIEND4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-066".into()];
        g.players[0].battle.push(inst(1, &["T-FR4"])); // a friendly target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Blocker),
            "granted ＜Blocker＞"
        );
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SPIRIT_FILL: CardDef = CardDef {
            number: "T-SFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &SPIRIT_TAMER, &SPIRIT_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT12-066".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![1])],
        );
        let c = e.committed();
        assert_eq!(c.memory, 12 - 2, "the spirit line cost 2");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT12-066"),
            "the Hybrid stacked onto the Tamer"
        );
    }
}
