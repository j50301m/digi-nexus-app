//! BT5-019 Shoutmon DX（シャウトモンDX） — digimon / red / Lv.6 / DP 12000 / play 13 / Mega / Data / [Composite].
//! Digivolve: colors red; cost 4; level 5.
//! Digivolve: colors red; cost 2; level 6.
//! Effect: 【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）【進化時】自分の手札から、赤のデジモンカード1枚をこのデジモンの進化元の1番上に置ける。その後、このデジモンの進化元の「オメガシャウトモン」か「ジークグレイモン」1枚ごとに、DP5000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt5_019 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_019::DELETE_PICK;
use crate::decision::prompt::catalog::bt5_019::PLACE_PICK;

fn box1_blitz(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}

fn is_omnishout_or_zeig(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_OMNISHOUTMON.matches(&d) || query::NAME_EXACT_ZEIGGREYMON.matches(&d)
}

/// The existing under-cards (digivolution cards, excluding the active top) of `me` that match the
/// [OmniShoutmon]/[ZeigGreymon] count predicate.
fn matching_under_count(ctx: &Ctx, me: Iid) -> usize {
    ctx.game.instance(&me).map_or(0, |inst| {
        inst.under_cards(ctx.registry)
            .filter(|(_, d)| is_omnishout_or_zeig(*d))
            .count()
    })
}

fn box2_place_then_delete(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();

    // "you may place 1 red Digimon card from your hand" — labeled yes/no gate, then a mandatory pick.
    let hand = &ctx.game.own_hand();
    let candidate_positions: Vec<usize> = hand
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_colors().contains(&Color::Red)
            })
        })
        .map(|(i, _)| i)
        .collect();
    if !candidate_positions.is_empty() {
        let options: Vec<CardId> = candidate_positions
            .iter()
            .map(|&i| hand[i].clone())
            .collect();
        if let Some(&choice) = ctx
            .pick_from_cards_prompt(options, 0, 1, &PLACE_PICK)?
            .first()
            && let Some(&hand_index) = candidate_positions.get(choice)
        {
            ops.push(Op::PlaceHandCardUnderAsDigivolution {
                host: me.clone(),
                hand_index,
                bottom: false, // "at the TOP of the digivolution cards" = directly below the top
            });
        }
    }

    if ops.is_empty() {
        delete_for_under_cards(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            delete_for_under_cards(ctx, me)
        }))
    }
}

fn delete_for_under_cards(ctx: &Ctx, me: Iid) -> RunResult {
    // This clause chooses one batch from the actual post-placement source count.
    let times = matching_under_count(ctx, me).min(u8::MAX as usize) as u8;
    let mut ops = Vec::new();
    if times > 0 {
        let targets = ctx.pick_digimons_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
            times,
            times,
            &DELETE_PICK,
        )?;
        ops.extend(Simultaneous::Delete { targets }.into_ops());
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "BT5-019",
    name: "シャウトモンDX",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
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
            colors: &[Color::Red],
            level: Some(6),
            cost: 2,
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
    traits: &[crate::TypeTrait::COMPOSITE],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more memory.)",
                "【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）",
                "【進化時】《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）",
                "【进化时】《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may place 1 red Digimon card from your hand at the top of this Digimon's digivolution cards. Then, for each [OmniShoutmon] or [ZeigGreymon] in this Digimon's digivolution cards, delete 1 of your opponent's Digimon with 5000 DP or less.",
                "【進化時】自分の手札から、赤のデジモンカード1枚をこのデジモンの進化元の1番上に置ける。その後、このデジモンの進化元の「オメガシャウトモン」か「ジークグレイモン」1枚ごとに、DP5000以下の相手のデジモン1体を消滅させる。",
                "【進化時】從我方手牌中，可將1張紅色數碼寶貝卡放在此數碼寶貝的進化元最上面。之後，此數碼寶貝的進化元每有1張「奧米加咆哮獸」或「吉克暴龍獸」，消滅對方1隻DP值5000以下的數碼寶貝。",
                "【进化时】可以从我方的手牌中，将1张红色数码宝贝卡牌置于此数码宝贝的进化源最上方。此后，此数码宝贝的进化源中每存在1张“奥米加高吼兽”或“吉克暴龙兽”，消灭对方1只DP不高于5000的数码宝贝。",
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
                run: |ctx| box1_blitz(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| box2_place_then_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OMNISHOUT: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガシャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static RED_HAND: CardDef = CardDef {
        number: "T-RH",
        name: "ジークグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SMALL_FOE: CardDef = CardDef {
        number: "T-SFOE",
        name: "Smallfoe",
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

    // box1 grants Blitz; box2 places a [ZeigGreymon] from hand (so it counts) AND there is already an
    // OmniShoutmon under → 2 deletes of ≤5000 opponents.
    #[test]
    fn places_then_deletes_per_matching_under_card() {
        let reg = Registry::new(vec![&CARD, &OMNISHOUT, &BASE5, &RED_HAND, &SMALL_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        // Source stack already holds an OmniShoutmon under-card → Shoutmon DX over [Base5, OmniShout].
        g.players[0].battle.push(inst(1, &["T-OMNI", "T-BASE5"]));
        g.players[0].hand = vec!["BT5-019".into(), "T-RH".into()]; // a red [ZeigGreymon] to place
        g.players[0].deck = vec!["T-BASE5".into()];
        g.players[1].battle.push(inst(10, &["T-SFOE"]));
        g.players[1].battle.push(inst(11, &["T-SFOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Drive: order box1/box2 (mode), grant resolves; place yes → pick the ZeigGreymon; then a
        // single multi-pick of 2 DISTINCT ≤5000 foes.
        let mut delete_count = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // place yes
                DecisionKind::ChooseCards { .. } => {
                    // The place pick: choose the ZeigGreymon (the only red Digimon left in hand after
                    // BT5-019 was removed by the play).
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .stack()
                            .iter()
                            .any(|c| c == "T-RH")
                    );
                    assert!(!e.game().players[0].hand.iter().any(|c| c == "T-RH"));
                    assert_eq!(
                        (min, max),
                        (2, 2),
                        "delete exactly 2 (OmniShoutmon + placed ZeigGreymon)"
                    );
                    delete_count = options.len();
                    // Pick both ≤5000 foes (distinct).
                    e.answer_choice(Answer::Iids(options.iter().take(2).copied().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            delete_count >= 2,
            "both ≤5000 foes were offered for the 2 deletes"
        );
        let c = e.committed();
        let foes = c.players[1]
            .battle
            .iter()
            .filter(|i| i.iid == 10 || i.iid == 11)
            .count();
        assert_eq!(foes, 0, "both ≤5000 foes deleted");
        // The placed ZeigGreymon is now a digivolution card under Shoutmon DX.
        let zeig_under = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .is_some_and(|i| i.stack().iter().any(|x| x == "T-RH"));
        assert!(
            zeig_under,
            "the red Digimon was placed under as a digivolution card"
        );
    }
}
