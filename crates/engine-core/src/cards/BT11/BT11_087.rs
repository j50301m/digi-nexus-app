//! BT11-087 Lilithmon（リリスモン） — Purple Digimon, Lv.6, DP 12000, play cost 11, Mega, [Demon Lord]/
//! [Bagra Army], Virus.
//! Digivolve: Purple Lv.5: Cost 4.
//! Effect: [On Play] Trash the top 4 cards of your deck. Then, add up to 2 cards with [Bagra Army]
//!         in one of their traits from your trash to your hand, and place up to 2 Digimon cards with
//!         [Bagra Army] in their traits from your trash under 1 of your Tamers.
//!         [Opponent's Turn] When your opponent moves a Digimon from their breeding area, by trashing
//!         1 of this Digimon's digivolution cards, that Digimon gains "[When Attacking] Lose 3 memory"
//!         for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! Boxes:
//!
//! References: Q2112, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_087::ADD_PICK;
use crate::decision::prompt::catalog::bt11_087::MOVE_GATE;
use crate::decision::prompt::catalog::bt11_087::PLACE_PICK;
use crate::decision::prompt::catalog::bt11_087::PLACE_TAMER_PICK;

// 「特徴に「バグラ軍」を含む」 — the add step's fragment read.
fn bagra_army_fragment(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt11_087::TRAIT_CONTAINS_1.matches(&d)
}

// 「特徴に「バグラ軍」を持つ」 — the place step asks for the whole trait.
fn bagra_army(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt11_087::TRAIT_EXACT_1.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck { player: p, n: 4 }],
        move |ctx, _applied| add_bagra_to_hand(ctx, p),
    ))
}

/// Step 1 (add): up to 2 「特徴に「バグラ軍」を含む」 cards (ANY type) from the trash to hand — a labeled
/// 0..=2 mass pick over the trash the mill REALLY left.
fn add_bagra_to_hand(ctx: &Ctx, p: Pid) -> RunResult {
    let trash: Vec<CardId> = ctx.game.trash(p).to_vec();
    let add_cands: Vec<usize> = trash
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(bagra_army_fragment))
        .map(|(i, _)| i)
        .collect();
    if add_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = add_cands
        .iter()
        .filter_map(|&i| trash.get(i).cloned())
        .collect();
    let cap = add_cands.len().min(2) as u8;
    let picked = ctx.pick_from_cards_prompt(opts, 0, cap, &ADD_PICK)?;
    // map pick positions (into `opts`) back to trash indices.
    let added: Vec<usize> = picked
        .iter()
        .filter_map(|&j| add_cands.get(j).copied())
        .collect();
    if added.is_empty() {
        return Ok(Outcome::Nothing); // Q2112: nothing added ⇒ the place step never happens
    }
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: added,
        }],
        move |ctx, applied| {
            // Q2112 requires an actual addition, including a partially completed batch.
            if applied.count(0) == 0 {
                return Ok(Outcome::Nothing);
            }
            place_bagra_under_tamer(ctx, p)
        },
    ))
}

/// Step 2 (place): up to 2 [Bagra Army] DIGIMON cards from the trash under 1 of your Tamers. The add
/// has already taken its cards out, so the live trash IS the pool — no "exclude what I just added"
/// filter and no index shifting.
fn place_bagra_under_tamer(ctx: &Ctx, p: Pid) -> RunResult {
    let tamers = controller_tamers(ctx, p);
    if tamers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let trash: Vec<CardId> = ctx.game.trash(p).to_vec();
    let place_cands: Vec<usize> = trash
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon && bagra_army(d))
        })
        .map(|(i, _)| i)
        .collect();
    if place_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = place_cands
        .iter()
        .filter_map(|&i| trash.get(i).cloned())
        .collect();
    let cap = place_cands.len().min(2) as u8;
    let Some((picked, host)) = ctx.for_ordered_placement(
        ctx.choose_cards_and_host(
            opts,
            vec![CardZone::Trash; place_cands.len()],
            (1, cap),
            &tamers,
            true,
            &PLACE_PICK,
            &PLACE_TAMER_PICK,
        ),
        &[CardZone::Battle],
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    let place_positions: Vec<usize> = picked
        .iter()
        .filter_map(|&j| place_cands.get(j).copied())
        .collect();
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Selected,
        player: p,
        host,
        indices: place_positions,
        below_top: false, // §4-4-2 bottom
    }]))
}

/// The controller's battle-area Tamers.
fn controller_tamers(ctx: &Ctx, p: Pid) -> Vec<Iid> {
    ctx.game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect()
}

