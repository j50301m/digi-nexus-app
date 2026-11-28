//! BT7-021 Kumamon（チャックモン） — Blue Digimon, Lv.4, DP 4000, play cost 5, Hybrid, [Beastkin], Variable.
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: You may digivolve this card from your hand onto one of your blue Tamers as if the Tamer is
//!         a level 3 blue Digimon.
//!         [When Digivolving] Trash 1 digivolution card from the bottom of 1 of your opponent's
//!         Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_021::TRASH_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "1 of your opponent's Digimon": Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    let targets: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if targets.is_empty() {
        return Ok(Outcome::Nothing); // no opponent Digimon at all
    }
    let Some(victim) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &TRASH_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
        iid: victim,
        count: Declared::Fixed(1),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-021",
    name: "チャックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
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
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Trash 1 digivolution card from the bottom of 1 of your opponent's Digimon.",
            "【進化時】相手のデジモン1体の進化元を、下から1枚破棄する。",
            "【進化時】從最下面廢除對方1隻數碼寶貝的進化元卡1張。",
            "【进化时】丢弃对方1只数码宝贝最下方的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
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
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M1: spirit-evolve Kumamon onto a blue Tamer for the printed Lv.3 cost (2). The Tamer becomes a
    // digivolution card; `[When Digivolving]` trashes the bottom digivolution card of an opponent
    // Digimon (the [UNDER] card under its top).
    #[test]
    fn spirit_evolves_for_printed_cost_then_trashes_bottom_digivolution() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FOE, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BTMR"])); // a blue Tamer
        g.players[0].hand = vec!["BT7-021".into()];
        g.players[0].deck = vec!["T-BTMR".into()]; // §8-1-3 draw
        // Opp Digimon: top FOE over an UNDER digivolution card.
        g.players[1].battle.push(inst(10, &["T-UNDER", "T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let stacked = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("stack");
        assert_eq!(
            stacked.stack(),
            vec!["T-BTMR".to_string(), "BT7-021".to_string()]
        );
        assert_eq!(
            crate::memory_from(c, 0),
            3,
            "5 memory − 2 printed Lv.3 cost"
        );
        // The opponent's bottom digivolution card (UNDER) was trashed; only the top remains.
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe");
        assert_eq!(
            foe.stack(),
            vec!["T-FOE".to_string()],
            "bottom digivolution card trashed"
        );
    }

    // A blue Hybrid can't Spirit-Evolve onto a RED Tamer.
    #[test]
    fn cannot_spirit_evolve_onto_red_tamer() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-RTMR"]));
        g.players[0].hand = vec!["BT7-021".into()];
        let reader = crate::sim::Reader::new(&g, &reg);
        assert!(
            !reader.can_digivolve(0, 0, 1),
            "a blue Hybrid can't Spirit-Evolve onto a RED Tamer"
        );
    }

    // [When Digivolving] is skipped when no opponent Digimon has a digivolution card.
    #[test]
    fn no_trash_when_opponent_has_no_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BTMR"]));
        g.players[0].hand = vec!["BT7-021".into()];
        g.players[0].deck = vec!["T-BTMR".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"])); // no digivolution cards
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "a bare Digimon is still offered (Q2007)");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // The foe's lone top card is untouched.
        assert_eq!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .stack(),
            vec!["T-FOE".to_string()]
        );
    }
}
