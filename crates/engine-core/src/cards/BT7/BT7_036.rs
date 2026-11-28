//! BT7-036 Zephyrmon（シューツモン） — Yellow Digimon, Lv.4, DP 6000, play cost 6, Hybrid, [Birdkin], Variable.
//! Digivolve: Yellow Lv.3: Cost 3 / Yellow Lv.4: Cost 1.
//! Effect: You may digivolve this card from your hand onto one of your yellow Tamers as if the
//!         Tamer is a level 3 yellow Digimon for a memory cost of 2.
//!         [When Digivolving] If a card with [Hybrid] in its traits or [Zoe Orimoto] is in this
//!         Digimon's digivolution cards, all of your Security Digimon get +3000 DP until the end of
//!         your opponent's next turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §13-1-8-3.

use crate::card_query::catalog::bt7_036 as query;
use crate::cards::prelude::*;

/// "a card with [Hybrid] in its traits or [Zoe Orimoto] is in this Digimon's digivolution cards":
/// scan the under-stack (every stack card below the top) of `me`.
fn qualifying_digivolution_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            crate::card_query::catalog::bt7_036::TRAIT_EXACT_1.matches(&d)
                || query::NAME_EXACT_ZOE_ORIMOTO.matches(&d)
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
    Ok(Outcome::Sequence(vec![Op::ModifySecurityDp {
        player: ctx.controller,
        delta: 3000,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-036",
    name: "シューツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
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
        },
        DigivolveReq {
            colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::BIRDKIN],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Yellow),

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
            "[When Digivolving] If a card with [Hybrid] in its traits or [Zoe Orimoto] is in this Digimon's digivolution cards, all of your Security Digimon get +3000 DP until the end of your opponent's next turn.",
            "【進化時】このデジモンの進化元に、特徴に「ハイブリッド体」を持つカードか「織本泉」があるとき、次の相手のターン終了時まで、自分のセキュリティデジモン全てのDPを+3000する。",
            "【進化時】此數碼寶貝的進化元中，有擁有「混合體」特徵的卡片或「織本泉」時，在下一個對方回合結束前，我方安全區數碼寶貝全體的DP值+3000。",
            "【进化时】当此数码宝贝的进化源中存在拥有“混合体”特征的卡牌或“织本泉”时，直到下个对方的回合结束时为止，我方所有安防数码宝贝的DP+3000。",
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

    static YELLOW_TAMER: CardDef = CardDef {
        number: "T-ZOE",
        name: "織本泉",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A plain yellow Lv.4 source (NOT [Hybrid], not [Zoe Orimoto]) for the condition-fails case.
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The §13 checker that battles the revealed Security Digimon.
    static CHECKER: CardDef = CardDef {
        number: "T-CHK",
        name: "Checkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000), // beats a bare 6000 SD; loses to 6000+3000 = 9000
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SECD: CardDef = CardDef {
        number: "T-SECD",
        name: "Secdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Spirit-evolve onto Zoe (a [Zoe Orimoto] Tamer becomes a digivolution card) → the condition is
    // met, so the controller's revealed Security Digimon reads +3000 and beats the checker.
    #[test]
    fn spirit_evolve_then_security_digimon_pumped() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER, &CHECKER, &SECD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ZOE"])); // the Tamer source
        g.players[0].hand = vec!["BT7-036".into()];
        g.players[0].deck = vec!["T-SECD".into()]; // §8-1-3 draw
        g.players[0].security = vec!["T-SECD".into()]; // p0's 6000 Security Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            3,
            "5 − 2 fixed spirit cost"
        );
        // Now p1 attacks the player; the revealed 6000 SD reads 9000 (+3000) and deletes the 8000
        // checker (control: without the pump it would be 6000 < 8000 and the checker survives).
        let mut g2 = e.committed().clone();
        g2.turn = 1; // opponent's turn
        g2.phase = Phase::Main;
        g2.turn_count = 3;
        g2.memory = -3; // memory on p1's side (§16-16: else turn_should_end would block the attack)
        g2.players[1].battle.push(inst(20, &["T-CHK"]));
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(
            e2.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(
            e2.committed().players[1].battle.len(),
            0,
            "checker deleted by 9000 SD"
        );
    }

    // Condition fails: digivolve from a PLAIN yellow Lv.4 (no [Hybrid]/[Zoe Orimoto] under-card) →
    // no security pump (the 6000 SD loses to the 8000 checker).
    #[test]
    fn no_pump_when_condition_unmet() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &CHECKER, &SECD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P4"])); // plain Lv.4 source
        g.players[0].hand = vec!["BT7-036".into()];
        g.players[0].deck = vec!["T-SECD".into()];
        g.players[0].security = vec!["T-SECD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let mut g2 = e.committed().clone();
        g2.turn = 1;
        g2.phase = Phase::Main;
        g2.turn_count = 3;
        g2.memory = -3; // memory on p1's side so the attack is legal (§16-16)
        g2.players[1].battle.push(inst(20, &["T-CHK"]));
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(
            e2.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        // The 6000 SD (no +3000) loses to the 8000 checker, which survives; the SD is trashed.
        assert_eq!(
            e2.committed().players[1].battle.len(),
            1,
            "checker survives — no pump"
        );
        assert_eq!(
            e2.committed().players[0].security.len(),
            0,
            "the SD was checked + trashed"
        );
    }
}
