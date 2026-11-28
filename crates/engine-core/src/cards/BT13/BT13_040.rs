//! BT13-040 Magnamon（マグナモン） — Digimon / Yellow,Blue / Lv.4 / DP 7000 / play 7 / Armor Form / Free
//! Traits: Holy Warrior · Royal Knight
//! Digivolve: Yellow 4 from Lv.3; [Special Digivolution Condition] [Digivolve] 3 from [Veemon].
//! [Effect]
//!   ＜Blocker＞ (when an opponent's Digimon attacks, you may suspend this Digimon to force the
//!     opponent to attack it instead).
//!   [All Turns] When this Digimon would leave the battle area, ＜Draw 1＞. Then, you may play 1
//!     [Veemon] from your hand or this Digimon's digivolution cards without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)

use crate::card_query::catalog::bt13_040 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_040::PLAY_PICK;

/// A [Veemon] Digimon card — §2-3-1-2: bare brackets name the card exactly, so ExVeemon is not one.
fn is_veemon(d: LiveCard<'_>) -> bool {
    d.is_digimon_card() && query::NAME_EXACT_VEEMON.matches(&d)
}

/// [All Turns] When this would leave (GG3 `WouldLeaveSelf`): ＜Draw 1＞, then you may free-play 1
/// [Veemon] from hand or this Digimon's digivolution cards.
fn would_leave_self(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Draw { player: p, n: 1 }],
        move |ctx, _| play_veemon(ctx, me),
    ))
}

