//! BT16-060 Tankdramon（タンクドラモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Virus
//! Traits: Machine · D-Brigade · DigiPolice
//! Digivolve: Black Lv.4: Cost 3.
//! [Effect] [On Play] [When Digivolving] Reveal the top 3 cards of your deck. For each [D-Brigade] or
//!   [DigiPolice] trait card among them, reduce the play costs of all of your opponent's Digimon by 1
//!   for the turn. Return the revealed cards to the top or the bottom of the deck. Then, delete 1 of
//!   your opponent's Digimon with a play cost of 4 or less.
//! [Inherited] [All Turns] [Once Per Turn] When one of your other Digimon with the [D-Brigade] or
//!   [DigiPolice] trait is played, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Security] (none)
//!
//! References: Q2647, Q2648.

use crate::card_query::catalog::bt16_060 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_060::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt16_060::DELETE_PICK;

/// A card with the [D-Brigade] or [DigiPolice] trait (any card type, Q-style).
fn d_brigade_or_digipolice(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::PRINTED_1) || c.matches_trait(&query::PRINTED_2)
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let matches = revealed_offsets_where(
                &ctx.revealed(&batch.clone()),
                d_brigade_or_digipolice,
            )
            .len() as i32;
            if matches == 0 {
                return return_then_delete(ctx, batch);
            }
            Ok(Outcome::then_sequence(
                vec![Op::AddTimedPlayCost {
                    controller: ctx.controller,
                    delta: -matches,
                    side: AuraSide::Opponent,
                    duration: Duration::ThisTurn,
                }],
                move |ctx, _| return_then_delete(ctx, batch),
            ))
        },
    ))
}

fn return_then_delete(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let route = return_owned_revealed_top_or_bottom_op(ctx, batch)?;
    Ok(Outcome::then_sequence(vec![route], |ctx, _| {
        Ok(
            match ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_play_cost(4),
                false,
                &DELETE_PICK,
            )? {
                Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
                None => Outcome::Nothing,
            },
        )
    }))
}

/// inherited `[All Turns][Once Per Turn]` `When::WhenPlayed`: when one of your OTHER
/// [D-Brigade]/[DigiPolice] Digimon is played, ＜De-Digivolve 1＞ 1 opponent Digimon.
fn inherited_on_dbrigade_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "one of YOUR OTHER Digimon" — owned by the controller, not this carrier, with the trait.
        if player != ctx.controller || *iid == me {
            return false;
        }
        if !common::top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| d.is_digimon() && d_brigade_or_digipolice(&d))
        {
            return false;
        }
        true
    })
}

