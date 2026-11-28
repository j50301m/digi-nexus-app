//! EX6-069 Rise of the Seven Great Demon Lords（七大魔王降臨） — Purple Option, play cost 4.
//! [Effect]
//!   [Main] You may place 1 [Seven Great Demon Lords] trait Digimon card from your hand or trash as
//!     the bottom digivolution card of your [Gate of Deadly Sins] in the breeding area. Then, place
//!     this card in the battle area.
//!   [All Turns] When one of your [Seven Great Demon Lords] trait Digimon is deleted, ＜Delay＞.
//!     ・You may play 1 [Seven Great Demon Lords] trait Digimon card from the digivolution cards of
//!       your [Gate of Deadly Sins] in the breeding area without paying the cost.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Place this card in the battle area.
//! Q&A: Q3819 — the [Main] "place a SGDL as the bottom digivolution card" is OPTIONAL; you may place
//!   this card in the battle area WITHOUT placing a SGDL first.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_069::MODE_FROM_TRASH;

use crate::decision::prompt::catalog::ex6_069::MODE_FROM_HAND;

use crate::decision::prompt::catalog::ex6_069::DELAY_PICK;

use crate::decision::prompt::catalog::ex6_069::DELAY_GATE;

use crate::decision::prompt::catalog::ex6_069::HOST_PICK;

use crate::decision::prompt::catalog::ex6_069::PLACE_TRASH_PICK;

use crate::decision::prompt::catalog::ex6_069::PLACE_HAND_PICK;

use crate::decision::prompt::catalog::ex6_069::PLACE_SOURCE_MODE;

/// "[Seven Great Demon Lords] trait Digimon card" — a Digimon with the SGDL trait.
fn is_sgdl_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex6_069::TRAIT_EXACT_1.matches(&d)
}

/// The breeding-area [Gate of Deadly Sins] host iids of `p` (a breeding instance whose top-card name
/// is "Gate of Deadly Sins").
fn gate_hosts(ctx: &Ctx, p: Pid) -> Vec<Iid> {
    ctx.game
        .breeding(p)
        .filter(|i| {
            field_top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.matches_name(&crate::card_query::catalog::ex6_069::NAME_EXACT_1))
        })
        .map(|i| i.iid())
        .collect()
}

