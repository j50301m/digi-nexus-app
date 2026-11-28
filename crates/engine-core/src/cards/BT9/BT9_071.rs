//! BT9-071 Dracmon（ドラクモン） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Undead], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with [Undead] or
//!         [Dark Animal] in one of its traits to the hand and trash 1 such card. Return the rest to
//!         the bottom of the deck.
//! Inherited: [When Attacking] This Digimon may digivolve into a Digimon card with [Undead] or
//!         [Dark Animal] in its traits from your trash for its digivolution cost.
//! Security: (none)
//!
//! - effect[0] `[On Play]`: reveal the top 3; add 1 [Undead]/[Dark Animal]-TRAIT card to hand AND
//!   trash 1 such card; the rest go to the deck bottom. Q1862: BOTH the added and the trashed card
//!   must carry [Undead]/[Dark Animal]. Q1863: ADD FIRST, then trash from the REMAINING revealed
//!   cards — so with only 1 trait card revealed it is added (can't also be trashed). The owned
//!   batch routes the selected add directly to hand, the selected trash directly to trash, then
//!   returns the rest. Stable offsets survive holes; no temporary hand indices are computed.
//!
//! References: Q1864, §15-8-5, §8-1-2-1.

use crate::card_query::catalog::bt9_071 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_071::GROUP_ADD_UNDEAD_DARK_ANIMAL;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_071::GROUP_TRASH_UNDEAD_DARK_ANIMAL;

use crate::decision::prompt::catalog::bt9_071::ADD_PICK;
use crate::decision::prompt::catalog::bt9_071::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt9_071::TRASH_PICK;

/// 「特徴に「アンデッド型」か「魔獣型」を含む」 (the §A7 rule-trait view).
fn undead_or_dark_animal(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::PRINTED_1) || d.matches_trait(&query::PRINTED_2)
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        route_revealed,
    ))
}

fn route_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let eligible = revealed_offsets_where(&reveal, undead_or_dark_animal);
    // ONE window: the add and the trash are roles over the SAME trait candidate set —
    // Q1863's "can't trash the added one" is the window's unconditional cross-role exclusion, and
    // the add being role 0 keeps its ADD-first priority (a lone trait card feeds the add, never
    // the trash).
    let sets = ctx.pick_roles_from_revealed_prompt(
        &reveal,
        vec![
            RevealRoleSpec {
                label: ADD_PICK.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_ADD_UNDEAD_DARK_ANIMAL.clone()),
                    eligible: eligible.clone(),
                    min: 1,
                    max: 1,
                }],
            },
            RevealRoleSpec {
                label: TRASH_PICK.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_TRASH_UNDEAD_DARK_ANIMAL.clone()),
                    eligible,
                    min: 1,
                    max: 1,
                }],
            },
        ],
        &REVEAL_ROLES_WINDOW,
    )?;
    Ok(Outcome::Sequence(vec![
        Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: sets.first().cloned().unwrap_or_default(),
        },
        Op::TrashSelectedRevealed {
            batch: batch.clone(),
            offsets: sets.get(1).cloned().unwrap_or_default(),
        },
        Op::ReturnRevealed {
            batch,
            to_top_offsets: vec![],
        },
    ]))
}

