//! BT9-041 RizeGreymon (X Antibody)（ライズグレイモンX抗体） — Yellow/Red Digimon, Lv.5, DP 8000, play cost 8, Ultimate,
//! [Cyborg]/[X Antibody], Vaccine.
//! Digivolve: Yellow/Red Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 1 from [RizeGreymon]
//!         [When Digivolving] You may play 1 yellow or red Tamer card from your hand without paying
//!           its memory cost. Then, if [RizeGreymon] or [X Antibody] is in this Digimon's
//!           digivolution cards, 1 of your opponent's Digimon gets -2000 DP for the turn for each
//!           yellow or red Tamer you have in play.
//!         [Your Turn] For each Tamer you have in play, this Digimon gets +1000 DP.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1835.

use crate::card_query::catalog::bt9_041 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_041::DEBUFF_PICK;

/// "1 yellow or red Tamer card" — a Tamer whose PRINTED colours include Yellow or Red.
fn yellow_or_red_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && (d.printed_colors().contains(&Color::Yellow) || d.printed_colors().contains(&Color::Red))
}

/// N = the controller's yellow/red Tamers in play (EFFECTIVE colours, so a treated-as-yellow/red
/// Tamer counts).
fn yellow_red_tamers_in_play(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer()) && {
                let cols = ctx.game.effective_colors(ctx.registry, &inst.iid());
                cols.contains(&Color::Yellow) || cols.contains(&Color::Red)
            }
        })
        .count()
}

/// Q1835: whether a digivolution card (below the active top) of `me` has a NAME equal to
/// "ライズグレイモン" or "X Antibody" (alias-aware). The [X Antibody] TRAIT does NOT count.
fn has_named_under_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            query::NAME_EXACT_RIZEGREYMON.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    if let Some(play) = pick_free_play_from_zones_step(ctx, &[Zone::Hand], yellow_or_red_tamer)? {
        return Ok(Outcome::then_sequence(vec![play], |ctx, _| {
            debuff_after_play(ctx)
        }));
    }
    debuff_after_play(ctx)
}

fn debuff_after_play(ctx: &Ctx) -> RunResult {
    if !ctx
        .self_iid
        .clone()
        .clone()
        .is_some_and(|me| has_named_under_card(ctx, me))
    {
        return Ok(Outcome::Nothing);
    }
    let n = yellow_red_tamers_in_play(ctx) as i32;
    if n > 0 {
        let cands = ctx.all_digimons(Filter::opponent_digimon());
        if !cands.is_empty()
            && let Some(iid) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &DEBUFF_PICK)?
                .first()
                .cloned()
        {
            return Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000 * n,
                duration: Duration::ThisTurn,
            }]));
        }
    }
    Ok(Outcome::Nothing)
}
pub static CARD: CardDef = CardDef {
    number: "BT9-041",
    name: "ライズグレイモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [RizeGreymon] — bare-bracket exact name.
        DigivolveReq {
            cost: 1,
            name_exact: Some("ライズグレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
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
            "[When Digivolving] You may play 1 yellow or red Tamer card from your hand without paying its memory cost. Then, if [RizeGreymon] or [X Antibody] is in this Digimon’s digivolution cards, 1 of your opponent's Digimon gets -2000 DP for the turn for each yellow or red Tamer you have in play.",
            "【進化時】自分の手札から、黄か赤のテイマーカード1枚を登場コストを支払わずに登場できる。その後、このデジモンの進化元に、「ライズグレイモン」か「X抗体」があるとき、このターンの間、相手のデジモン1体を、自分の黄か赤のテイマー1体ごとにDP-2000。",
            "【進化時】從我方手牌中，1張黃色或紅色馴獸師卡不需耗費消耗值即可登場。之後，此數碼寶貝的進化元中，有「進昇暴龍獸」或「X抗體」時，在這個回合，我方每有1隻黃色或紅色馴獸師，對方1隻數碼寶貝的DP值-2000。",
            "【进化时】可以从我方的手牌中，不支付费用登场1张黄色或红色驯兽师卡牌。此后，当此数码宝贝的进化源中存在“跃升暴龙兽”或“X抗体”时，本回合中，我方的场上每存在1张黄色或红色驯兽师，对方1只数码宝贝的DP-2000。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_battle(Side::Yours, |inst| {
                    top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
                })
                .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RIZE: CardDef = CardDef {
        number: "T-RIZE",
        name: "ライズグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // off-colour so only the exact-name X-evo line satisfies
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static TAMER_Y: CardDef = CardDef {
        number: "T-TAMY",
        name: "YellowTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // X-evo from [RizeGreymon] (cost 1). With 1 yellow Tamer already in play and the named under-card,
    // the debuff is -2000 * 1. Also decline the optional Tamer play.
    #[test]
    fn x_evo_debuffs_per_tamer_in_play() {
        let reg = Registry::new(vec![&CARD, &RIZE, &TAMER_Y, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-RIZE"])); // off-colour RizeGreymon → X-evo line only
        g.players[0].battle.push(inst(2, &["T-TAMY"])); // 1 yellow Tamer in play
        g.players[0].hand = vec!["BT9-041".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"]));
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the Tamer play
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            7000,
            "9000 - 2000 (1 Tamer)"
        );
    }

    // persistent [Your Turn]: +1000 DP per Tamer in play. With RizeGreymon X on the field as the top
    // and 1 Tamer, its effective DP is 8000 + 1000 = 9000 on its own turn.
    #[test]
    fn your_turn_plus_per_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER_Y]);
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT9-041"]));
        g.players[0].battle.push(inst(2, &["T-TAMY"])); // 1 Tamer
        g.turn = 0; // its own turn
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            9000,
            "8000 + 1000 (1 Tamer)"
        );
        g.turn = 1; // opponent's turn → no bonus
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "no [Your Turn] bonus off-turn"
        );
    }

    #[test]
    fn optional_tamer_play_finishes_before_debuff_choice() {
        for play in [true, false] {
            let reg = Registry::new(vec![&CARD, &RIZE, &TAMER_Y, &FOE, &FILL]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 8;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &[RIZE.number]));
            g.players[0].battle.push(inst(2, &[TAMER_Y.number]));
            g.players[0].hand = vec![CARD.number.into(), "T-TAMY".into()];
            g.players[0].deck = vec![FILL.number.into(); 3];
            g.players[1].battle.push(inst(10, &[FOE.number]));
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut saw_gate = false;
            let mut saw_debuff = false;
            for _ in 0..16 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                result = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseCards {
                        options, min: 0, ..
                    } => {
                        saw_gate = true;
                        let index = options.iter().position(|c| c == "T-TAMY").unwrap();
                        e.answer_choice(Answer::Indices(if play { vec![index] } else { vec![] }))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        saw_debuff = true;
                        assert!(options.contains(&10));
                        assert_eq!(
                            e.game().players[0].battle.len(),
                            2 + usize::from(play),
                            "play completed before DP question"
                        );
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected {other:?}"),
                };
            }
            assert_eq!(result, StepResult::Idle);
            assert!(saw_gate && saw_debuff);
            assert_eq!(
                crate::effective_dp(e.committed(), &reg, 10),
                FOE.dp.test_value() - 2000 * (1 + i32::from(play))
            );
            assert_eq!(
                e.committed().players[0]
                    .hand
                    .iter()
                    .filter(|c| c.as_str() == "T-TAMY")
                    .count(),
                usize::from(!play)
            );
        }
    }
}
