//! EX3-074 Examon（エグザモン） — Green/Blue Digimon, Lv.7, DP 15000, play cost 15, Mega, Data,
//!   [Holy Warrior]/[Royal Knight], rarity SEC.
//! Digivolve: Green/Blue Lv.6, cost 5 (§4-24 OR → two single-colour lines).
//! [Special Digivolution Condition] [DNA Digivolve]0 from green Lv.6 + blue Lv.6.
//! Effect: [When Digivolving] You may place 1 green or blue Digimon card with [Dramon] in its name
//!         from your hand under this Digimon as its bottom digivolution card. When DNA digivolving,
//!         you may play 1 green or blue Digimon card with [Dramon] in its name and 12000 DP or less
//!         from your hand without paying the cost.
//!         [All Turns][Once Per Turn] When this Digimon becomes suspended, unsuspend it, and suspend
//!         1 of your opponent's Digimon.
//! Inherited: (none) / Security: (none)
//! Q&A: Q3436 — the "place 1 … under this Digimon" half activates on a NORMAL digivolve AND on a DNA
//!       digivolve; the "play 1 … from your hand without paying the cost" half activates ONLY when
//!       DNA digivolving.

use crate::card_query::catalog::ex3_074 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_074::PLACE_PICK;
use crate::decision::prompt::catalog::ex3_074::PLAY_PICK;
use crate::decision::prompt::catalog::ex3_074::SUSPEND_OPP_PICK;

/// A green or blue Digimon card with [Dramon] in its name (off-field read = printed colours/name).
fn green_or_blue_dramon(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && def
            .printed_colors()
            .iter()
            .any(|c| matches!(c, Color::Green | Color::Blue))
        && query::NAME_CONTAINS_1.matches(&def)
}

/// The `[When Digivolving]` box: place-under (always) + DNA-only free play.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Event::Digivolved { iid, dna, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing); // "[When Digivolving]" is this Digimon's own trigger
    }
    // Part (a): "you may place 1 green/blue [Dramon] Digimon from hand under this" (normal AND DNA).
    let mut place_cands: Vec<(usize, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(green_or_blue_dramon) {
                place_cands.push((i, c.clone()));
            }
        }
    }
    let mut ops = Vec::new();
    if !place_cands.is_empty() {
        let opts: Vec<CardId> = place_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&(idx, _)) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?
            .first()
            .and_then(|&j| place_cands.get(j))
        {
            ops.push(Op::PlaceHandCardUnderAsDigivolution {
                host: me,
                hand_index: idx,
                bottom: true,
            });
        }
    }
    if dna && !ops.is_empty() {
        Ok(Outcome::then_sequence(ops, |ctx, _| play_dramon(ctx)))
    } else if dna {
        play_dramon(ctx)
    } else {
        Ok(ops_or_nothing(ops))
    }
}

fn play_dramon(ctx: &Ctx) -> RunResult {
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| green_or_blue_dramon(d) && d.dp().matches(|dp| dp <= 12000))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&(index, _)) = ctx
        .for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
        )?
        .first()
        .and_then(|&pick| cands.get(pick))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: ctx.controller,
        zone: Zone::Hand,
        index,
        payment: Payment::WithoutPaying,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