fn inherited_when_attacking_digivolve_from_trash(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // Trash candidates: a [Undead]/[Dark Animal]-trait Digimon whose own preparation from the trash
    // has a payable path at full price (Q1864: requirements NOT ignored, cost NOT special).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let d = ctx.registry.get(c)?;
            if d.printed_card_type() != CardType::Digimon
                || !(query::INHERITED_UNDEAD.matches(&d)
                    || query::INHERITED_DARK_ANIMAL.matches(&d))
            {
                return None;
            }
            ctx.trash_digivolution_payment_allows(&me, i, &Payment::FULL)
                .then(|| (i, c.clone()))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing); // no valid candidate / declined the "may"
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&j) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some((trash_index, _)) = cands.get(j).cloned() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
        controller: p,
        target: me,
        trash_index,
        payment: Payment::PrintedCost { discount: 0 },
        requirements: crate::effect_evolution::catalog::bt9_071::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-071",
    name: "ドラクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNDEAD],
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
                "[On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with [Undead] or [Dark Animal] in one of its traits to the hand and trash 1 such card. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「アンデッド型」か「魔獣型」を含むカード1枚を手札に加え、1枚を破棄する。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「不死型」或「魔獸型」特徵的卡片1張加入手牌，1張廢除。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张特征中包含“不死型”或“魔兽型”的卡牌加入手牌，丢弃1张特征中包含“不死型”或“魔兽型”的卡牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] This Digimon may digivolve into a Digimon card with [Undead] or [Dark Animal] in its traits from your trash for its digivolution cost.",
                "【アタック時】このデジモンを、自分のトラッシュの特徴に「アンデッド型」か「魔獣型」を持つデジモンカード1枚に進化コストを支払って進化できる。",
                "【攻擊時】此數碼寶貝，可以耗費進化消耗值進化成我方廢卡區中1張擁有「不死型」或「魔獸型」特徵的數碼寶貝卡。",
                "【攻击时】可以支付进化费用，将此数码宝贝进化成我方废弃区中1张拥有“不死型”或“魔兽型”特征的数码宝贝卡牌。",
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
                run: |ctx| on_play_reveal(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking_digivolve_from_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Undead]-trait Digimon (eligible for add/trash AND a trash digivolve target).
    static UNDEAD4: CardDef = CardDef {
        number: "T-UND4",
        name: "Undeadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::UNDEAD],
        // a printed Purple Lv.3 digivolve line (so a Lv.3 carrier can digivolve into it for cost 2).
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A non-trait filler (never eligible).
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
    // A Lv.3 carrier the inherited box rides (so the buried Dracmon's inherited can digivolve it).
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lvthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // [On Play]: reveal 3 (2 Undead + 1 filler) → add 1 Undead, trash 1 Undead, filler to deck bottom.
    #[test]
    fn on_play_adds_one_trashes_one_rest_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &UNDEAD4, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["BT9-071".into()];
        // top→down: UND4 (off0), UND4 (off1), FILL (off2).
        g.players[0].deck = vec!["T-FILL".into(), "T-UND4".into(), "T-UND4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut step = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // ONE window (add + trash roles over the Undead offsets); greedy gives the add
                // the first Undead and the trash the second.
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    step += 1;
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(step, 1, "one merged add+trash window");
        let hand_count: usize = e
            .events()
            .iter()
            .filter_map(|event| match event {
                ClientEvent::Moved {
                    from: Zone::DeckTop,
                    to: Zone::Hand,
                    cards,
                    ..
                } => Some(cards.len()),
                _ => None,
            })
            .sum();
        assert_eq!(hand_count, 1, "only the added card visits hand");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-UND4"),
            "one Undead added to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-UND4"),
            "one Undead trashed"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-FILL"),
            "filler returned to the deck bottom"
        );
        assert!(
            !c.players[0].deck.iter().any(|x| x == "T-UND4"),
            "no Undead returned to deck"
        );
    }

    // [On Play]: only 1 Undead revealed → it's added, nothing trashed (Q1863).
    #[test]
    fn on_play_single_trait_card_added_not_trashed() {
        let reg = Registry::new(vec![&CARD, &UNDEAD4, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["BT9-071".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-UND4".into()]; // UND4 on top
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut picks = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // ONE window: the add role takes the lone Undead; the trash role is drained by
                // that take and greedy answers it empty (Q1863).
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    picks += 1;
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(picks, 1, "one merged window (no distinct trash candidate)");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-UND4"),
            "the single Undead was added"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-UND4"),
            "nothing trashed"
        );
    }

    // inherited [When Attacking]: digivolve the Lv.3 carrier into an [Undead] trash card for cost 2.
    #[test]
    fn inherited_digivolves_from_trash_for_printed_cost() {
        let reg = Registry::new(vec![&CARD, &UNDEAD4, &LV3, &FILLER]);
        let mut g = base();
        g.memory = 10;
        // p0's Lv.3 carrier over a buried Dracmon (the inherited box's source).
        g.players[0].battle.push(inst(1, &["BT9-071", "T-LV3"]));
        g.players[0].trash = vec!["T-UND4".into()]; // an Undead Lv.4 that accepts a Lv.3 source (cost 2)
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 bonus draw filler
        g.players[1].security = vec!["T-FILL".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-UND4"),
            "the carrier digivolved into the trash [Undead] card"
        );
        assert_eq!(
            before - crate::memory_from(c, 0),
            2,
            "paid the printed digivolve cost (2)"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-UND4"),
            "the trash card left the trash"
        );
    }

    /// §8-1-2-1: when more than one printed line accepts the source, the PLAYER chooses which one
    /// to satisfy — the requirement-respecting executor asks instead of charging the cheapest.
    #[test]
    fn two_accepting_lines_let_the_player_choose_which_to_pay() {
        // Both printed lines accept the purple Lv.3 [Undead] carrier, at different costs.
        static TWO_LINE: CardDef = CardDef {
            number: "T-UND2L",
            name: "Twolinemon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::UNDEAD],
            digivolve: &[
                DigivolveReq {
                    colors: &[Color::Purple],
                    level: Some(3),
                    cost: 2,
                    ..DigivolveReq::EMPTY
                },
                DigivolveReq {
                    colors: &[Color::Purple],
                    level: Some(3),
                    traits: &["アンデッド型"],
                    cost: 4,
                    ..DigivolveReq::EMPTY
                },
            ],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TWO_LINE, &LV3, &FILLER]);
        let mut g = base();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["BT9-071", "T-LV3"]));
        g.players[0].trash = vec!["T-UND2L".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut line_choices = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Lines are offered cheapest first; take the DEARER one on purpose.
                DecisionKind::ChooseMode { labels, .. } if labels.len() == 2 => {
                    line_choices += 1;
                    e.answer_choice(Answer::Number(1))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            line_choices, 1,
            "the player was asked which printed line to use"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-UND2L"),
            "the carrier digivolved into the trash card"
        );
        assert_eq!(
            before - crate::memory_from(c, 0),
            4,
            "paid the line the player chose, not the cheapest one"
        );
    }

    // A `RuleLock::IgnoreDigivolveRequirements` lock carrier (Kokuwamon-shape) — binds BOTH players.
    static IGNORE_LOCK: CardDef = CardDef {
        number: "T-LOCK",
        name: "Lockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::Always,
            lock: RuleLock::IgnoreDigivolveRequirements,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        ..CardDef::EMPTY
    };

    // Fix 4: under a live "players can't ignore digivolution requirements" lock, a req-MEETING
    // from-trash digivolve (the Lv.3 carrier into a trash [Undead] whose printed line accepts a Lv.3)
    // STILL succeeds — the line is met, so no requirement is ignored and the lock doesn't apply.
    // Revert the fix (restore the unconditional `ignore_digivolve_requirements_locked()` bail in
    // `digivolve_from_trash`) → this digivolve is wrongly blocked, so the test proves the fix.
    #[test]
    fn req_meeting_trash_digivolve_survives_ignore_reqs_lock() {
        let reg = Registry::new(vec![&CARD, &UNDEAD4, &LV3, &FILLER, &IGNORE_LOCK]);
        let mut g = base();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["BT9-071", "T-LV3"]));
        g.players[0].trash = vec!["T-UND4".into()]; // accepts a Lv.3 source (printed line) → reqs MET
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(2, &["T-LOCK"])); // the symmetric ignore-reqs lock is live
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-UND4"),
            "the req-meeting trash digivolve succeeded despite the ignore-reqs lock"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-UND4"),
            "the trash card left the trash"
        );
    }

    // Fix 4 boundary: a GENUINE ignore-reqs from-trash digivolve (line NOT met) IS still blocked
    // under the lock — driving `Op::EffectDigivolveFromTrash` directly onto a trash card the Lv.3 source
    // can't normally digivolve into. Proves the fix didn't open a hole (only req-meeting passes).
    #[test]
    fn req_not_meeting_trash_digivolve_blocked_under_lock() {
        // A Lv.6 Undead that only accepts a Lv.5 source — a Lv.3 source does NOT meet the line.
        static UNDEAD6: CardDef = CardDef {
            number: "T-UND6B",
            name: "Undeadsixmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            traits: &[crate::TypeTrait::UNDEAD],
            digivolve: &[DigivolveReq {
                colors: &[Color::Purple],
                level: Some(5),
                cost: 4,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        // A Digimon whose `[Main]` issues a raw ignore-reqs `Op::EffectDigivolveFromTrash` of trash[0].
        static FORCE: CardDef = CardDef {
            number: "T-FORCE",
            name: "Forcemon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::EffectDigivolveFromTrash {
                                target: ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
                                trash_index: 0,
                                payment: Payment::WithoutPaying,
                                controller: 0,
                                requirements: RequirementMode::test_ignore_all(),
                                lines: LineScope::PrintedRequirements,
                                line_cost_cap: None,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&FORCE, &UNDEAD6, &IGNORE_LOCK]);
        let mut g = base();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-FORCE"])); // a bare Lv.3 source
        g.players[0].trash = vec!["T-UND6B".into()]; // needs Lv.5 → line NOT met → genuine ignore-reqs
        g.players[1].battle.push(inst(2, &["T-LOCK"])); // the ignore-reqs lock is live
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec!["T-FORCE".to_string()]),
            "the genuine ignore-reqs trash digivolve stayed blocked under the lock"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-UND6B"),
            "the trash card stayed in the trash"
        );
    }

    // inherited [When Attacking]: a trash card whose line does NOT accept the Lv.3 source is not offered.
    #[test]
    fn inherited_respects_requirements_q1864() {
        // A Lv.6 Undead that only accepts a Lv.5 source — a Lv.3 carrier can't digivolve into it.
        static UNDEAD6: CardDef = CardDef {
            number: "T-UND6",
            name: "Undeadsixmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            traits: &[crate::TypeTrait::UNDEAD],
            digivolve: &[DigivolveReq {
                colors: &[Color::Purple],
                level: Some(5),
                cost: 4,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &UNDEAD6, &LV3, &FILLER]);
        let mut g = base();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["BT9-071", "T-LV3"]));
        g.players[0].trash = vec!["T-UND6".into()]; // requires Lv.5 — the Lv.3 source doesn't meet it
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            // No valid trash candidate → the inherited digivolve gate is never offered.
            assert!(
                !matches!(kind, DecisionKind::YesNo),
                "no gate when no req-meeting trash target"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-LV3"),
            "the carrier did not digivolve (requirements not met)"
        );
    }
}
