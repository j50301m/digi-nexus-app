//! BT6-088 Matt Ishida（石田ヤマト） — Blue Tamer, play cost 3.
//! Effect: [Your Turn] When one of your Digimon with [Gabumon] or [Garurumon] in its name moves from
//!         the breeding area to the battle area, trigger ＜Draw 1＞ and gain 1 memory. (Draw 1 card
//!         from your deck.)
//!         [Main][Once Per Turn] Digivolve your [Gabumon] into 1 [Gabumon - Bond of Friendship] in
//!         your hand for its digivolution cost, ignoring its level. If you do, trash the top 2 cards
//!         of your security stack. Then, if you have 1 or more security cards, delete that Digimon at
//!         the end of the turn.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//! Text override (AD-01 reprint, ⑤ in `docs/official-card-text-overrides.md`): the current text reads
//! 「この効果で進化したなら、セキュリティを上から2枚破棄する。その後、…進化したそのデジモンを消滅させる」
//! — the tail names only the Digimon THIS effect digivolved; without a digivolution nothing is
//! trashed and nothing is scheduled.
//! Text override (Rule Changes ②, `docs/official-card-text-overrides.md`): the PRINT reads "gain 1
//! memory and trigger ＜Draw 1＞"; official reordered the clause to fix the processing order
//! (§15-1-2: a single effect resolves in the ORDER WRITTEN, so the printed order IS the resolution
//! order, not typography), so the Effect above quotes the CURRENT text — `storage/cards.jsonl`
//! still holds the old print.
//!
//! The Blue mirror of BT6-087 Tai Kamiya (see that file for the M1 design rationale verbatim):
//!
//! References: Q1472, Q1473, Q1474, Q1475, Q1476, Q1477, Q1478, §8-1-2.

use crate::card_query::catalog::bt6_088 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_088::SOURCE_PICK;

/// `[Your Turn]` box-a: a friendly [Gabumon]/[Garurumon]-named Digimon moved breeding→battle.
fn on_your_move(ctx: &Ctx) -> RunResult {
    let Event::MovedToBattle { iid, owner } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller || owner != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let name_ok = top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
        d.matches_name(&query::PRINTED_1) || d.matches_name(&query::NAME_CONTAINS_GARURUMON)
    });
    if !name_ok {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        },
    ]))
}

/// The hand slots holding a name-exact [Gabumon - Bond of Friendship] this source can reach. Only
/// the LEVEL is waived, so the Bond card's printed BLUE line still bars an off-colour [Gabumon].
fn bond_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt6_088::IGNORE_LEVEL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| crate::card_query::catalog::bt6_088::NAME_EXACT_1.matches(&d),
    )
}

/// "your [Gabumon]" — the controller's name-exact [Gabumon] instances that a Bond card in hand
/// actually accepts.
fn bond_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_digimon() && d.matches_name(&crate::card_query::catalog::bt6_088::NAME_EXACT_2)
            })
        })
        .map(|inst| inst.iid())
        .filter(|iid| !bond_slots(ctx, iid.clone()).is_empty())
        .collect()
}

/// `[Main]` legality gate (§15-8-4-4-1): a [Gabumon] that a hand Bond card's printed line (level
/// waived) accepts.
fn can_bond(ctx: &Ctx) -> bool {
    !bond_sources(ctx).is_empty()
}

fn main_bond(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let sources = bond_sources(ctx);
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(source) = ctx
        .pick_from_iids_prompt(sources, 1, 1, &SOURCE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&hand_idx) = bond_slots(ctx, source.clone()).first() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: source.clone(),
            hand_index: hand_idx,
            // "for its digivolution cost, ignoring its level".
            payment: Payment::PrintedCost { discount: 0 },
            requirements: crate::effect_evolution::catalog::bt6_088::IGNORE_LEVEL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }],
        move |_ctx, applied| {
            // 「この効果で進化したなら…進化したそのデジモン」 (the AD-01 text): both the security
            // trash and the end-of-turn deletion belong to the Digimon this effect digivolved, so
            // a digivolution that did not happen leaves nothing to trash and nothing to schedule.
            if !applied.took_effect(0) {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::then_sequence(
                vec![Op::TrashSecurityTop { player: p, n: 2 }],
                move |ctx, _| schedule_bond_deletion(ctx, source),
            ))
        },
    ))
}

