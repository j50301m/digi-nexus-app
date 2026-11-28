//! BT9-083 Omnimon: Merciful Mode（オメガモン：マーシフルモード） — White Digimon, Lv.7, DP 15000, play cost 15, Mega,
//! [Holy Warrior], Vaccine.
//! Digivolve: Red/Blue/Yellow/Green Lv.6: Cost 6 (any of those colours, §8-1-2-1 OR) PLUS the
//!            [Special Digivolution Condition] line.
//! Effect: [Special Digivolution Condition] [Digivolve] 3 if name contains [Omnimon]
//!         [When Digivolving] For each card with [Mega] in their traits in this Digimon's digivolution
//!           cards, delete 1 of your opponent's Digimon. Then, place 10 cards from your opponent's
//!           trash at the bottom of their deck in any order.
//!         [Start of Your Turn] Trash the top card of this Digimon. If you do, trash the top card of
//!           your opponent's security stack.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1880, Q1881, Q1882, Q1883, Q1884, Q1885, Q1886, §15-9, §2-3-1-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_083::DELETE_PICK;
use crate::decision::prompt::catalog::bt9_083::PLACE_PICK;

/// The digivolution cards (under-stack) of `me` whose FORM is Mega. Reads the host's stack below the
/// active top (the §4-3-2 digivolution cards). Empty / unknown → `0`.
fn mega_under_count(ctx: &Ctx, me: Iid) -> usize {
    ctx.game.instance(&me).map_or(0, |inst| {
        inst.under_cards(ctx.registry)
            // 「特徴に『究極体』を持つ」 — a TRAIT read (§2-3-2), so it must go through
            // `base_traits`: a raw `form ==` compare misses a §2-3-4-2 `(Rule) Trait` grant.
            .filter(|(_, d)| crate::card_query::catalog::bt9_083::TRAIT_EXACT_1.matches(d))
            .count()
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The number of repetitions is fixed initially; each target is chosen on the current board.
    delete_per_mega(ctx, mega_under_count(ctx, me))
}

fn delete_per_mega(ctx: &Ctx, remaining: usize) -> RunResult {
    if remaining > 0 {
        let pool = ctx.all_digimons(Filter::opponent_digimon());
        if !pool.is_empty()
            && let Some(iid) = ctx
                .pick_from_iids_prompt(pool, 1, 1, &DELETE_PICK)?
                .first()
                .cloned()
        {
            return Ok(Outcome::then_sequence(
                vec![Op::Delete { iid }],
                move |ctx, _| delete_per_mega(ctx, remaining - 1),
            ));
        }
    }
    place_ten(ctx)
}

fn place_ten(ctx: &Ctx) -> RunResult {
    let player = 1 - ctx.controller;
    let trash = ctx.game.trash(player);
    if trash.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let chosen = if trash.len() <= 10 {
        (0..trash.len()).collect::<Vec<_>>()
    } else {
        ctx.pick_from_cards_prompt(trash.to_vec(), 10, 10, &PLACE_PICK)?
    };
    Ok(Outcome::Sequence(vec![Op::Simultaneous(
        Simultaneous::ReturnTrashToDeck {
            order: PlacementOrder::Choose,
            selections: vec![(player, chosen)],
            bottom: true,
        },
    )]))
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Q1885: a bare top cannot be trashed by this procedure. A face-down card underneath counts
    // (§4-3-2): the top is trashed, the face-down card becomes the top, and the next rule check
    // trashes the pile (§17-1-3-2-4).
    if common::digivolution_card_count(ctx.game, &me) == 0 {
        return Ok(Outcome::Nothing);
    }
    let player = 1 - ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopOfStack { iid: me }],
        move |_ctx, applied| {
            Ok(if applied.took_effect(0) {
                Outcome::Sequence(vec![Op::TrashSecurityTop { player, n: 1 }])
            } else {
                Outcome::Nothing
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-083",
    name: "オメガモン：マーシフルモード",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        // RedBlueYellowGreen 6 from Lv.6 — a §8-1-2-1 OR colour line = four single-colour lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 3 if name contains [Omnimon].
        DigivolveReq {
            name: Some("オメガモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_WARRIOR],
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
                "[When Digivolving] For each card with [Mega] in their traits in this Digimon’s digivolution cards, delete 1 of your opponent’s Digimon. Then, place 10 cards from your opponent’s trash at the bottom of their deck in any order.",
                "【進化時】このデジモンの進化元の特徴に「究極体」を持つカード1枚ごとに、相手のデジモン1体を消滅させる。その後、相手のトラッシュのカード10枚を好きな順番でデッキの下に戻す。",
                "【進化時】此數碼寶貝的進化元中每有1張擁有「究極體」特徵的卡片，消滅對方1隻數碼寶貝。之後，將對方10張廢卡區的卡片依任意順序放回卡組下面。",
                "【进化时】此数码宝贝的进化源中每存在1张拥有“究极体”特征的卡牌，消灭对方的1只数码宝贝。此后，将对方废弃区中的10张卡牌自选顺序放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] Trash the top card of this Digimon. If you do, trash the top card of your opponent’s security stack.",
                "【自分のターン開始時】このデジモンに重ねられているカードを上から1枚破棄する。そうしたとき、相手のセキュリティを上から1枚破棄する。",
                "【我方回合開始時】從上面廢除1張疊放在此數碼寶貝的卡片。同時，從對方安全區最上面廢除1張卡片。",
                "【我方的回合开始时】丢弃重叠在此数码宝贝最上方的1张卡牌。那样做时，丢弃对方安防区最上方的1张卡牌。",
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
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Mega Lv.6 Omnimon (a valid digivolve source via the [Omnimon]-name line; counts as a [Mega]
    // under-card once buried).
    static OMNIMON: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        form: Form::Mega,
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // A non-Mega Lv.6 RED source (valid via the OR colour line; does NOT count toward the [Mega]
    // delete count — its FORM is not Mega).
    static RED6: CardDef = CardDef {
        number: "T-RED6",
        name: "Red6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Ultimate,
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: one [Mega] under-card → delete 1 opponent Digimon; trash <10 cards returned
    // (Q1883), and a Digi-Egg among them routes to the opponent's egg deck (Q1881).
    #[test]
    fn digivolving_deletes_per_mega_and_places_trash_routing_egg() {
        let reg = Registry::new(vec![&CARD, &OMNIMON, &FOE, &EGG, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        // Source: a Lv.6 Omnimon (one [Mega] under-card after digivolving).
        g.players[0].battle.push(inst(1, &["T-OMNI"]));
        g.players[0].hand = vec!["BT9-083".into()];
        // Opponent board + trash (egg + junk, <10 cards).
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].trash = vec!["T-EGG".into(), "T-JUNK".into(), "T-JUNK".into()];
        g.players[1].egg_deck = vec![];
        let opp_trash_before = g.players[1].trash.len();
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
                DecisionKind::OrderCards {
                    selected,
                    constraints,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints.complete_order(&selected, &selected).unwrap(),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "opponent Digimon deleted"
        );
        // The return reads after the deletion, including its actual victim.
        assert!(
            c.players[1].trash.is_empty(),
            "freshly deleted card also returned"
        );
        assert!(c.players[1].deck.iter().any(|c| c == "T-FOE"));
        assert_eq!(
            c.players[1].deck.len() + c.players[1].egg_deck.len(),
            opp_trash_before + 1
        );
        assert_eq!(
            c.players[1].egg_deck.len(),
            1,
            "the Digi-Egg routed to the opponent's egg deck (Q1881)"
        );
        // non-egg cards (2 junk) went to the opponent's main deck bottom.
        assert!(
            c.players[1].deck.len() >= opp_trash_before - 1,
            "non-egg trash cards returned to the main deck"
        );
    }

    // [When Digivolving]: >10 cards in the opponent's trash (incl. a Digi-Egg) → the activator picks
    // WHICH 10 (Q1880); the chosen egg routes to the opponent's egg-deck bottom (Q1881), the chosen
    // non-eggs to the main-deck bottom; the unpicked card stays in the trash. No panic.
    #[test]
    fn digivolving_over_ten_trash_interactive_pick_routes_correctly() {
        let reg = Registry::new(vec![&CARD, &OMNIMON, &FOE, &EGG, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-OMNI"])); // one [Mega] under-card after digivolving
        g.players[0].hand = vec!["BT9-083".into()];
        // 11 trash cards: a Digi-Egg at index 0 + 10 junk → strictly >10 (forces the pick of 10).
        let mut trash = vec!["T-EGG".to_string()];
        trash.extend(vec!["T-JUNK".to_string(); 10]);
        g.players[1].trash = (trash).into_iter().map(Into::into).collect();
        g.players[1].egg_deck = vec![];
        g.players[1].deck = vec![];
        // No opponent Digimon → the [Mega] delete loop ends immediately (isolates the place-10 path).
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_place_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    selected,
                    constraints,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints.complete_order(&selected, &selected).unwrap(),
                )),
                // The place-10 pick: choose the egg (index 0) + 9 junk (indices 1..=9), leaving the
                // junk at index 10 behind in the trash.
                DecisionKind::ChooseCards { .. } => {
                    saw_place_pick = true;
                    e.answer_choice(Answer::Indices((0..10).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_place_pick,
            ">10 trash → the activator was asked which 10 to place"
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].egg_deck.len(),
            1,
            "the chosen Digi-Egg routed to the opponent's egg deck (Q1881)"
        );
        assert_eq!(
            c.players[1].deck.len(),
            9,
            "the 9 chosen non-egg cards went to the opponent's main deck"
        );
        assert_eq!(
            c.players[1].trash,
            vec!["T-JUNK".to_string()],
            "the one unpicked card stayed in the trash (exactly 10 placed)"
        );
    }

    #[test]
    fn mixed_trash_return_orders_every_destination_before_moving() {
        static OTHER_EGG: CardDef = CardDef {
            number: "T-OTHER-EGG",
            name: "Other Egg",
            card_type: CardType::DigiEgg,
            colors: &[Color::White],
            level: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED6, &EGG, &OTHER_EGG, &JUNK, &FOE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &[RED6.number]));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![JUNK.number.into()];
        g.players[1].trash = vec![
            EGG.number.into(),
            JUNK.number.into(),
            OTHER_EGG.number.into(),
            FOE.number.into(),
        ];
        g.players[1].deck = vec![JUNK.number.into()];
        g.players[1].egg_deck = vec![EGG.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        for expected in [[EGG.number, OTHER_EGG.number], [JUNK.number, FOE.number]] {
            let question = e.decision().unwrap();
            assert_eq!(question.chooser, 0);
            let DecisionKind::OrderCards { options, .. } = &question.kind else {
                panic!("destination order");
            };
            assert_eq!(options, &expected);
            assert_eq!(e.game().players[1].trash.len(), 4);
            assert_eq!(e.game().players[1].deck, [JUNK.number]);
            assert_eq!(e.game().players[1].egg_deck, [EGG.number]);
            // A restored decision must keep the same untouched source slots.
            let snapshot = serde_json::to_vec(&e.snapshot()).unwrap();
            e = Engine::restore(serde_json::from_slice(&snapshot).unwrap(), &reg);
            let result = e.answer_choice(Answer::Indices(vec![1, 0]));
            assert_eq!(
                result,
                if expected[0] == EGG.number {
                    StepResult::AwaitDecision
                } else {
                    StepResult::Idle
                }
            );
        }
        assert!(e.committed().players[1].trash.is_empty());
        assert_eq!(
            e.committed().players[1].deck,
            [JUNK.number, FOE.number, JUNK.number]
        );
        assert_eq!(
            e.committed().players[1].egg_deck,
            [EGG.number, OTHER_EGG.number, EGG.number]
        );
    }

    // §4-7-9: a face-down digivolution card cannot become the new top, so a stack that is bare
    // above it is not trashed at all (Q1885) — the Digimon must not leave.
    // A face-down card underneath is a digivolution card (§4-3-2), so the top can be trashed;
    // what is left is the rule check's business (§17-1-3-2-4).
    #[test]
    fn a_face_down_card_underneath_lets_the_top_be_trashed_at_start_of_turn() {
        let reg = Registry::new(vec![&CARD, &RED6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT9-083"]).with_facedown_digivolution(vec!["T-RED6".into()]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT9-083".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Unsuspend),
            When::StartOf(Phase::Unsuspend),
            None,
            None,
            None,
            &[],
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, .. } = start_of_turn(&ctx).expect("no pause")
        else {
            panic!("the top is trashed, then the security top");
        };
        assert!(
            matches!(&(ops.as_slice()), [crate::OpData::TrashTopOfStack {
                    iid: expected_instance_0
                }] if expected_instance_0.eq(&ctx.game.test_reference(1))),
            "got {ops:?}"
        );
    }

    // [When Digivolving]: a NON-Mega under-card → no delete (0 Mega), but trash is still placed.
    #[test]
    fn no_mega_under_deletes_nothing() {
        let reg = Registry::new(vec![&CARD, &RED6, &FOE, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        // Source: a non-Mega Lv.6 red (digivolve via the OR colour line, cost 6) — 0 Mega under-cards.
        g.players[0].battle.push(inst(1, &["T-RED6"]));
        g.players[0].hand = vec!["BT9-083".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].trash = vec!["T-JUNK".into()];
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
                DecisionKind::OrderCards {
                    selected,
                    constraints,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints.complete_order(&selected, &selected).unwrap(),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no [Mega] under-card → no delete"
        );
        assert!(
            c.players[1].trash.is_empty(),
            "the 1 trash card was still placed away"
        );
    }

    // [Start of Your Turn]: with a digivolution card → trash the printed top + opponent security.
    #[test]
    fn start_of_turn_trashes_self_top_and_opp_security() {
        let reg = Registry::new(vec![&CARD, &OMNIMON, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // one AdvancePhase processes Unsuspend → fires [Start of Your Turn]
        g.turn_count = 3;
        g.next_iid = 50;
        // Omnimon: MM sitting on top of an Omnimon under-card (so it HAS a digivolution card).
        g.players[0].battle.push(inst(1, &["T-OMNI", "BT9-083"]));
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        // Merciful Mode was actually trashed; the Omnimon underneath remains.
        let stack = &c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .unwrap()
            .stack();
        assert_eq!(
            stack.last().map(String::as_str),
            Some("T-OMNI"),
            "printed top was trashed, underlying Omnimon remains"
        );
        assert_eq!(stack.len(), 1, "the printed top card was trashed");
        assert_eq!(c.players[0].trash, vec![CARD.number.to_string()]);
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "opponent security top trashed (if you do)"
        );
    }

    // [Start of Your Turn]: with NO digivolution card (Q1885) → nothing trashed, opp security intact.
    #[test]
    fn start_of_turn_no_digivolution_card_does_nothing() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // one AdvancePhase processes Unsuspend → fires [Start of Your Turn]
        g.turn_count = 3;
        g.next_iid = 50;
        // Omnimon: MM with NO under-card (just the form itself).
        g.players[0].battle.push(inst(1, &["BT9-083"]));
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "Q1885: no digivolution card → nothing trashed, opp security intact"
        );
    }

    // Synthetic persistent protection: a prevented target may be picked again for the second Mega.
    #[test]
    fn repeated_deletion_reoffers_a_surviving_target() {
        static PROTECTED: CardDef = CardDef {
            number: "T-PROTECTED",
            name: "Protected",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OMNIMON, &PROTECTED, &JUNK]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &[OMNIMON.number, OMNIMON.number]));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![JUNK.number.into()];
        g.players[1].battle.push(inst(10, &[PROTECTED.number]));
        g.players[1].trash = vec![JUNK.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseDigimon { options, .. } = &e.decision().unwrap().kind else {
            panic!("second deletion choice");
        };
        assert_eq!(options, &vec![10]);
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(e.committed().players[1].trash.is_empty());
        assert_eq!(e.committed().players[1].deck, vec![JUNK.number.to_string()]);
    }
}
