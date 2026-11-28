//! BT12-025 Calmaramon（カルマーラモン） — Blue Digimon, Lv.4, DP 6000, play cost 6, Hybrid, [Aquatic], Variable.
//! Digivolve: Blue Lv.3: Cost 3.
//! Special Digivolution Condition: [Digivolve] 1 from [Lanamon]
//! Effect: You may digivolve this card from your hand onto one of your blue Tamers as if the Tamer is
//!         a level 3 blue Digimon.
//!         [When Attacking] You may play 1 blue level 3 Digimon card from one of your blue Digimon's
//!         digivolution cards without paying the cost.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §4-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_025::PLAY_GATE;
use crate::decision::prompt::catalog::bt12_025::PLAY_PICK;

/// `(host, stack_index, card)` for every blue-Lv.3 Digimon sitting UNDER the top of one of the
/// controller's BLUE battle-area Digimon (§4-3-2 digivolution card).
fn under_candidates(ctx: &Ctx) -> Vec<(Iid, usize, CardId)> {
    let mut out = Vec::new();
    for inst in digimon_instances(ctx, Filter::your_digimon()) {
        // host must be a BLUE Digimon (effective colours).
        if !ctx
            .game
            .effective_colors(ctx.registry, &inst.iid())
            .contains(&Color::Blue)
        {
            continue;
        }
        for (i, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if d.printed_card_type() == CardType::Digimon
                && d.printed_level().equal_to(3)
                && d.printed_colors().contains(&Color::Blue)
            {
                out.push((inst.iid(), i, source_id.to_string()));
            }
        }
    }
    out
}

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let cands = under_candidates(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(
                    &cands
                        .iter()
                        .map(|&(ref host, position, _)| (host.clone(), position))
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &PLAY_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-025",
    name: "カルマーラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 1,
            name_exact: Some("ラーナモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AQUATIC],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Blue),

        cost: SpiritCost::PrintedLine,

        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] You may play 1 blue level 3 Digimon card from one of your blue Digimon's digivolution cards without paying the cost.",
            "【アタック時】青の自分のデジモンの進化元から、青のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
            "【攻擊時】從我方藍色數碼寶貝的進化元中，1張藍色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
            "【攻击时】可以从我方蓝色数码宝贝的进化源中，不支付费用登场1张Lv.3的蓝色数码宝贝卡牌。",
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

    // A blue Lv.3 sitting as an under-card (the playable target).
    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A blue host carrying the blue Lv.3 under-card.
    static BLUE_HOST: CardDef = CardDef {
        number: "T-BH",
        name: "BlueHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Attacking]: play a blue Lv.3 under-card (from a blue host) as a fresh free Digimon.
    #[test]
    fn attacking_plays_blue_lv3_under_card() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &BLUE_HOST, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // Calmaramon attacker (its own top). Another blue host with a blue Lv.3 under-card.
        g.players[0].battle.push(inst(1, &["BT12-025"], false));
        g.players[0].battle.push(inst(2, &["T-B3", "T-BH"], false)); // under = T-B3
        g.players[1].battle.push(inst(20, &["T-FOE"], true)); // a legal attack target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-B3".to_string()]),
            "the blue Lv.3 under-card was played as a fresh Digimon"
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
        g.players[0].hand = vec!["BT12-025".into()];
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
            Some("BT12-025"),
            "the Hybrid stacked onto the Tamer"
        );
    }
}
