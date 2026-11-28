//! BT12-065 Sephirothmon（セフィロトモン） — Digimon / Black / Lv.4 / DP 6000 / play 6
//! digivolve: Black Lv.3: cost 3 · [Special Digivolution Condition] [Digivolve] 1 from [Mercurymon]
//! Form: Hybrid · Attribute: Variable · Traits: [Mutant]
//! [Effect] You may digivolve this card from your hand onto one of your black Tamers as if the Tamer
//!          is a level 3 black Digimon.
//!          [When Digivolving] Until the end of your opponent's turn, 1 of your opponent's Digimon
//!          gains "[Start of Your Main Phase] This Digimon attacks."
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2197 a "can't attack" target is still a legal pick (the can't-attack just prevents the
//!      forced attack from happening); Q2199 a not-affected-by-effects Digimon can be granted it but
//!      its trigger won't fire while unaffected. Q4655: once declared the spirit-evolution is
//!      mandatory (handled by the shared spirit-evolution machinery).
//!
//! References: Q2190-2195.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_065::GRANT_ATTACK_TARGET;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "1 of your opponent's Digimon gains '[Start of Your Main Phase] This Digimon attacks.'" until
    // the end of the opponent's turn — grant effect[1] onto a chosen opponent Digimon.
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_ATTACK_TARGET)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon to grant to
    };
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![target],
        source: "BT12-065".to_string(),
        effect_idx: 1, // the granted "This Digimon attacks" body below
        expires: Duration::UntilNextTurn,
    }]))
}

fn granted_attacks(ctx: &Ctx) -> RunResult {
    match ctx.self_iid.clone() {
        Some(host) => Ok(Outcome::Sequence(vec![Op::ForceAttack {
            attacker: host,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT12-065",
    name: "セフィロトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [Mercurymon] (bare name, alias-aware).
        DigivolveReq {
            cost: 1,
            name_exact: Some("メルキューレモン"),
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
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Until the end of your opponent's turn, 1 of your opponent's Digimon gains \"[Start of Your Main Phase] This Digimon attacks.\"",
                "【進化時】次の相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【進化時】在下一個對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【进化时】直到下个对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_attacks(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MERCURYMON3: CardDef = CardDef {
        number: "T-MERC",
        name: "メルキューレモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_digivolve_from_mercurymon_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("メルキューレモン") && r.cost == 1)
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

    // [When Digivolving]: digivolve onto [Mercurymon] → grant a chosen opponent Digimon the forced
    // [Start of Your Main Phase] attack body.
    #[test]
    fn when_digivolving_grants_forced_attack_to_opponent() {
        let reg = Registry::new(vec![&CARD, &MERCURYMON3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-MERC"])); // Lv.3 Mercurymon source
        g.players[0].hand = vec!["BT12-065".into()];
        g.players[0].deck = vec!["T-MERC".into()]; // §8-1-3 draw filler
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // T-MERC matches both digivolve lines (Black Lv.3 cost 3 / from [Mercurymon] cost 1) →
                // the engine asks which cost line; pick line 0.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // The [When Digivolving] grant target pick.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("alive");
        assert!(
            opp.installed()
                .iter()
                .any(|i| i.source == "BT12-065" && i.effect_idx == 1),
            "opponent Digimon was granted the forced-attack body"
        );
    }

    // The granted body forces the opponent's Digimon to attack on the opponent's Main phase.
    #[test]
    fn granted_digimon_forced_to_attack() {
        let reg = Registry::new(vec![&CARD, &OPP4]);
        let mut g = Game::new();
        g.turn = 1; // p1's (the opponent's) turn
        g.phase = Phase::Breeding; // advancing lands on Main → [Start of Your Main Phase]
        g.turn_count = 4;
        let mut atk = inst(10, &["T-OPP4"]);
        atk.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT12-065".to_string(),
            effect_idx: 1,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(atk);
        // p0 has no security → the forced player-attack wins for p1.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.winner(),
            Some(1),
            "forced attack on a 0-security player wins"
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
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT12-065".into()];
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
        assert_eq!(c.memory, 10 - 3, "the spirit line cost 3");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT12-065"),
            "the Hybrid stacked onto the Tamer"
        );
    }
}
