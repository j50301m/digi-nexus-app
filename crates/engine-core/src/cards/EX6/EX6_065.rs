//! EX6-065 Mythical Arms of Salvation!（伝承されし救滅の神装！） — Option / Red · Black / play cost 3 / [Legend-Arms].
//! [Effect]
//!   While you have a [Legend-Arms] trait Digimon, you may ignore this card's color requirements.
//!   [Main] You may place 1 [Legend-Arms] trait Digimon card from your trash as 1 of your Digimon's
//!     bottom digivolution card. Then, place this card in the battle area.
//!   [All Turns] When one of your Digimon would leave the battle area other than by one of your
//!     effects, ＜Delay＞.
//!     ・You may play 1 [Legend-Arms] trait card from that Digimon's digivolution cards without
//!       paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Activate this card's [Main] effect.
//! Q&A:
//!   Q3815 — "would leave the battle area" = placed in the trash, returned to the hand/deck, placed
//!     in the security stack, moved to the breeding area, or placed under another card.
//!   Q3816 — the ＜Delay＞ plays a [Legend-Arms] card out of the LEAVING Digimon's own digivolution
//!     cards (e.g. a RaijiLudomon whose inherited prevent then triggers) — the leaving instance is
//!     still on the board when the observer runs, so its dv cards are readable/playable.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_065::DELAY_PICK;

use crate::decision::prompt::catalog::ex6_065::DELAY_GATE;

use crate::decision::prompt::catalog::ex6_065::PLACE_HOST_PICK;

use crate::decision::prompt::catalog::ex6_065::PLACE_TRASH_PICK;

use crate::decision::prompt::catalog::ex6_065::LEAVING_PICK;

/// "a [Legend-Arms] trait Digimon" on the battle area — the colour-waiver condition.
fn legend_arms_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && legend_arms(d, &crate::card_query::catalog::ex6_065::TRAIT_EXACT_1)
}

fn waiver(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| legend_arms_digimon(&d))
    })
}

/// `[Main]` / `[Security]`: optionally place a [Legend-Arms] Digimon from trash under a Digimon as a
/// bottom digivolution card, then place this Option in the battle area.
fn main_place_then_battle(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "You may place 1 [Legend-Arms] Digimon card from your trash …" — both a trash candidate AND a
    // host Digimon must exist, else the placement buys nothing → skip the labeled gate.
    let trash_cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && legend_arms(&d, &crate::card_query::catalog::ex6_065::TRAIT_EXACT_1)
            })
        })
        .map(|(i, _)| i)
        .collect();
    let hosts = ctx.all_digimons(Filter::your_digimon());
    if !trash_cands.is_empty() && !hosts.is_empty() {
        let opts: Vec<CardId> = trash_cands
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        if let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &PLACE_TRASH_PICK)?
            .first()
            && let Some(&trash_index) = trash_cands.get(pos)
            && let Some(host) = ctx
                .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::PlaceTrashCardsUnder {
                order: PlacementOrder::Choose,
                player: p,
                host,
                indices: vec![trash_index],
                below_top: false, // §4-4-2 bottom digivolution card
            });
        }
    }
    // "Then, place this card in the battle area." (§16-17 — unconditional, even with no placement.)
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// "1 [Legend-Arms] card from THAT Digimon's digivolution cards" — the buried (below-top) cards of
/// `host` whose def has the [Legend-Arms] trait, with their stack indices.
fn legend_arms_under(ctx: &Ctx, host: Iid) -> Vec<(usize, CardId)> {
    let Some(inst) = ctx.game.instance(&host) else {
        return Vec::new();
    };
    inst.under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| {
            legend_arms(d, &crate::card_query::catalog::ex6_065::TRAIT_EXACT_1)
        })
        .map(|(pos, source_id, _d)| (pos, source_id.to_string()))
        .collect()
}

