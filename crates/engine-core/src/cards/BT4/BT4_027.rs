//! BT4-027 KendoGarurumon（ガルムモン） — Blue Digimon, Lv.4, DP 6000, play cost 6, Hybrid, [Cyborg], Variable,
//! rarity U.
//! Digivolve: Blue Lv.3: Cost 3.
//! Effect: You may Digivolve this card from your hand onto one of your blue Tamers as if the Tamer
//!         is a level 3 Digimon.
//!         [When Attacking] Return 1 of your opponent's level 3 Digimon to its owner's hand. Trash
//!         all of the digivolution cards of that Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! Two boxes:
//!
//! References: Q1188-1194, Q4636, §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_027::BOUNCE_PICK;

fn when_attacking_bounce(ctx: &Ctx) -> RunResult {
    let filter = Filter::opponent_digimon().min_level(3).max_level(3);
    if ctx.all_digimons(filter.clone()).is_empty() {
        return Ok(Outcome::Nothing); // nothing to return
    }
    match ctx.pick_digimon_prompt(filter, false, &BOUNCE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT4-027",
    name: "ガルムモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    // Official attribute "Variable" has no engine `Attribute` variant → `Unknown` (Hybrid convention).
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Blue),

        cost: SpiritCost::PrintedLine,
        names: &[],

        ..SpiritEvolution::EMPTY
    }],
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
            "[When Attacking] Return 1 of your opponent's level 3 Digimon to its owner's hand. Trash all of the digivolution cards of that Digimon.",
            "【アタック時】Lv.3の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
            "【攻擊時】將對方1隻LV3的數碼寶貝放回手牌。廢除該數碼寶貝所持有的進化元。",
            "【攻击时】将对方1只Lv.3的数码宝贝放回到其手牌中。丢弃该数码宝贝的所有进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_bounce(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_attacking_bounces_level_three_and_trashes_its_digivolution() {
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // Attacker is not freshly played (entered an earlier turn).
        g.players[0].battle.push(stack_of(1, &["BT4-027"]));
        g.players[1].battle = vec![
            stack_of(8, &["T-FILL", "T-OPP3"]), // Lv.3 with a digivolution card under it
            stack_of(9, &["T-OPP4"]),           // Lv.4 — never a candidate
        ];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // Forced single Lv.3 candidate ⇒ the labeled pick (auto-resolvable).
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![8]));
        // The attack continues (then security check) — let it finish.
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 8),
            "the Lv.3 left the field"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-OPP3"),
            "the top card returned to the owner's hand"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-FILL"),
            "§4-7-8: the under digivolution card was trashed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the Lv.4 untouched"
        );
    }

    #[test]
    fn spirit_evolves_onto_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-BTMR"]));
        g.players[0].hand = vec!["BT4-027".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "Spirit Evolution onto a blue Tamer is legal"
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
            colors: &[Color::Blue],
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
        g.players[0].hand = vec!["BT4-027".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 12 - 3, "the spirit line cost 3");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT4-027"),
            "the Hybrid stacked onto the Tamer"
        );
    }
}
