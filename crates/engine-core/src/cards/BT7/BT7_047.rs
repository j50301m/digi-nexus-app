//! BT7-047 MetalKabuterimon（ボルグモン） — Green Digimon, Lv.4, DP 6000, play cost 6, Hybrid, [Hybrid]/[Cyborg],
//! Variable.
//! Digivolve: Green Lv.3: Cost 3 / Green Lv.4: Cost 1.
//! Effect: You may digivolve this card from your hand onto one of your green Tamers as if the Tamer
//!         is a level 3 green Digimon for a memory cost of 2.
//!         [When Digivolving] If a card with [Hybrid] in its traits or [J.P. Shibayama] is in this
//!         Digimon's digivolution cards, suspend 1 of your opponent's Digimon with 6000 DP or less.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1580-1586, §8-1-3.

use crate::card_query::catalog::bt7_047 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_047::SUSPEND_PICK;

/// "a card with [Hybrid] in its traits or [J.P. Shibayama] is in this Digimon's digivolution cards":
/// scan the under-stack (every stack card below the top) of `me`.
fn qualifying_digivolution_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            crate::card_query::catalog::bt7_047::TRAIT_EXACT_1.matches(&d)
                || query::NAME_EXACT_J_P_SHIBAYAMA.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !qualifying_digivolution_card(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(6000),
            false,
            &SUSPEND_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT7-047",
    name: "ボルグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    // No `Variable` (Frontier Hybrid attribute) in the engine → `Unknown` (BT4-011/013, BT7-011).
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    // A Frontier ＜Hybrid＞ Digimon carries [Hybrid] as a TRAIT (「特徴に『ハイブリッド体』」) on top
    // of `Form::Hybrid`.
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Green),

        cost: SpiritCost::Memory(2),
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
            "[When Digivolving] If a card with [Hybrid] in its traits or [J.P. Shibayama] is in this Digimon's digivolution cards, suspend 1 of your opponent's Digimon with 6000 DP or less.",
            "【進化時】このデジモンの進化元に、特徴に「ハイブリッド体」を持つカードか「柴山純平」があるとき、DP6000以下の相手のデジモン1体をレストさせる。",
            "【進化時】此數碼寶貝的進化元中，有擁有「混合體」特徵的卡片或「柴山純平」時，使對方1隻DP值6000以下的數碼寶貝休息。",
            "【进化时】当此数码宝贝的进化源中存在拥有“混合体”特征的卡牌或“柴山纯平”时，将对方1只DP不高于6000的数码宝贝转换为休息状态。",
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

    static GREEN_TAMER_JP: CardDef = CardDef {
        number: "T-JP",
        name: "柴山純平",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN_TAMER_PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plaintamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BIGFOE: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M1: spirit-evolve onto a [J.P. Shibayama] Tamer for the FIXED memory cost 2 (not the printed
    // Lv.3 cost 3). The Tamer (named J.P. Shibayama) becomes a digivolution card, so [When
    // Digivolving] sees a qualifying card → suspend the ≤6000 foe (the 8000 one is out of range).
    #[test]
    fn spirit_evolves_for_memory_2_and_suspends() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER_JP, &FOE, &BIGFOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-JP"]));
        g.players[0].hand = vec!["BT7-047".into()];
        g.players[0].deck = vec!["T-JP".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"])); // 6000 — suspendable
        g.players[1].battle.push(inst(11, &["T-BIG"])); // 8000 — out of range
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&11),
                        "the 8000 foe is out of the ≤6000 scope"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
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
            vec!["T-JP".to_string(), "BT7-047".to_string()]
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 2,
            "5 memory − 2 fixed spirit cost"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "≤6000 foe suspended"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended,
            "8000 foe untouched"
        );
    }

    // No qualifying digivolution card ([J.P. Shibayama] / [Hybrid] trait absent) → no suspend.
    // Here the source is a PLAIN green Tamer (not J.P. Shibayama, no [Hybrid] trait).
    #[test]
    fn no_qualifying_card_no_suspend() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER_PLAIN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-PLN"]));
        g.players[0].hand = vec!["BT7-047".into()];
        g.players[0].deck = vec!["T-PLN".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "no qualifying digivolution card → condition false → no suspend"
        );
    }
}