static ON_OPPONENT_BREEDING_MOVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::MovedToBattle { owner, .. } = ctx.event.clone() else {
            return false;
        };

        if ctx.game.turn() == ctx.controller || owner == ctx.controller {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MOVE_GATE),
        payment: CostPlan::One(CostPart::TrashSelfDigivolution {
            count: 1,
            prompt: &crate::ctx::CHOSEN_TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::MovedToBattle { iid, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::GrantEffect {
                targets: vec![iid],
                source: "BT11-087".to_string(),
                effect_idx: 2, // the granted [When Attacking] body below
                expires: Duration::ThisTurn,
            }]))
        }),
    }),
};

/// effect[2] GRANTED `[When Attacking]`: the attacking recipient's controller loses 3 memory.
fn granted_when_attacking_lose_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -3,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-087",
    name: "リリスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DEMON_LORD, crate::TypeTrait::BAGRA_ARMY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Trash the top 4 cards of your deck. Then, add up to 2 cards with [Bagra Army] in one of their traits from your trash to your hand, and place up to 2 Digimon cards with [Bagra Army] in their traits from your trash under 1 of your Tamers.",
                "【登場時】自分のデッキの上から4枚破棄する。その後、自分のトラッシュから、特徴に「バグラ軍」を含むカード2枚までを手札に加え、自分のトラッシュから、特徴に「バグラ軍」を持つデジモンカード2枚までを自分のテイマー1体の下に置く。",
                "【登場時】從我方卡組最上面廢除4張卡片。之後，從我方廢卡區中，至多2張含有「巴古拉軍」特徵的卡片加入手牌、從我方廢卡區中，至多2張擁有「巴古拉軍」特徵的數碼寶貝卡放置在我方1隻馴獸師下面。",
                "【登场时】丢弃我方卡组最上方的4张卡牌。此后，从我方的废弃区中，将最多2张特征中包含“巴格拉军”的卡牌加入手牌，并从我方的废弃区中，将最多2张拥有“巴格拉军”特征的数码宝贝卡牌置于我方1张驯兽师的下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When your opponent moves a Digimon from their breeding area, by trashing 1 of this Digimon's digivolution cards, that Digimon gains \"[When Attacking] Lose 3 memory\" for the turn.",
                "【相手のターン】相手のデジモンが育成エリアから移動したとき、このデジモンの進化元を、選んで1枚破棄することで、このターンの間、そのデジモンに「【アタック時】メモリー-3。」の効果を与える。",
                "【對方回合】對方的數碼寶貝從育成區移動時，選擇並廢除1張此數碼寶貝的進化元卡，在這個回合，造成該數碼寶貝「【攻擊時】記憶體-3。」的效果。",
                "【对方的回合】当对方的数码宝贝从养成区移动时，可选择并丢弃此数码宝贝的1张进化源，本回合中，给与该数码宝贝“【攻击时】内存值-3。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Lose 3 memory",
                "【アタック時】メモリー-3。",
                "【攻擊時】記憶體-3。",
                "【攻击时】内存值-3。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenDigimonMovesToBattle,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_OPPONENT_BREEDING_MOVE_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_when_attacking_lose_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BAGRA_DIGI: CardDef = CardDef {
        number: "T-BGD",
        name: "BagraDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "PlainTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: mill 4, add a [Bagra Army] card to hand, then place a [Bagra Army] Digimon under a
    // Tamer. (Two [Bagra Army] Digimon already in trash; add one, place the other.)
    #[test]
    fn on_play_adds_then_places_under_tamer() {
        let reg = Registry::new(vec![&CARD, &BAGRA_DIGI, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-087".into()];
        g.players[0].battle.push(inst(1, &["T-TM"])); // a Tamer to place under
        g.players[0].trash = vec!["T-BGD".into(), "T-BGD".into()]; // two [Bagra Army] Digimon
        g.players[0].deck = vec!["T-FILL".into(); 6]; // mill fuel
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped { options, .. } => {
                    e.answer_choice(Answer::Indices(vec![0, options.len() - 1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // add 1, then place 1
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // the Tamer
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // 1 [Bagra Army] Digimon added to hand.
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BGD".to_string()),
            "a [Bagra Army] Digimon added to hand"
        );
        // 1 [Bagra Army] Digimon placed under the Tamer (the Tamer's stack grew below its top).
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert!(
            tamer.stack().contains(&"T-BGD".to_string()),
            "a [Bagra Army] Digimon placed under the Tamer"
        );
        assert_eq!(
            tamer.stack_top().map(String::as_str),
            Some("T-TM"),
            "the Tamer is still the top"
        );
    }

    // Q2112 GATE: if you add NOTHING, you can't place anything under a Tamer.
    #[test]
    fn on_play_no_add_means_no_place() {
        let reg = Registry::new(vec![&CARD, &BAGRA_DIGI, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-087".into()];
        g.players[0].battle.push(inst(1, &["T-TM"]));
        g.players[0].trash = vec!["T-BGD".into(), "T-BGD".into()];
        g.players[0].deck = vec!["T-FILL".into(); 6];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // add NOTHING (empty pick) → the place step must be skipped entirely.
                DecisionKind::ChooseGrouped { options, .. } => {
                    e.answer_choice(Answer::Indices(vec![0, options.len() - 1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-TM".to_string()],
            "added nothing ⇒ placed nothing under the Tamer"
        );
        // The two [Bagra Army] Digimon stay in the trash (plus the 4 milled fillers).
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-BGD").count(),
            2,
            "both stay in trash"
        );
    }

    // [Opponent's Turn]: opponent moves a Digimon from breeding → Lilithmon trashes 1 under-card and
    // grants the moved Digimon "[When Attacking] Lose 3 memory"; when it attacks, the opponent loses 3.
    #[test]
    fn opponent_breeding_move_grants_when_attacking_lose_memory() {
        // A p1 [Main] Digimon whose effect moves p1's breeding Digimon to battle.
        static MOVE_TRIGGER: CardDef = CardDef {
            number: "T-TRIG",
            name: "Trigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::MoveBreedingToBattle {
                                player: ctx.controller,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static MOVER: CardDef = CardDef {
            number: "T-MOV",
            name: "Movmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MOVE_TRIGGER, &MOVER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's (opponent's) turn — Lilithmon (p0)'s [Opponent's Turn] window is live
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // memory on p1's side so p1 can act
        g.next_iid = 60;
        // p0's Lilithmon WITH a digivolution card (the trash cost material).
        g.players[0].battle.push(inst(1, &["T-FILL", "BT11-087"]));
        g.players[1].battle.push(inst(2, &["T-TRIG"])); // p1's move trigger
        g.players[1].breeding.push(inst(50, &["T-MOV"])); // p1's breeding Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            )); // opt into the trash-cost grant
        }
        let c = e.committed();
        // The moved Digimon (iid 50) got the granted [When Attacking] (an installed entry).
        let moved = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 50)
            .expect("moved to battle");
        assert!(
            moved
                .installed()
                .iter()
                .any(|i| i.source == "BT11-087" && i.effect_idx == 2),
            "the moved Digimon gained the granted [When Attacking] body"
        );
        // Lilithmon's digivolution card was trashed (back to a 1-card stack).
        let lili = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(lili.stack().len(), 1, "the under-card trash cost was paid");
    }

    // effect[2] granted `[When Attacking]`: with the granted box already installed (as the move
    // reaction would leave it), the recipient attacking loses the recipient's controller 3 memory.
    #[test]
    fn granted_when_attacking_loses_three_memory() {
        static WEAKSEC87: CardDef = CardDef {
            number: "T-WS87",
            name: "Weaksec87",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILLER, &WEAKSEC87]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks, so the granted "recipient's controller" (p1) loses memory
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 60;
        let mut attacker = inst(50, &["T-FILL"]);
        attacker.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            source: "BT11-087".to_string(),
            effect_idx: 2,
            expires: crate::DurationData::ThisTurn,
            granter: None,
            granted_source: None,
        });
        g.players[1].battle.push(attacker);
        g.players[0].security = vec!["T-WS87".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 50,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory,
            before + 3,
            "the attacker's controller (p1) lost 3 memory, moving the p0-signed marker up by 3"
        );
    }
    // Synthetic stale-slot injection: exercise the real MoveToHand handler and the real
    // add continuation with one actual addition out of two requested slots. This is not
    // permission for a player to submit an invalid card-selection answer.
    #[test]
    fn partial_actual_add_still_allows_placement() {
        static DRIVER: CardDef = CardDef {
            number: "T-PARTIAL87",
            name: "Partial result driver",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let outcome = add_bagra_to_hand(ctx, ctx.controller)?;
                        let crate::OutcomeData::ThenSequence { mut ops, then } = outcome else {
                            return Ok(outcome);
                        };
                        let crate::OpData::MoveToHand { indices, .. } = &mut ops[0] else {
                            panic!("expected add");
                        };
                        indices.push(usize::MAX);
                        Ok(crate::OutcomeData::ThenSequence { ops, then })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DRIVER, &BAGRA_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-PARTIAL87"]));
        g.players[0].trash = vec!["T-BGD".into(), "T-BGD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut picks = 0;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped { options, .. } => {
                    picks += 1;
                    e.answer_choice(Answer::Indices(vec![0, options.len() - 1]))
                }
                DecisionKind::ChooseCards { .. } => {
                    picks += 1;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(picks, 2);
        assert_eq!(e.committed().players[0].hand, vec!["T-BGD".to_string()]);
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-BGD".to_string(), "T-PARTIAL87".to_string()]
        );
        assert!(e.committed().players[0].trash.is_empty());
    }
}
