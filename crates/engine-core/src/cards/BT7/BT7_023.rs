//! BT7-023 Korikakumon（ブリザーモン） — Blue Digimon, Lv.4, DP 6000, play cost 6, Hybrid, [Beast], Variable.
//! Digivolve: Blue Lv.3: Cost 3 / Blue Lv.4: Cost 1.
//! Effect: You may digivolve this card from your hand onto one of your blue Tamers as if the Tamer is
//!         a level 3 blue Digimon for a memory cost of 2.
//!         [When Digivolving] If a card with [Hybrid] in its traits or [Tommy Himi] is in this
//!         Digimon's digivolution cards, 1 of your opponent's Digimon with no digivolution cards
//!         can't attack or block until the end of their next turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1544.

use crate::card_query::catalog::bt7_023 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_023::LOCK_PICK;

/// "a card with [Hybrid] in its traits or [Tommy Himi] is in this Digimon's digivolution cards".
fn qualifying_digivolution_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            crate::card_query::catalog::bt7_023::TRAIT_EXACT_1.matches(&d)
                || query::NAME_EXACT_TOMMY_HIMI.matches(&d)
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
    // "1 of your opponent's Digimon with no digivolution cards".
    let Some(victim) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_digivolution_cards(0),
        false,
        &LOCK_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    // "can't attack or block until the end of their next turn" — relative to this controller, the
    // opponent's NEXT turn.
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: victim.clone(),
            restriction: Restriction::Attack,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        },
        Op::Restrict {
            iid: victim,
            restriction: Restriction::Block,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-023",
    name: "ブリザーモン",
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
    traits: &[crate::TypeTrait::BEAST],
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
            "[When Digivolving] If a card with [Hybrid] in its traits or [Tommy Himi] is in this Digimon's digivolution cards, 1 of your opponent's Digimon with no digivolution cards can't attack or block until the end of their next turn.",
            "【進化時】このデジモンの進化元に、特徴に「ハイブリッド体」を持つカードか「氷見友樹」があるとき、次の相手のターン終了時まで、進化元を持たない相手のデジモン1体はアタックとブロックができない。",
            "【進化時】此數碼寶貝的進化元中，有擁有「混合體」特徵的卡片或「冰見友樹」時，在下一個對方回合結束前，對方1隻沒有進化元的數碼寶貝不能攻擊和格擋。",
            "【进化时】当此数码宝贝的进化源中存在拥有“混合体”特征的卡牌或“冰见友树”时，直到下个对方的回合结束时为止，对方1只没有进化源的数码宝贝无法进行攻击和阻挡。",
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

    static TOMMY_TAMER: CardDef = CardDef {
        number: "T-TOMMY",
        name: "氷見友樹",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_NO_DIGI: CardDef = CardDef {
        number: "T-FOE0",
        name: "Foe0mon",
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

    // M1 spirit + [When Digivolving]: with [Tommy Himi] under it, lock an opponent Digimon with no
    // digivolution cards out of attacking AND blocking (an opponent WITH a digivolution card is not a
    // legal target).
    #[test]
    fn spirit_evolves_then_locks_no_digivolution_foe() {
        let reg = Registry::new(vec![&CARD, &TOMMY_TAMER, &FOE_NO_DIGI, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-TOMMY"]));
        g.players[0].hand = vec!["BT7-023".into()];
        g.players[0].deck = vec!["T-TOMMY".into()]; // §8-1-3 draw
        // Opp 10: no digivolution cards (lockable). Opp 11: has a digivolution card (NOT a target).
        g.players[1].battle.push(inst(10, &["T-FOE0"]));
        g.players[1].battle.push(inst(11, &["T-UNDER", "T-FOE0"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the no-digivolution-cards foe is a target"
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
        assert_eq!(crate::memory_from(c, 0), 3, "5 − 2 fixed spirit cost");
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can't attack"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "can't block"
        );
    }

    // No qualifying digivolution card under it → no lock at all (no target pick offered).
    #[test]
    fn no_lock_without_qualifying_digivolution_card() {
        static PLAIN_TAMER: CardDef = CardDef {
            number: "T-BTMR",
            name: "Bluetamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN_TAMER, &FOE_NO_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BTMR"]));
        g.players[0].hand = vec!["BT7-023".into()];
        g.players[0].deck = vec!["T-BTMR".into()];
        g.players[1].battle.push(inst(10, &["T-FOE0"]));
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
        let mods = crate::collect_modifiers(e.committed(), &reg, 10);
        assert!(
            !mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "no lock applied"
        );
    }
}