/// `[Main]` / `[Security]`: optionally place a SGDL card from hand/trash as the bottom dv of a
/// breeding [Gate of Deadly Sins], then place this Option in battle.
fn main_place(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    let hosts = gate_hosts(ctx, p);
    // Candidate SGDL cards in hand / trash.
    let hand_cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_sgdl_digimon))
        .map(|(i, _)| i)
        .collect();
    let trash_cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_sgdl_digimon))
        .map(|(i, _)| i)
        .collect();
    // Only offer the OPTIONAL placement (Q3819) when there is a host AND at least one candidate.
    let any_cand = !hand_cands.is_empty() || !trash_cands.is_empty();
    if !hosts.is_empty() && any_cand {
        let host = ctx
            .pick_from_iids_prompt(hosts, 0, 1, &HOST_PICK)?
            .into_iter()
            .next();
        // A degenerate no-host pick just falls through to placing the Option in battle.
        if let Some(host) = host {
            // Pick the source zone when both have a candidate (else the only available zone).
            let from_hand = if !hand_cands.is_empty() && !trash_cands.is_empty() {
                ctx.pick_mode_prompt(&[&MODE_FROM_HAND, &MODE_FROM_TRASH], &PLACE_SOURCE_MODE)? == 0
            } else {
                !hand_cands.is_empty()
            };
            if from_hand {
                let opts: Vec<CardId> = hand_cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect();
                if let Some(&pos) = ctx
                    .pick_from_cards_prompt(opts, 1, 1, &PLACE_HAND_PICK)?
                    .first()
                    && let Some(&hand_index) = hand_cands.get(pos)
                {
                    ops.push(Op::PlaceHandCardUnderAsDigivolution {
                        host,
                        hand_index,
                        bottom: true,
                    });
                }
            } else {
                let opts: Vec<CardId> = trash_cands
                    .iter()
                    .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                    .collect();
                if let Some(&pos) = ctx
                    .pick_from_cards_prompt(opts, 1, 1, &PLACE_TRASH_PICK)?
                    .first()
                    && let Some(&trash_index) = trash_cands.get(pos)
                {
                    ops.push(Op::PlaceTrashCardsUnder {
                        order: PlacementOrder::Choose,
                        player: p,
                        host,
                        indices: vec![trash_index],
                        below_top: false, // false = bottom of the stack (§4-4-2)
                    });
                }
            }
        }
    }
    // "Then, place this card in the battle area."
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// `[All Turns]` triggered ＜Delay＞ (`When::OnAnyDeletion`): when one of YOUR SGDL Digimon is deleted,
/// optionally play a SGDL Digimon from a breeding [Gate of Deadly Sins]'s digivolution cards for free.
const DELAY_PLAY_FROM_GATE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if !ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && m.facts.as_ref().is_some_and(|f| {
                    f.is_digimon
                        && f.matches_trait(&crate::card_query::catalog::ex6_069::TRAIT_EXACT_1)
                })
        }) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock (can't activate the turn this Option entered the battle area).
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
            for inst in ctx.game.breeding(p) {
                if !field_top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                    d.matches_name(&crate::card_query::catalog::ex6_069::NAME_EXACT_1)
                }) {
                    continue;
                }
                for (idx, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
                    if is_sgdl_digimon(d) {
                        cands.push((inst.iid(), idx, source_id.to_string()));
                    }
                }
            }
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }

            let Some(selected) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Under,
                    ctx.choose_under_locations_prompt(
                        &cands
                            .iter()
                            .map(|&(ref host, position, _)| (host.clone(), position))
                            .collect::<Vec<_>>(),
                        (0, 1),
                        &DELAY_PICK,
                    ),
                )?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
                card: selected,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX6-069",
    name: "七大魔王降臨",
    card_type: CardType::Option,
    traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may place 1 [Seven Great Demon Lords] trait Digimon card from your hand or trash as the bottom digivolution card of your [Gate of Deadly Sins] in the breeding area. Then, place this card in the battle area.",
                "【メイン】自分の手札/トラッシュから、特徴に「七大魔王」を持つデジモンカード1枚を育成エリアの自分の「大罪の門」の進化元の下に置ける。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌/廢卡區中，可將1張擁有「七大魔王」特徵的數碼寶貝卡放置在我方育成區「大罪之門」的進化元下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌/废弃区中，将1张拥有“七大魔王”特征的数码宝贝卡牌置于我方养成区中“大罪之门”的进化源最下方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When one of your [Seven Great Demon Lords] trait Digimon is deleted, ＜Delay＞.・You may play 1 [Seven Great Demon Lords] trait Digimon card from the digivolution cards of your [Gate of Deadly Sins] in the breeding area without paying the cost.",
                "【お互いのターン】特徴に「七大魔王」を持つ自分のデジモンが消滅したとき、≪ディレイ≫。・育成エリアの自分の「大罪の門」の進化元から、特徴に「七大魔王」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】我方擁有「七大魔王」特徵的數碼寶貝消滅時，《延遲》。・從我方育成區「大罪之門」的進化元中，1張擁有「七大魔王」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】当我方拥有“七大魔王”特征的数码宝贝被消灭时，《延迟》。\n·可以从我方养成区中“大罪之门”的进化源中，不支付费用登场1张拥有“七大魔王”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_place(ctx),
        }),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PLAY_FROM_GATE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A breeding Digi-Egg host named "Gate of Deadly Sins".
    static GATE: CardDef = CardDef {
        number: "T-GATE",
        name: "大罪の門",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A SGDL Digimon card (placeable / playable).
    static LUCEMON: CardDef = CardDef {
        number: "T-LUCE",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        ..CardDef::EMPTY
    };
    static BEELZE: CardDef = CardDef {
        number: "T-BEE",
        name: "ベルゼブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        ..CardDef::EMPTY
    };
    // A non-SGDL Digimon (never a candidate).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Security] (effect index 2): a checked copy is placed in the battle area.
    #[test]
    fn security_places_this_option_in_battle() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; memory 0 keeps it from ending (§6-1-4)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-PLN"])); // the attacker
        g.players[0].security = vec!["EX6-069".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-069")),
            "the checked Option was placed in the battle area"
        );
        assert!(c.players[0].security.is_empty(), "…and left security");
    }

    // [Main]: place a SGDL from hand as the bottom dv of the breeding Gate, then place the Option in
    // battle.
    #[test]
    fn main_places_sgdl_under_gate_then_places_option() {
        let reg = Registry::new(vec![&CARD, &GATE, &LUCEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX6-069".into(), "T-LUCE".into()];
        g.players[0].breeding.push(inst(9, &["T-GATE"])); // the Gate host
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let gate = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 9)
            .expect("gate alive");
        assert_eq!(
            gate.stack_bottom().map(String::as_str),
            Some("T-LUCE"),
            "SGDL placed at the BOTTOM"
        );
        assert_eq!(
            gate.stack_top().map(String::as_str),
            Some("T-GATE"),
            "the Gate stays on top"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-069")),
            "the Option was placed in the battle area"
        );
    }

    // Q3819: the placement is OPTIONAL — decline the gate, only place the Option in battle.
    #[test]
    fn main_may_skip_placement() {
        let reg = Registry::new(vec![&CARD, &GATE, &LUCEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX6-069".into(), "T-LUCE".into()];
        g.players[0].breeding.push(inst(9, &["T-GATE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])), // decline the placement
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let gate = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 9)
            .expect("gate alive");
        assert_eq!(gate.stack().len(), 1, "no card was placed under the Gate");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LUCE"),
            "the SGDL stayed in hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-069")),
            "the Option was still placed in battle"
        );
    }

    // With no breeding Gate, no placement gate is offered — the Option just goes to battle.
    #[test]
    fn main_no_gate_just_places_option() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX6-069".into(), "T-LUCE".into()];
        // §4-22: a purple field card lets the Option be used; a non-Gate/non-SGDL Digimon so the
        // optional placement gate is still not offered (no breeding [Gate of Deadly Sins]).
        g.players[0].battle.push(inst(1, &["T-PLN"]));
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::YesNo | DecisionKind::Confirm
            ) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !saw_gate,
            "no Gate → the optional placement gate is not offered"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-069")),
            "the Option was placed in battle"
        );
    }

    // ＜Delay＞: after placement (a later turn), when a SGDL Digimon of ours is deleted, we may play a
    // SGDL from the Gate's digivolution cards for free.
    #[test]
    fn delay_plays_sgdl_from_gate_dv_cards() {
        // A helper whose [Main] deletes our own SGDL Digimon at iid 3 (the trigger source).
        static KILL: CardDef = CardDef {
            number: "T-KILL",
            name: "Killmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(3),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GATE, &LUCEMON, &BEELZE, &KILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // The Option placed a PREVIOUS turn (lock cleared).
        let mut opt = inst(1, &["EX6-069"]).with_effect_placement();
        opt.entered_turn = 4;
        g.players[0].battle.push(opt);
        // The Gate with a SGDL (Beelzemon) as a digivolution card (below the Gate top).
        g.players[0].breeding.push(inst(9, &["T-BEE", "T-GATE"]));
        // A SGDL Digimon of ours to be deleted (the trigger).
        g.players[0].battle.push(inst(3, &["T-LUCE"]));
        // The killer.
        g.players[0].battle.push(inst(7, &["T-KILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 7 });
        let mut saw_delay = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if matches!(d.kind, DecisionKind::Optional { .. })
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_delay = true;
            }
            r = match d.kind.selection_kind().clone() {
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE) =>
                {
                    saw_delay = true;
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_delay,
            "the ＜Delay＞ gate fired when our SGDL Digimon was deleted"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BEE")),
            "the SGDL from the Gate's digivolution cards was played for free"
        );
        // The Beelzemon left the Gate's digivolution cards.
        let gate = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 9)
            .expect("gate alive");
        assert!(
            !gate.stack().iter().any(|x| x == "T-BEE"),
            "Beelzemon left the Gate's dv cards"
        );
    }

    #[test]
    fn delay_trashes_this_option_before_the_play_may_be_declined() {
        static KILL: CardDef = CardDef {
            number: "T-KILL-NO",
            name: "Killmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(3),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GATE, &LUCEMON, &BEELZE, &KILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        let mut opt = inst(1, &["EX6-069"]).with_effect_placement();
        opt.entered_turn = 4;
        g.players[0].battle.push(opt);
        g.players[0].breeding.push(inst(9, &["T-BEE", "T-GATE"]));
        g.players[0].battle.push(inst(3, &["T-LUCE"]));
        g.players[0].battle.push(inst(7, &["T-KILL-NO"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 7 });
        while r == StepResult::AwaitDecision
            && e.decision()
                .is_some_and(|d| d.prompt.label.as_ref() != Some(&DELAY_GATE))
        {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.as_ref()),
            Some(DELAY_PICK.text())
        );
        assert!(
            e.game().players[0].trash.iter().any(|c| c == "EX6-069"),
            "the ＜Delay＞ cost is paid before the optional play decision"
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "declining the play does not restore the paid Option"
        );
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.iid == 9 && i.stack().iter().any(|c| c == "T-BEE")),
            "declining the play retains the Gate's digivolution card"
        );
    }

    #[test]
    fn delay_keeps_gate_card_when_its_free_play_is_locked() {
        static KILL: CardDef = CardDef {
            number: "T-KILL-LOCK",
            name: "Killmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(3),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GATE, &LUCEMON, &BEELZE, &KILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.cant_play_digimon_by_effect = Some(0);
        let mut opt = inst(1, &["EX6-069"]).with_effect_placement();
        opt.entered_turn = 4;
        g.players[0].battle.push(opt);
        g.players[0].breeding.push(inst(9, &["T-BEE", "T-GATE"]));
        g.players[0].battle.push(inst(3, &["T-LUCE"]));
        g.players[0].battle.push(inst(7, &["T-KILL-LOCK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 7 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|c| c == "EX6-069"),
            "the ＜Delay＞ cost stays paid after the free play is refused"
        );
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.iid == 9 && i.stack().iter().any(|c| c == "T-BEE")),
            "the refused free play returns the Gate digivolution card"
        );
    }

    // [Security]: places the Option in the battle area.
    #[test]
    fn security_places_option() {
        let reg = Registry::new(vec![&CARD]);
        let g = Game::new();
        let answers: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX6-069".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 }, // the [Security] body ignores the event payload
            When::Security,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match CARD.effects[2].test_run(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                matches!(ops.as_slice(), [crate::OpData::PlaceThisOptionInBattle]),
                "the [Security] box places the Option in battle, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }
}