fn schedule_bond_deletion(ctx: &Ctx, source: Iid) -> RunResult {
    // The independent Then records the actual security count at this point. Later changes
    // do not cancel this instance's scheduled deletion (Q1474/Q1477).
    if ctx.game.security_len(ctx.controller) >= 1 {
        Ok(Outcome::Sequence(vec![Op::DeleteAtEndOfTurn {
            duration: EndOfTurnDuration::ThisTurn,
            iid: source,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT6-088",
    name: "石田ヤマト",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon with [Gabumon] or [Garurumon] in its name moves from the breeding area to the battle area, gain 1 memory and trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のターン】名称に「ガブモン」か「ガルルモン」を含む自分のデジモンが育成エリアからバトルエリアに移動したとき、メモリーを+1して、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【我方回合】我方名稱含有「加布獸」或「加魯魯獸」的數碼寶貝從育成區移動到戰鬥區時，記憶體+1，並《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的回合】当我方名称中包含“加布兽”或“加鲁鲁兽”的数码宝贝从养成区移动至战斗区时，内存值+1，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main][Once Per Turn]",
                "【メイン】［ターンに1回］",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main][Once Per Turn] Digivolve your [Gabumon] into 1 [Gabumon - Bond of Friendship] in your hand for its digivolution cost, ignoring its level. If you do, trash the top 2 cards of your security stack. Then, if you have 1 or more security cards, delete that Digimon at the end of the turn.",
                "【メイン】［ターンに1回］自分の「ガブモン」1体を、手札の「ガブモン-友情の絆-」に、Lv.を無視して進化コストを支払って進化させる。そうしたとき、自分のセキュリティを上から2枚破棄する。その後、自分のセキュリティが1枚以上なら、このターン終了時、そのデジモンを消滅させる。",
                "【主要】［每回合1次］我方1隻「加布獸」，可無視Lv.耗費進化消耗值，進化成手牌中的「加布獸-友情的羈絆-」。同時，從我方安全區最上面廢除2張卡片。之後，若我方安全區的卡片有1張以上，此回合結束時，消滅該數碼寶貝。",
                "【主要】[每回合1次]将我方1只“加布兽”无视等级要求，支付进化费用进化成手牌中的“加布兽 -友情之纽带-”。那样做时，丢弃我方安防区最上方的2张卡牌。此后，若我方持有1张或更多的安防卡牌，当本回合结束时，消灭该数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigimonMovesToBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_your_move(ctx),
            },
        ),
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: Some(EffectCondition::AtActivation(can_bond)),
                run: |ctx| main_bond(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Name-exact "Gabumon" at Lv.3 — the printed Bond line (Lv.6) can NEVER be met; only the M1
    // ignore-level digivolve brings it up.
    static GABUMON3: CardDef = CardDef {
        number: "T-GAB3",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // "Garurumon" — has [Garurumon] in its name but is NOT name-exact "Gabumon" (rejected as a source).
    static GARURU: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The Bond Lv.7 with the REAL BT6-030 printed line (Blue 3 from Lv.6). Its [On Deletion] DRAWS so
    // the EOT delete's normal-path firing is observable.
    static BOND: CardDef = CardDef {
        number: "T-BOND",
        name: "ガブモン-友情の絆-",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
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
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    // A [Main] card whose effect performs the breeding→battle move (BT5-044 idiom).
    static MOVE_TRIGGER: CardDef = CardDef {
        number: "T-MOVTRIG",
        name: "Movtrigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 40;
        g
    }

    fn drive_idle(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        r
    }

    // effect[0] [Your Turn]: your own breeding→battle move of a name-CONTAINS [Gabumon]/[Garurumon]
    // Digimon (on your turn) gains 1 memory and draws 1.
    #[test]
    fn your_move_of_gabumon_gains_memory_and_draws() {
        let reg = Registry::new(vec![&CARD, &GABUMON3, &MOVE_TRIGGER, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["BT6-088"])); // Matt — the box's owner
        g.players[0].battle.push(inst(2, &["T-MOVTRIG"])); // the move-trigger
        g.players[0].breeding.push(inst(50, &["T-GAB3"])); // name-CONTAINS "Gabumon"
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 50),
            "the Gabumon moved to the battle area"
        );
        assert_eq!(c.memory, 7, "gained 1 memory (6 → 7)");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "drew 1 card"
        );
        // Rule Changes ② reordered the printed clause to "＜Draw 1＞ and gain N memory"
        // to fix the processing order. §15-1-2 ("a single effect resolves in the ORDER WRITTEN")
        // is why that is a rules change and not typography; the event stream is the one surface
        // that shows the order today, so that is where it is asserted.
        assert_eq!(
            common::draw_memory_order(&e),
            ["draw", "memory"],
            "＜Draw 1＞ resolves before the memory gain"
        );
    }

    // Moving a Digimon WITHOUT [Gabumon]/[Garurumon] in its name does not trigger the box.
    #[test]
    fn moving_a_non_gabumon_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &FILLER, &MOVE_TRIGGER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["BT6-088"]));
        g.players[0].battle.push(inst(2, &["T-MOVTRIG"]));
        g.players[0].breeding.push(inst(50, &["T-FILL"])); // no [Gabumon]/[Garurumon] in name
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory, 6,
            "no memory gain — the moved Digimon isn't [Gabumon]/[Garurumon]"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "no draw — the moved Digimon isn't [Gabumon]/[Garurumon]"
        );
    }

    // M1: digivolve a Lv.3 Gabumon into Bond (level waived), pay the printed cost 3, trash 2 security;
    // post-trash ≥1 → scheduled and deleted at the handover (its [On Deletion] draws).
    #[test]
    fn main_bond_digivolves_pays_printed_cost_and_schedules_eot_delete() {
        let reg = Registry::new(vec![&CARD, &GABUMON3, &BOND, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["T-GAB3"]));
        g.players[0].battle.push(inst(2, &["BT6-088"]));
        g.players[0].hand = vec!["T-BOND".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()]; // 3 → post-trash 1
        g.players[1].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        {
            let c = e.committed();
            let bond = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("on field");
            assert_eq!(
                bond.stack_top().map(String::as_str),
                Some("T-BOND"),
                "digivolved into Bond"
            );
            assert_eq!(c.memory, 3, "paid the Bond's printed digivolve cost (3)");
            assert_eq!(
                c.players[0].security.len(),
                1,
                "trashed the top 2 security cards"
            );
            assert_eq!(
                c.pending_eot_deletes
                    .iter()
                    .map(|d| d.iid)
                    .collect::<Vec<_>>(),
                vec![1],
                "scheduled for end-of-turn deletion"
            );
        }
        let hand_before = e.committed().players[0].hand.len();
        let r = e.act(Action::Pass);
        let r = drive_idle(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Bond deleted at the handover"
        );
        assert!(c.pending_eot_deletes.is_empty(), "drained");
        assert_eq!(
            c.players[0].hand.len() - hand_before,
            1,
            "Bond's [On Deletion] drew (normal path)"
        );
    }

    // Post-trash snapshot edge: exactly 1 security → trash→0 → NOT scheduled (Q1476/Q1477).
    // 「この効果で進化したなら…進化したそのデジモン」: a digivolution that did not happen trashes
    // nothing and schedules nothing.
    #[test]
    fn a_failed_digivolution_trashes_nothing_and_schedules_nothing() {
        let reg = Registry::new(vec![&CARD, &GABUMON3, &BOND, &FILLER]);
        let mut g = main_game();
        let mut source = inst(1, &[GABUMON3.number]);
        source.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Digivolve),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(source);
        g.players[0].battle.push(inst(2, &[CARD.number]));
        g.players[0].hand = vec![BOND.number.into()];
        g.players[0].security = vec![FILLER.number.into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::ActivateMain { iid: 2 });
        for _ in 0..8 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].security.len(),
            3,
            "no security trashed"
        );
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec![GABUMON3.number.to_string()],
            "no digivolution happened"
        );
        assert!(
            e.committed().pending_eot_deletes.is_empty(),
            "the Digimon that did not digivolve is not scheduled for deletion"
        );
    }

    #[test]
    fn one_security_trashed_to_zero_does_not_schedule() {
        let reg = Registry::new(vec![&CARD, &GABUMON3, &BOND, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["T-GAB3"]));
        g.players[0].battle.push(inst(2, &["BT6-088"]));
        g.players[0].hand = vec!["T-BOND".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec!["T-FILL".into()]; // 1 → post-trash 0
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Bond digivolved"
        );
        assert_eq!(
            c.players[0].security.len(),
            0,
            "the 1 security card trashed (Q1476)"
        );
        assert!(
            c.pending_eot_deletes.is_empty(),
            "post-trash 0 → NOT scheduled"
        );
    }

    // Only name-exact "Gabumon" is a legal source — a Garurumon (has [Garurumon] in name) is not.
    #[test]
    fn garurumon_is_not_a_legal_source() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &GARURU, &GABUMON3, &BOND, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["T-GARU"])); // NOT name-exact "Gabumon"
        g.players[0].battle.push(inst(2, &["BT6-088"]));
        g.players[0].hand = vec!["T-BOND".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 2 }),
            "Garurumon is not a name-exact Gabumon source → the [Main] is not offered"
        );
        g.players[0].battle.push(inst(3, &["T-GAB3"]));
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 2 }),
            "with a name-exact Gabumon the [Main] is offered"
        );
    }

    /// §8-1-2: the card waives the LEVEL only, so the Bond card's printed BLUE line still decides
    /// which [Gabumon] may be the source — a purple one is neither offered nor legal.
    #[test]
    fn an_off_colour_gabumon_is_not_a_legal_source() {
        use crate::legal_actions;
        // A name-exact "Gabumon" printed PURPLE (BT2-069 / EX4-039 family).
        static GABUMON_PURPLE: CardDef = CardDef {
            number: "T-GABP",
            name: "ガブモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GABUMON_PURPLE, &GABUMON3, &BOND, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["T-GABP"])); // purple Gabumon — the BLUE line rejects it
        g.players[0].battle.push(inst(2, &["BT6-088"]));
        g.players[0].hand = vec!["T-BOND".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[1].deck = vec!["T-FILL".into(); 4];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 2 }),
            "a purple Gabumon cannot meet the Bond card's blue digivolution condition"
        );
        g.players[0].battle.push(inst(3, &["T-GAB3"]));
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 2 })
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut offered: Vec<crate::Iid> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    offered = options.clone();
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            offered,
            vec![3],
            "only the blue Gabumon was offered as a source"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("T-GABP")),
            "the purple Gabumon was left alone"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = main_game();
        g.turn = 1;
        // `main_game()` leaves memory at +6 (p0's side); on p1's turn that means the turn "should
        // end" (§16-16), so a non-Blitz attacker couldn't legally attack. Reset to 0 (neutral) so
        // p1's declaration is legal.
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT6-088".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT6-088")),
            "Matt was played from security for free"
        );
    }
}
