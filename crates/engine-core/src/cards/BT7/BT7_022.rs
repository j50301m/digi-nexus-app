//! BT7-022 KendoGarurumon（ガルムモン） — Blue Digimon, Lv.4, DP 6000, play cost 6, Hybrid, [Cyborg], Variable.
//! Digivolve: Blue Lv.3: Cost 3 / Blue Lv.4: Cost 1.
//! Effect: You may digivolve this card from your hand onto one of your blue Tamers as if the Tamer is
//!         a level 3 blue Digimon for a memory cost of 2.
//!         [When Digivolving] If a card with [Hybrid] in its traits or [Koji Minamoto] is in this
//!         Digimon's digivolution cards, this Digimon gains ＜Jamming＞ for the turn. (This Digimon
//!         can't be deleted in battles against Security Digimon.)
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1530-1536.

use crate::card_query::catalog::bt7_022 as query;
use crate::cards::prelude::*;

/// "a card with [Hybrid] in its traits or [Koji Minamoto] is in this Digimon's digivolution cards":
/// scan the under-stack (every stack card below the top) of `me`.
fn qualifying_digivolution_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            crate::card_query::catalog::bt7_022::TRAIT_EXACT_1.matches(&d)
                || query::NAME_EXACT_KOJI_MINAMOTO.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !qualifying_digivolution_card(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::Jamming,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-022",
    name: "ガルムモン",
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
            colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Blue),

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
            "[When Digivolving] If a card with [Hybrid] in its traits or [Koji Minamoto] is in this Digimon's digivolution cards, this Digimon gains ＜Jamming＞ for the turn. (This Digimon can't be deleted in battles against Security Digimon.)",
            "【進化時】このデジモンの進化元に、特徴に「ハイブリッド体」を持つカードか「源輝二」があるとき、このターンの間、このデジモンは≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）を得る。",
            "【進化時】此數碼寶貝的進化元中，有擁有「混合體」特徵的卡片或「源輝二」時，在這個回合，此數碼寶貝獲得《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）。",
            "【进化时】当此数码宝贝的进化源中存在拥有“混合体”特征的卡牌或“源辉二”时，本回合中，此数码宝贝获得《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）效果。",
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

    static BLUE_TAMER_KOJI: CardDef = CardDef {
        number: "T-KOJI",
        name: "源輝二",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER_PLAIN: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M1: spirit-evolve onto a [Koji Minamoto] Tamer for the FIXED memory cost of 2 (not the printed
    // Lv.3 cost 3). The Koji Tamer becomes a digivolution card, so `[When Digivolving]` grants
    // ＜Jamming＞ this turn.
    #[test]
    fn spirit_evolves_for_memory_2_and_grants_jamming_with_koji() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER_KOJI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-KOJI"]));
        g.players[0].hand = vec!["BT7-022".into()];
        g.players[0].deck = vec!["T-KOJI".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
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
            vec!["T-KOJI".to_string(), "BT7-022".to_string()]
        );
        assert_eq!(
            crate::memory_from(c, 0),
            3,
            "5 memory − 2 fixed spirit cost"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Jamming),
            "［Koji Minamoto］under it → ＜Jamming＞ this turn"
        );
    }

    // No qualifying digivolution card (a plain blue Tamer, no [Hybrid]/[Koji] under it) → no ＜Jamming＞.
    #[test]
    fn no_jamming_without_qualifying_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BTMR"]));
        g.players[0].hand = vec!["BT7-022".into()];
        g.players[0].deck = vec!["T-BTMR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // A plain Tamer (not [Hybrid] / not [Koji Minamoto]) under it → no keyword.
        assert!(
            !crate::has_keyword(e.committed(), &reg, 1, Property::Jamming),
            "no qualifying digivolution card ⇒ no ＜Jamming＞"
        );
    }
}