/// `[All Turns][Once Per Turn]`: when THIS becomes suspended → unsuspend it + suspend 1 opponent.
fn on_suspended(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Digimon becomes suspended"
    }
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: me }],
        |ctx, _| {
            Ok(ops_or_nothing(
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_OPP_PICK)?
                    .map(|iid| Op::Suspend { iid })
                    .into_iter()
                    .collect(),
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-074",
    name: "エグザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        // Printed Green/Blue Lv.6 cost 5 = §4-24 colour OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(6),
        },
        cost: 0,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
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
                "[When Digivolving] You may place 1 green or blue Digimon card with [Dramon] in its name from your hand under this Digimon as its bottom digivolution card. When DNA digivolving, you may play 1 green or blue Digimon card with [Dramon] in its name and 12000 DP or less from your hand without paying the cost.",
                "【進化時】自分の手札から、名称に「ドラモン」を含む緑か青のデジモンカード1枚をこのデジモンの進化元の下に置ける。ジョグレス進化していたとき、自分の手札から、DP12000以下の名称に「ドラモン」を含む緑か青のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張名稱包含「龍獸」綠色或藍色的數碼寶貝卡可以放置在此數碼寶貝的進化元下面。合體進化時，從我方手牌中，1張DP值12000以下名稱包含「龍獸」綠色或藍色的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，将1张名称中包含“龙兽”的绿色或蓝色数码宝贝卡牌置于此数码宝贝的进化源最下方。当进行了合步进化时，可以从我方的手牌中，不支付费用登场1张DP不高于12000的名称中包含“龙兽”的绿色或蓝色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When this Digimon becomes suspended, unsuspend it, and suspend 1 of your opponent's Digimon.",
                "【お互いのターン】［ターンに1回］このデジモンがレストしたとき、このデジモンをアクティブにし、相手のデジモン1体をレストさせる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，將此數碼寶貝置為活動狀態，並使對方1隻數碼寶貝休息。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，将此数码宝贝转换为活跃状态，并将对方的1只数码宝贝转换为休息状态。",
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
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN6: CardDef = CardDef {
        number: "T-G6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static BLUE6: CardDef = CardDef {
        number: "T-B6",
        name: "Blue6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // Green/blue [Dramon] Digimon for the place-under (a) and the DNA free-play (b).
    static DRA_A: CardDef = CardDef {
        number: "T-DRA",
        name: "ウイングドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static DRA_B: CardDef = CardDef {
        number: "T-DRB",
        name: "スレイヤードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000), // exactly 12000 → still eligible for the free play
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p0 [Main] Digimon that suspends iid 1 (drives the [When Suspended] reactor).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [DNA Digivolve] green Lv.6 + blue Lv.6 → [When Digivolving]: place 1 [Dramon] under Examon AND
    // (DNA) play another [Dramon] ≤12000 DP for free.
    #[test]
    fn dna_digivolve_places_and_plays_dramon() {
        let reg = Registry::new(vec![&CARD, &GREEN6, &BLUE6, &DRA_A, &DRA_B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-G6"], false)); // green Lv.6 source
        g.players[0].battle.push(inst(2, &["T-B6"], false)); // blue Lv.6 source
        g.players[0].hand = vec!["EX3-074".into(), "T-DRA".into(), "T-DRB".into()];
        g.players[0].deck = vec!["T-G6".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        let mut gates = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                gates += 1;
                if gates == 2 {
                    assert!(e.game().players[0].battle.iter().any(|i| {
                        i.stack_top().is_some_and(|card| card == "EX3-074")
                            && i.stack_bottom().is_some_and(|card| card == "T-DRA")
                    }));
                }
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gates += 1;
                    if gates == 2 {
                        assert!(e.game().players[0].battle.iter().any(|i| {
                            i.stack_top().is_some_and(|card| card == "EX3-074")
                                && i.stack_bottom().is_some_and(|card| card == "T-DRA")
                        }));
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                // The place pick (2 options) → pick T-DRA (option 0). The play pick auto-resolves.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let examon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX3-074"))
            .expect("Examon on field");
        assert_eq!(
            examon.stack_bottom().map(String::as_str),
            Some("T-DRA"),
            "the [Dramon] was placed as the bottom digivolution card"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DRB")),
            "the DNA free-play played the other [Dramon]"
        );
        // Both [Dramon] cards left the hand (a §8-2-3 digivolve draw may have added an unrelated card).
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DRA".to_string()),
            "the placed [Dramon] left the hand"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DRB".to_string()),
            "the free-played [Dramon] left the hand"
        );
    }

    // A NORMAL digivolve fires only part (a): place-under happens, but NO free play (Q3436).
    #[test]
    fn normal_digivolve_places_only_no_free_play() {
        let reg = Registry::new(vec![&CARD, &GREEN6, &DRA_A, &DRA_B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 20; // covers the Lv.6→7 digivolve cost 5
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-G6"], false)); // green Lv.6 to digivolve FROM
        g.players[0].hand = vec!["EX3-074".into(), "T-DRA".into(), "T-DRB".into()];
        g.players[0].deck = vec!["T-G6".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut choose_cards_seen = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => {
                    choose_cards_seen += 1;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            choose_cards_seen, 1,
            "only the place-under pick was offered (no DNA free play)"
        );
        let c = e.committed();
        let examon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX3-074"))
            .expect("Examon on field");
        assert_eq!(
            examon.stack_bottom().map(String::as_str),
            Some("T-DRA"),
            "the [Dramon] was placed under"
        );
        // T-DRB stays in hand (no free play on a normal digivolve).
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DRB".to_string()),
            "the second [Dramon] stays in hand (normal digivolve)"
        );
    }

    // [All Turns][Once Per Turn]: when Examon becomes suspended → it unsuspends and suspends an
    // opponent Digimon.
    #[test]
    fn when_suspended_unsuspends_self_and_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX3-074"], false)); // Examon (the reactor)
        g.players[0].battle.push(inst(2, &["T-SUS"], false)); // suspends Examon
        g.players[1].battle.push(inst(9, &["T-OPP"], false)); // the reactor's suspend target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        !e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .is_some_and(|i| i.suspended),
                        "Examon unsuspends before choosing the opponent to suspend"
                    );
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Examon unsuspended itself"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "an opponent Digimon was suspended"
        );
    }
}