/// effect[1] `[All Turns]` ＜Delay＞: when one of your Digimon would leave OTHER than by your effect,
/// by trashing this Option, play a [Legend-Arms] card from the LEAVING Digimon's dv cards free.
const DELAY_WHEN_YOUR_DIGIMON_LEAVES_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return false;
        };
        let leavers: Vec<Iid> = members
            .iter()
            .filter(|m| {
                (m.by_player != Some(ctx.controller))
                    && m.facts
                        .as_ref()
                        .is_some_and(|d| d.owner == ctx.controller && (d.is_digimon))
            })
            .map(|m| m.iid.clone())
            .collect();
        if leavers.is_empty() {
            return false;
        }
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        if ctx
            .game
            .instance(&self_iid)
            .is_none_or(|i| i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }

        // §16-17: trash this Option (the activation cost), then the free play from the leaving stack. The
        // leave itself proceeds regardless (an observer never prevents it).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::WouldLeaveBoard { members } = &ctx.event else {
                return Ok(Outcome::Nothing);
            };
            let leavers: Vec<Iid> = members
                .iter()
                .filter(|m| {
                    (m.by_player != Some(ctx.controller))
                        && m.facts
                            .as_ref()
                            .is_some_and(|d| d.owner == ctx.controller && (d.is_digimon))
                })
                .map(|m| m.iid.clone())
                .collect();

            // §15-7-2 / §15-8-3-7: the stack is read, and chosen from, on the post-cost board.
            let eligible = leavers
                .into_iter()
                .filter(|iid| !legend_arms_under(ctx, iid.clone()).is_empty())
                .collect::<Vec<_>>();
            if eligible.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(leaving) = ctx
                .pick_from_iids_prompt(eligible, 0, 1, &LEAVING_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let cands = legend_arms_under(ctx, leaving.clone());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let located: Vec<_> = cands
                .iter()
                .map(|(position, card)| (leaving.clone(), *position, card.clone()))
                .collect();
            let Some(selected) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Under,
                    ctx.choose_under_locations_prompt(
                        &located
                            .iter()
                            .map(|&(ref host, position, _)| (host.clone(), position))
                            .collect::<Vec<_>>(),
                        (1, 1),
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
    number: "EX6-065",
    name: "伝承されし救滅の神装！",
    card_type: CardType::Option,
    colors: &[Color::Red, Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LEGEND_ARMS],
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] You may place 1 [Legend-Arms] trait Digimon card from your trash as 1 of your Digimon's bottom digivolution card. Then, place this card in the battle area.",
                "【メイン】自分のトラッシュから、特徴に「Legend-Arms」を持つデジモンカード1枚を自分のデジモン1体の進化元の下に置ける。その後、このカードをバトルエリアに置く。",
                "【主要】從我方廢卡區中，可將1張擁有「Legend-Arms」特徵的數碼寶貝卡放置在我方1隻數碼寶貝的進化元下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的废弃区中，将1张拥有“Legend-Arms”特征的数码宝贝卡牌置于我方1只数码宝贝的进化源最下方。此后，将此卡牌置于战斗区。",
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
                "[All Turns] When one of your Digimon would leave the battle area other than by one of your effects,＜Delay＞.・You may play 1 [Legend-Arms] trait card from that Digimon's digivolution cards without paying the cost.",
                "【お互いのターン】自分のデジモンが自分の効果以外でバトルエリアを離れるとき、≪ディレイ≫。・そのデジモンの進化元から、特徴に「Legend-Arms」を持つカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】我方數碼寶貝因我方效果以外的原因離開戰鬥區時，《延遲》。・從該數碼寶貝的進化元中，1張擁有「Legend-Arms」特徵的卡片不需耗費消耗值即可登場。",
                "【双方的回合】当我方数码宝贝因我方效果以外的方式将要离开战斗区时，《延迟》。\n·可以从该数码宝贝的进化源中，不支付费用登场1张拥有“Legend-Arms”特征的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_place_then_battle(ctx),
        }),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_WHEN_YOUR_DIGIMON_LEAVES_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_place_then_battle(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Legend-Arms] Digimon — the colour-waiver satisfier + the trash placement candidate.
    static ARMS: CardDef = CardDef {
        number: "T-ARMS",
        name: "Armsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    // A plain (no [Legend-Arms]) host Digimon — satisfies neither waiver nor placement candidacy.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A green Digimon with no [Legend-Arms] — never satisfies the waiver nor the red/black colour req.
    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A helper whose [Main] deletes iid 10 (an OPPONENT-effect leave → not by our effect).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Waiver via a [Legend-Arms] Digimon → the red/black Option is usable; the [Main] places a
    // trash [Legend-Arms] under a host and lands in the battle area.
    #[test]
    fn main_places_trash_arms_then_lands_in_battle() {
        let reg = Registry::new(vec![&CARD, &ARMS, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-ARMS"])); // waiver + a host
        g.players[0].hand = vec!["EX6-065".into()];
        g.players[0].trash = vec!["T-ARMS".into()]; // the [Legend-Arms] to place
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 2, "use cost 3 paid");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-ARMS"),
            "the [Legend-Arms] became a bottom digivolution card"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-065")),
            "the Option was placed in the battle area"
        );
        assert!(c.players[0].trash.iter().all(|x| x != "T-ARMS"));
    }

    // Without any [Legend-Arms] Digimon and no red/black field card, the waiver is off and the use
    // is illegal (a no-op).
    #[test]
    fn no_waiver_without_legend_arms_cannot_use() {
        let reg = Registry::new(vec![&CARD, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GRN"])); // green, no [Legend-Arms]
        g.players[0].hand = vec!["EX6-065".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "the use was a no-op");
        assert_eq!(c.memory, 5, "nothing paid");
    }

    // ＜Delay＞: an OPPONENT effect deletes your Digimon (which has a [Legend-Arms] dv card) → the
    // placed Option asks its gate; yes → trash it + play the [Legend-Arms] from the LEAVING stack,
    // and the deletion still happens. Revert-proof: with the observer removed the arms stays buried.
    #[test]
    fn delay_plays_legend_arms_from_leaving_stack() {
        let reg = Registry::new(vec![&CARD, &ARMS, &HOST, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // [All Turns] — the opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // p0-view: p1 acts
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX6-065"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(10, &["T-ARMS", "T-HOST"])); // host with a [Legend-Arms] dv card
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut saw_gate = false;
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
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }

                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ gate fired on the non-own leave");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 10),
            "the observed Digimon still left"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-ARMS".to_string()]),
            "the [Legend-Arms] was played from the leaving Digimon's dv cards"
        );
    }

    #[test]
    fn declining_after_trashing_delay_keeps_the_arms_unplayed() {
        let reg = Registry::new(vec![&CARD, &ARMS, &HOST, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX6-065"]).with_effect_placement());
        g.players[0].battle.push(inst(10, &["T-ARMS", "T-HOST"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    saw_gate = true;
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(saw_gate && guard < 20, "the post-cost choice was reached");
        let c = e.committed();
        for card in [CARD.number, ARMS.number, HOST.number] {
            assert!(c.players[0].trash.iter().any(|c| c == card));
        }

        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 || i.iid == 10)
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| i.stack() != vec!["T-ARMS".to_string()])
        );
    }

    // §15-7-5: a leaving Digimon with no [Legend-Arms] digivolution card does not hide the gate — the
    // §16-17 trash cost is payable, so the offer stands, and accepting it simply plays nothing.
    #[test]
    fn the_delay_gate_is_offered_with_no_legend_arms_under_the_leaver() {
        let reg = Registry::new(vec![&CARD, &ARMS, &HOST, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX6-065"]).with_effect_placement());
        g.players[0].battle.push(inst(10, &["T-HOST"])); // no [Legend-Arms] digivolution card
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut saw_gate = false;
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
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate is offered with nothing to play"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the §16-17 cost really was paid (the Option was trashed)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 10),
            "the observed Digimon still left"
        );
    }

    // §16-17: the turn the Option was placed, the ＜Delay＞ can't activate — no gate.
    #[test]
    fn delay_same_turn_placement_never_prompts() {
        let reg = Registry::new(vec![&CARD, &ARMS, &HOST, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 50;
        let mut opt = inst(1, &["EX6-065"]).with_effect_placement();
        opt.entered_turn = 6; // placed THIS turn (== turn_count) → locked
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(10, &["T-ARMS", "T-HOST"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stays (same-turn lock)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| i.stack() != vec!["T-ARMS".to_string()]),
            "no free play the placing turn"
        );
    }

    // ＜Delay＞ is NOT offered for the controller's OWN-effect leave ("other than by one of YOUR
    // effects"). Here p0's own deleter removes p0's Digimon → the gate must not fire.
    #[test]
    fn delay_skips_own_effect_leave() {
        // p0's own tamer deletes p0's iid 10.
        static OWNDEL: CardDef = CardDef {
            number: "T-OWNDEL",
            name: "Owndelmon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(10),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ARMS, &HOST, &OWNDEL]);
        let mut g = Game::new();
        g.turn = 0; // p0's own turn, own effect
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX6-065"]).with_effect_placement());
        g.players[0].battle.push(inst(10, &["T-ARMS", "T-HOST"]));
        g.players[0].battle.push(inst(2, &["T-OWNDEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stays — no ＜Delay＞ on an own-effect leave"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| i.stack() != vec!["T-ARMS".to_string()]),
            "no free play on an own-effect leave"
        );
    }

    // [Security]: activate the [Main] — place a trash [Legend-Arms] under a host + land in battle.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &ARMS, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (security owner)
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-HOST"])); // p1 attacker
        g.players[0].battle.push(inst(5, &["T-HOST"])); // a host for the placement
        g.players[0].trash = vec!["T-ARMS".into()];
        g.players[0].security = vec!["EX6-065".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-065")),
            "the Option was placed in the battle area from security"
        );
    }
}
