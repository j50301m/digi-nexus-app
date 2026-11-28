//! BT18-024 Calmaramon（カルマーラモン） — Digimon / Blue / Lv.4 / DP 6000 / play cost 6 / Hybrid / Variable /
//!   [Aquatic].
//! Digivolve: Blue Lv.3: Cost 3. (Also onto a [Lanamon] Tamer, see spirit.)
//! Effect: [Special Digivolution Condition] [Digivolve] [Lanamon]: Cost 1
//!         [On Play] [When Digivolving] If level 3 Digimon cards are in this Digimon's digivolution
//!           cards, return 1 of your opponent's level 4 or lower Digimon to the hand. If such aren't,
//!           you may place 1 blue level 3 Digimon card from your hand as this Digimon's bottom
//!           digivolution card.
//! Inherited: [When Attacking] [Once Per Turn] You may return 1 level 3 Digimon to the hand.
//! Security: (none)
//! Q&A: Q2940-2942/Q6596-6598 — spirit-from-Tamer semantics.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_024::INH_RETURN_PICK;
use crate::decision::prompt::catalog::bt18_024::PLACE_PICK;
use crate::decision::prompt::catalog::bt18_024::RETURN_PICK;

/// A blue level-3 Digimon card (the hand place candidate).
fn blue_lv3_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Blue)
        && d.printed_level().equal_to(3)
}

/// Whether THIS card's digivolution cards contain a Lv.3 Digimon card (strictly below the top).
fn has_lv3_under(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(3))
}

fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = Vec::new();
    if has_lv3_under(ctx, me)
        && let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &RETURN_PICK)?
    {
        ops.push(Op::ReturnToHand { iid });
    }
    if ops.is_empty() {
        then_place_if_no_lv3(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            then_place_if_no_lv3(ctx)
        }))
    }
}

fn then_place_if_no_lv3(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if has_lv3_under(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(blue_lv3_digimon))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing); // "you may"
    }
    let opts: Vec<CardId> = cands
        .iter()
        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
        .collect();
    let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first() else {
        return Ok(Outcome::Nothing);
    };
    let Some(&hand_index) = cands.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::PlaceHandCardUnderAsDigivolution {
            host: me,
            hand_index,
            bottom: true,
        },
    ]))
}

/// inherited `[When Attacking][OPT]`: return 1 Lv.3 Digimon to the hand.
fn inherited_return_lv3(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::any_digimon().min_level(3).max_level(3),
        true,
        &INH_RETURN_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT18-024",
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
        // [Special Digivolution Condition] [Digivolve] [Lanamon]: Cost 1 (Digimon name_exact).
        DigivolveReq {
            cost: 1,
            name_exact: Some("ラーナモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AQUATIC],
    attribute: Attribute::Variable,
    // COLOUR spirit: onto a blue Tamer (treated as a Lv.3 blue Digimon) for the printed Lv.3 cost (3).
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: Some(Color::Blue),

        cost: SpiritCost::PrintedLine,
        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] You may return 1 level 3 Digimon to the hand.",
                "【アタック時】[ターンに1回]Lv.3のデジモン1体を手札に戻せる。",
                "【攻擊時】［每回合1次］可將1隻Lv.3的數碼寶貝放回手牌。",
                "【攻击时】[每回合1次]可以将1只Lv.3的数码宝贝放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] If level 3 Digimon cards are in this Digimon's digivolution cards, return 1 of your opponent's level 4 or lower Digimon to the hand. If such aren't, you may place 1 blue level 3 Digimon card from your hand as this Digimon's bottom digivolution card.",
                "【登場時】【進化時】このデジモンの進化元にLv.3のデジモンカードがあるなら、Lv.4以下の相手のデジモン1体を手札に戻す。このデジモンの進化元にLv.3のデジモンカードがないなら、自分の手札から、青のLv.3のデジモンカード1枚をこのデジモンの進化元の下に置ける。",
                "【登場時】【進化時】若此數碼寶貝的進化元中有Lv.3的數碼寶貝卡，將對方1隻Lv.4以下的數碼寶貝放回手牌。若此數碼寶貝的進化元中沒有Lv.3的數碼寶貝卡，從我方手牌中，可將1張藍色Lv.3的數碼寶貝卡放置在此數碼寶貝的進化元下面。",
                "【登场时】【进化时】若此数码宝贝的进化源中存在Lv.3的数码宝贝卡牌，则将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。若此数码宝贝的进化源中没有Lv.3的数码宝贝卡牌，则可以从我方的手牌中，将1张Lv.3的蓝色数码宝贝卡牌置于此数码宝贝进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_return_lv3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A blue Tamer for the colour spirit line.
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "織本泉",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 non-Lv3 source so that without a Lv.3 dv-card the place branch triggers.
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with a Lv.3 dv-card under → return an opp ≤Lv.4 Digimon to hand.
    #[test]
    fn returns_opp_le4_when_lv3_under() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        // Digivolve a Lv.3 (BLUE3) into Calmaramon → BLUE3 becomes a Lv.3 dv-card under it.
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].hand = vec!["BT18-024".into()];
        g.players[0].deck = vec!["T-B3".into()];
        g.players[1].battle.push(inst(20, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opp ≤Lv.4 returned to hand"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-O4"),
            "the opp Digimon is in the opponent's hand"
        );
    }

    // [On Play] with NO Lv.3 dv-card under → place a blue Lv.3 from hand as the bottom dv-card.
    #[test]
    fn places_blue_lv3_from_hand_when_no_lv3_under() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        // Play Calmaramon directly (no dv-cards → no Lv.3 under), with a blue Lv.3 in hand.
        g.players[0].hand = vec!["BT18-024".into(), "T-B3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT18-024"))
            .expect("Calmaramon on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-B3"),
            "blue Lv.3 placed as bottom dv-card"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-B3"),
            "the card left the hand"
        );
    }

    // effect[2] inherited [When Attacking][OPT]: return 1 level 3 Digimon to the hand.
    #[test]
    fn inherited_returns_lv3_digimon_to_hand() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &BLUE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // Calmaramon buried under a top (ActiveAt::Inherited needs it NOT be its own top).
        g.players[0].battle.push(inst(1, &["BT18-024", "T-B4"]));
        g.players[0].battle.push(inst(2, &["T-B3"])); // a Lv.3 Digimon to return
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-B3"),
            "the Lv.3 Digimon returned to hand"
        );
    }

    // COLOUR spirit: Calmaramon onto a blue Tamer (printed Lv.3 cost 3).
    #[test]
    fn spirit_evolves_onto_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BT"]));
        g.players[0].hand = vec!["BT18-024".into()];
        g.players[0].deck = vec!["T-B3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT18-024"),
            "Calmaramon spirit-evolved onto the blue Tamer"
        );
        assert_eq!(c.memory, 3, "printed Lv.3 spirit cost 3 paid (6 → 3)");
    }
}