fn inherited_on_dbrigade_played(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT16-060",
    name: "タンクドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::D_BRIGADE,
        crate::TypeTrait::DIGIPOLICE,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. For each [D-Brigade] or [DigiPolice] trait card among them, reduce the play costs of all of your opponent's Digimon by 1 for the turn. Return the revealed cards to the top or the bottom of the deck. Then, delete 1 of your opponent's Digimon with a play cost of 4 or less.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「D-ブリガード」/「デジ対」を持つカード1枚ごとに、ターン終了まで、相手のデジモン全てを登場コスト-1。オープンしたカードはデッキの上か下だけに戻す。その後、登場コスト4以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。其中每有1張擁有「D-旅團」/「數對」特徵的卡片，在回合結束前，對方全體數碼寶貝登場消耗值-1。將翻開的卡片只放回卡組上面或下面。之後，消滅對方1隻登場消耗值4以下的數碼寶貝。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。其中每有1张拥有“D-旅团”/“数码部队”特征的卡牌，直到回合结束为止，对方所有数码宝贝的登场费用-1。翻开的卡牌仅放回到卡组最上方或最下方。此后，消灭对方1只登场费用不高于4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When one of your other Digimon with the [D-Brigade] or [DigiPolice] trait is played, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【お互いのターン】[ターンに1回]特徴に「D-ブリガード」/「デジ対」を持つ他の自分のデジモンが登場したとき、相手のデジモン1体を≪退化1≫。",
                "【雙方回合】［每回合1次］我方其他擁有「D-旅團」/「數對」特徵的數碼寶貝登場時，將對方1隻數碼寶貝《退化1》。",
                "【双方的回合】[每回合1次]当我方其它拥有“D-旅团”/“数码部队”特征的数码宝贝登场时，将对方的1只数码宝贝《退化1》。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    inherited_on_dbrigade_played_trigger,
                )),
                run: |ctx| inherited_on_dbrigade_played(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DBRIG: CardDef = CardDef {
        number: "T-DBRIG",
        name: "DBrigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::D_BRIGADE],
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
    // Opponent cost-5 Digimon (NOT deletable at printed cost 5 — only deletable once the period aura
    // brings its EFFECTIVE cost to 4).
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // Opponent cost-8 Digimon — survives the delete (8-1=7 > 4) but the period aura
    // still applies, so its EFFECTIVE play cost reads 7 afterward (the producer's persistence).
    static OPP8: CardDef = CardDef {
        number: "T-OPP8",
        name: "Opp8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The period aura reduces the cost-5 target to 4 before selection and leaves the
    // cost-8 survivor at 7. This tests the real cost fold, not a forecasted candidate pool.
    #[test]
    fn dbrigade_revealed_debuffs_then_deletes_effective_cost4() {
        let reg = Registry::new(vec![&CARD, &SRC4, &DBRIG, &OPP5, &OPP8, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        // Digivolve Tankdramon onto a Lv.4 black source.
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT16-060".into()];
        // Deck top = tail. The §8-1-3 digivolve bonus draw fires BEFORE [When Digivolving], pulling the
        // tail; so the [D-Brigade] card must sit in the top 3 AFTER that draw → put a filler on the very
        // top to absorb the bonus draw, leaving [.., .., T-DBRIG] for the reveal → K=1.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-DBRIG".into(),
            "T-FILL".into(),
        ];
        // Opp: a printed-cost-5 (id 10, becomes effective-4 → deletable) + a printed-cost-8 survivor
        // (id 11, effective-7 → NOT deletable, but the period aura still applies).
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
        g.players[1].battle.push(inst(11, &["T-OPP8"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut delete_offered = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(crate::effective_play_cost(e.game(), &reg, 10), 4);
                    delete_offered = options.clone();
                    let pick = if options.contains(&10) {
                        vec![10]
                    } else {
                        vec![]
                    };
                    e.answer_choice(Answer::Iids(pick))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    e.answer_choice(Answer::RoleIndices(vec![
                        (0..options.len()).collect(),
                        vec![],
                    ]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // Only the effective-cost-4 opponent (id 10) is a legal ≤4 delete target; the cost-7 survivor
        // (id 11) is excluded.
        assert!(
            delete_offered.contains(&10) && !delete_offered.contains(&11),
            "only the effective-cost-4 opponent is a legal ≤4 delete target"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the effective-cost-4 opp was deleted"
        );
        // END-TO-END producer proof: the surviving cost-8 opponent now reads EFFECTIVE cost 7 — the
        // period play-cost aura is live on the board through `effective_play_cost`.
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-8 opp survived (effective 7 > 4)"
        );
        assert_eq!(
            crate::effective_play_cost(c, &reg, 11),
            7,
            "the −1 period aura is live on the survivor (printed 8 → effective 7)"
        );
    }

    // [When Digivolving] with NO [D-Brigade]/[DigiPolice] in the revealed top 3: K=0 → no debuff → the
    // printed-cost-5 opponent stays at effective cost 5 → it is NOT a legal ≤4 delete target (so the
    // delete pick is never offered it; with no other target the delete clause finds nothing).
    #[test]
    fn no_dbrigade_revealed_leaves_cost5_undeletable() {
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT16-060".into()];
        // No [D-Brigade]/[DigiPolice] anywhere in the top 3 → K=0.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut delete_offered: Option<Vec<crate::Iid>> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } => {
                    delete_offered = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    e.answer_choice(Answer::RoleIndices(vec![
                        (0..options.len()).collect(),
                        vec![],
                    ]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // The ≤4 delete pick is mandatory-if-a-target-exists; with no eligible target it is never
        // raised (the cost-5 opponent is excluded), so it stays in play.
        assert!(
            delete_offered.is_none_or(|o| !o.contains(&10)),
            "the printed-cost-5 opponent is NOT a legal ≤4 delete target with K=0"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-5 opponent is untouched (no debuff, not deletable)"
        );
        assert_eq!(
            crate::effective_play_cost(c, &reg, 10),
            5,
            "no period aura applied (K=0) → effective cost stays 5"
        );
    }

    // Inherited [All Turns][OPT] WhenPlayed: when another of your [D-Brigade] Digimon is played,
    // ＜De-Digivolve 1＞ an opponent Digimon (trashes the top digivolution card).
    #[test]
    fn inherited_dedigivolves_when_dbrigade_played() {
        let reg = Registry::new(vec![&CARD, &SRC4, &DBRIG, &OPP5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        // Tankdramon buried under a top so its INHERITED box is live.
        g.players[0].battle.push(inst(1, &["BT16-060", "T-SRC4"]));
        // Play a [D-Brigade] Digimon from hand → fires the inherited box.
        g.players[0].hand = vec!["T-DBRIG".into()];
        // An opponent Digimon (stack last = top): a Lv.5 top (T-OPP5) over a Lv.3 digivolution card
        // (T-FILL). ＜De-Digivolve 1＞ trashes the top T-OPP5 (its level >3) and reverts to T-FILL.
        g.players[1].battle.push(inst(10, &["T-FILL", "T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    e.answer_choice(Answer::RoleIndices(vec![
                        (0..options.len()).collect(),
                        vec![],
                    ]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp present");
        assert_eq!(
            opp.stack(),
            vec!["T-FILL".to_string()],
            "＜De-Digivolve 1＞ trashed the Lv.5 top, reverting to the Lv.3 under-card"
        );
    }

    // box0 [On Play]: playing Tankdramon also reveals top 3, debuffs on a [D-Brigade] hit, then
    // deletes the now ≤4-cost opponent.
    #[test]
    fn on_play_dbrigade_revealed_debuffs_then_deletes_effective_cost4() {
        let reg = Registry::new(vec![&CARD, &DBRIG, &OPP5, &OPP8, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT16-060".into()];
        // No §8-1-3 draw on a plain play, so the reveal-3 sees the deck tail directly: FILL, FILL, DBRIG.
        g.players[0].deck = vec!["T-FILL".into(), "T-DBRIG".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
        g.players[1].battle.push(inst(11, &["T-OPP8"]));
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&10) {
                        vec![10]
                    } else {
                        vec![]
                    };
                    resume_with_reveal_order(&mut e, Answer::Iids(pick))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseRevealedRoles { options, .. } => resume_with_reveal_order(
                    &mut e,
                    Answer::RoleIndices(vec![(0..options.len()).collect(), vec![]]),
                ),
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the effective-cost-4 opp was deleted"
        );
        assert_eq!(
            crate::effective_play_cost(c, &reg, 11),
            7,
            "the −1 period aura is live on the survivor (printed 8 → effective 7)"
        );
    }
    #[test]
    fn period_cost_survives_source_and_covers_later_digimon_only_until_turn_end() {
        static TAMER: CardDef = CardDef {
            number: "T-LATE-TAMER88",
            name: "Late Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        static IMMUNE: CardDef = CardDef {
            number: "T-IMMUNE88",
            name: "Immune recipient",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(8),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        static SPAWNER: CardDef = CardDef {
            number: "T-SPAWNER88",
            name: "Spawner",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let source = ctx
                            .game
                            .battle(0)
                            .find(|i| Some(i.iid()) != ctx.self_iid.clone())
                            .unwrap()
                            .iid();
                        let play = || crate::OpData::PlayCardFromZone {
                            payment: Payment::WithoutPaying,
                            player: 1,
                            zone: Zone::Hand,
                            index: 0,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Delete { iid: source },
                            play(),
                            play(),
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for top in [false, true] {
            let reg = Registry::new(vec![
                &CARD, &DBRIG, &FILLER, &OPP8, &TAMER, &SPAWNER, &IMMUNE,
            ]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &[SPAWNER.number]));
            g.players[1].battle.push(inst(2, &[IMMUNE.number]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![
                OPP8.number.into(),
                FILLER.number.into(),
                DBRIG.number.into(),
                FILLER.number.into(),
            ];
            g.players[1].hand = vec![OPP8.number.into(), TAMER.number.into()];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut returned = 0;
            for _ in 0..8 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let DecisionKind::ChooseRevealedRoles { options, .. } = &e.decision().unwrap().kind
                else {
                    panic!("routing")
                };
                let all = (0..options.len()).collect();
                returned += 1;
                result = resume_with_reveal_order(
                    &mut e,
                    Answer::RoleIndices(if top {
                        vec![all, vec![]]
                    } else {
                        vec![vec![], all]
                    }),
                );
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(returned, 1);
            let snapshot = serde_json::to_string(&e.snapshot()).unwrap();
            e = Engine::restore(serde_json::from_str(&snapshot).unwrap(), &reg);
            assert_eq!(
                crate::effective_play_cost(e.game(), &reg, 2),
                8,
                "the same Digimon-sourced aura is dormant for an immune recipient"
            );
            assert_eq!(
                e.committed().players[0].deck[if top { 0 } else { 3 }],
                OPP8.number
            );
            assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
            assert!(
                e.committed().players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == &CARD.number.to_string())
            );
            let digi = e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.stack_top().is_some_and(|c| c == OPP8.number))
                .unwrap()
                .iid;
            let tamer = e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.stack_top().is_some_and(|c| c == TAMER.number))
                .unwrap()
                .iid;
            assert_eq!(crate::effective_play_cost(e.committed(), &reg, digi), 7);
            assert_eq!(crate::effective_play_cost(e.committed(), &reg, tamer), 8);
            let result = e.act(Action::Pass);
            assert!(matches!(
                result,
                StepResult::Idle | StepResult::AwaitDecision
            ));
            assert_eq!(e.game().turn, 1);
            assert_eq!(crate::effective_play_cost(e.game(), &reg, digi), 8);
        }
    }
}