fn play_veemon(ctx: &Ctx, me: Iid) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // Unified candidate list: hand [Veemon] + this Digimon's under-card [Veemon] (strictly below the
    // top). The host is still on the field here (the leave runs before the stack scatters).
    let mut cands: Vec<(SelectionSource, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(is_veemon) {
            cands.push((SelectionSource::Hand(i), c.clone()));
        }
    }
    if let Some(inst) = ctx.game.instance(&me) {
        for (pos, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if is_veemon(d) {
                cands.push((
                    SelectionSource::Under {
                        host: me.clone(),
                        position: pos,
                    },
                    source_id.to_string(),
                ));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing); // The mandatory draw has already resolved.
    }
    let Some(selected) = ctx
        .for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.choose_card_sources_prompt(
                &cands
                    .iter()
                    .map(|(source, _)| source.clone())
                    .collect::<Vec<_>>(),
                (0, 1),
                &PLAY_PICK,
            ),
        )?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Sequence(ops));
    };
    match selected {
        SelectedSource::Hand(index) => ops.push(Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }),
        SelectedSource::Under(card) => ops.push(Op::PlayUnderCardAsDigimon {
            card,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }),
        _ => {}
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-040",
    name: "マグナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Free,
    form: Form::Armor,
    // Lv.4, off the printed card. It read Lv.6 here, which no Armor Form Digimon is.
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 3 from [Veemon] (bare bracket = exact name).
        DigivolveReq {
            name_exact: Some("ブイモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns]",
            "【お互いのターン】",
            "【雙方回合】",
            "【双方的回合】",
        )),
        text: PromptText::new(
            "[All Turns] When this Digimon would leave the battle area, ＜Draw 1＞. Then, you may play 1 [Veemon] from your hand or this Digimon's digivolution cards without paying the cost.",
            "【お互いのターン】このデジモンがバトルエリアを離れるとき、≪1ドロー≫。その後、自分の手札か、このデジモンの進化元から、「ブイモン」1枚をコストを支払わずに登場できる。",
            "【雙方回合】此數碼寶貝離開對戰區時，《1抽》。之後，從我方手牌中、或此數碼寶貝的進化元中，1張「V仔獸」不需耗費消耗值即可登場。",
            "【双方的回合】当此数码宝贝将要离开战斗区时，《抽1张卡》。此后，可以从我方手牌或此数码宝贝的进化源中，不支付费用登场1张“V仔兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::WouldLeaveSelf,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_leave_self(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEE: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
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
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    static EXVEE: CardDef = CardDef {
        number: "T-EXVEE",
        name: "エクスブイモン",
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

    // §2-3-1-2: 「ブイモン」 in bare brackets is the card named Veemon; ExVeemon's name merely contains it.
    #[test]
    fn exveemon_is_not_a_veemon_candidate() {
        let reg = Registry::new(vec![&CARD, &EXVEE, &FOE, &FILLER]);
        let mut g = base();
        g.turn = 1;
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["T-EXVEE", "BT13-040"]));
        g.players[0].deck = vec!["T-EXVEE".into()];
        g.players[1].battle.push(inst(21, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 21 });
        for _ in 0..20 {
            if r == StepResult::Idle {
                break;
            }
            r = match e
                .decision()
                .expect("question")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("no [Veemon] anywhere: the play question must not be asked")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.game().players[0].hand,
            ["T-EXVEE"],
            "the draw still happened"
        );
        assert!(
            e.game().players[0].battle.is_empty(),
            "neither the drawn nor the under-card ExVeemon was played"
        );
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT13-040"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // GG3: when Magnamon would leave (here an effect Delete), it ＜Draw 1＞ and may play a [Veemon]
    // from its OWN under-cards for free — the Veemon enters the battle area, Magnamon still leaves.
    #[test]
    fn would_leave_draws_and_plays_veemon_from_under() {
        let reg = Registry::new(vec![&CARD, &VEE, &FOE, &FILLER]);
        let mut g = base();
        g.turn = 1; // p1's turn — p1's effect deletes p0's Magnamon (an effect leave)
        g.turn_count = 5;
        g.memory = -3;
        // p0 Magnamon (iid 1) with a [Veemon] under-card.
        g.players[0].battle.push(inst(1, &["T-VEE", "BT13-040"]));
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        // p1 has the deleter Option in hand + a field source for §4-22.
        g.players[1].battle.push(inst(20, &["T-FILL"]));
        g.players[1].hand = vec![]; // p1 activates a field Digimon's [Main] deleter instead
        // Use a p1 battle Digimon whose [Main] deletes iid 1.
        g.players[1].battle.push(inst(21, &["T-FOE"]));
        let before_deck = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 21 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play the Veemon
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Magnamon still left (no prevent)"
        );
        assert_eq!(c.players[0].deck.len(), before_deck - 1, "＜Draw 1＞ fired");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-VEE".to_string()]),
            "the [Veemon] under-card was played to the battle area for free"
        );
    }

    // GG3: declining the "you may" still draws but plays nothing.
    #[test]
    fn would_leave_declined_only_draws() {
        let reg = Registry::new(vec![&CARD, &VEE, &FOE, &FILLER]);
        let mut g = base();
        g.turn = 1;
        g.turn_count = 5;
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["T-VEE", "BT13-040"]));
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(21, &["T-FOE"]));
        let before_deck = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 21 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                } // decline the Veemon play
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            before_deck - 1,
            "＜Draw 1＞ still fired"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-VEE".to_string()]),
            "no Veemon was played (declined)"
        );
    }
    #[test]
    fn drawn_veemon_is_available_before_the_leave_finishes() {
        let reg = Registry::new(vec![&CARD, &VEE, &FOE, &FILLER]);
        let mut g = base();
        g.turn = 1;
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["BT13-040"]));
        g.players[0].deck = vec!["T-VEE".into()];
        g.players[1].battle.push(inst(21, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 21 });
        let mut saw = false;
        for _ in 0..20 {
            if r == StepResult::Idle {
                break;
            }
            r = match e
                .decision()
                .expect("question")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    assert_eq!(e.game().players[0].hand, ["T-VEE"]);
                    assert!(e.game().players[0].deck.is_empty());
                    assert!(e.game().players[0].battle.iter().any(|i| i.iid == 1));
                    saw = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert!(saw);
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == ["T-VEE"])
        );
        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
    }
}
