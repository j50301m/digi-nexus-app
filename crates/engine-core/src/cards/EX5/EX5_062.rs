//! EX5-062 Anubismon（アヌビモン） — Digimon / Purple / Lv.6 / DP 12000 / play 12 / Mega / Vaccine / [Shaman].
//! Digivolve: Purple Lv.5: Cost 4 (single-colour line).
//! [Effect]
//!   [When Digivolving][Main][Once Per Turn] You may trash up to 3 cards in your hand. Then, play 1
//!     purple Digimon card from your trash with the play cost reduced by 3. For each card trashed by
//!     this effect, further reduce it by 1.
//!   [Your Turn] When an effect plays one of your Digimon, delete 1 of your opponent's level 5 or
//!     lower Digimon. If this effect didn't delete, ＜Draw 1＞.
//! [Inherited] (none)
//! [Security] (none)
//! Q3661–3663: trashing zero is allowed; the discount counts actual discards and may play one of them.
//! Q3664: the play observer triggers once per effect that plays Digimon.
//! Q3665: this card also reacts to its own effect-driven play.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_062::DELETE_PROMPT;
use crate::decision::prompt::catalog::ex5_062::PLAY_PROMPT;
use crate::decision::prompt::catalog::ex5_062::TRASH_PROMPT;

/// A purple Digimon card.
fn purple_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_colors().contains(&Color::Purple)
}

/// `[When Digivolving][Main][OPT]` shared body: trash 0-3 hand cards, then play 1 purple Digimon from
/// the trash with the play cost reduced by 3 + (cards trashed by this effect).
fn trash_up_to_three_then_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "You may trash up to 3 cards in your hand" — a labeled 0..=3 mass pick (not gated).
    let mut trashed_idxs =
        ctx.pick_from_cards_prompt(ctx.game.own_hand().to_vec(), 0, 3, &TRASH_PROMPT)?;
    trashed_idxs.sort_unstable();
    trashed_idxs.dedup();
    if trashed_idxs.is_empty() {
        // Trashed nothing: the play is judged on the trash as it stands, at the base −3.
        return play_purple_from_trash(ctx, 3);
    }
    // "For each card trashed by this effect, further reduce it by 1" (Q3661/Q3662) — the number
    // the trash really removed, read off its report.
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: p,
            indices: trashed_idxs,
        }],
        move |ctx, applied| play_purple_from_trash(ctx, 3 + applied.count(0) as i32),
    ))
}

/// "Then, play 1 purple Digimon card from your trash with the play cost reduced by `discount`." —
/// mandatory when a candidate exists, over the trash AS IT THEN STANDS (§15-8-3-7), so a purple
/// Digimon the hand trash just sent there is an ordinary candidate at its real index (Q3663).
fn play_purple_from_trash(ctx: &Ctx, discount: i32) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(purple_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&(index, _)) = ctx
        .for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PROMPT),
        )?
        .first()
        .and_then(|&j| cands.get(j))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: p,
        zone: Zone::Trash,
        index,
        // "with the play cost reduced by N" — the remainder is still paid
        payment: Payment::PrintedCost { discount },
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

/// `[Your Turn]` (`When::WhenPlayedByEffect`): when one of YOUR Digimon is played by an effect, delete
/// 1 opponent Digimon with level 5 or lower; if none was actually deleted, ＜Draw 1＞.
fn your_turn_delete_or_draw(ctx: &Ctx) -> RunResult {
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false; // "one of YOUR Digimon"
        }
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_level(5));
    if cands.is_empty() {
        // "If this effect didn't delete, ＜Draw 1＞."
        return Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]));
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid: target }],
        |ctx, applied| {
            Ok(if applied.deleted_count() == 0 {
                Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }])
            } else {
                Outcome::Nothing
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-062",
    name: "アヌビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::SHAMAN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][Main][Once Per Turn]",
                "【進化時】【メイン】［ターンに1回］",
                "【進化時】【主要】［每回合1次］",
                "【进化时】【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving][Main][Once Per Turn] You may trash up to 3 cards in your hand. Then, play 1 purple Digimon card from your trash with the play cost reduced by 3. For each card trashed by this effect, further reduce it by 1.",
                "【進化時】【メイン】［ターンに1回］自分の手札を3枚まで破棄できる。その後、自分のトラッシュから、紫のデジモンカード1枚を支払う登場コスト-3で登場させる。この効果で破棄した1枚ごとにこのコスト軽減効果の数値-1。",
                "【進化時】【主要】［每回合1次］可以廢除我方手牌至多3張。之後，從我方廢卡區中，使1張紫色數碼寶貝卡耗費登場消耗值-3登場。以此效果每廢除1張卡片此消耗值減輕效果的數值-1。",
                "【进化时】【主要】[每回合1次]可以丢弃我方的最多3张手牌。此后，从我方的废弃区中，以需支付的登场费用-3登场1张紫色数码宝贝卡牌。通过此效果每丢弃1张卡牌，此费用减少效果的数值再-1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When an effect plays one of your Digimon, delete 1 of your opponent's level 5 or lower Digimon. If this effect didn't delete, ＜Draw 1＞.",
                "【自分のターン】効果で自分のデジモンが登場したとき、Lv.5以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、≪1ドロー≫。",
                "【我方回合】我方數碼寶貝因效果登場時，消滅對方1隻Lv.5以下的數碼寶貝。若以此效果沒有消滅數碼寶貝，《1抽》。",
                "【我方的回合】当我方的数码宝贝因效果而登场时，消灭对方1只等级不高于Lv.5的数码宝贝。若通过此效果没有消灭，则《抽1张卡》。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| trash_up_to_three_then_play(ctx),
        };
        &[
            // idx 0 — [When Digivolving] half of the shared [Once Per Turn] box.
            BOX_0.at(When::WhenDigivolving),
            // idx 1 — [Main] half of the shared [Once Per Turn] box.
            BOX_0.at(When::Main),
            // idx 2 — [Your Turn] WhenPlayedByEffect delete-or-draw (NOT [Once Per Turn]).
            Effect::new(
                When::WhenPlayedByEffect,
                EffectBox {
                    turn: TurnScope::YourTurn,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| your_turn_delete_or_draw(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    const IDX_WHEN_DIGIVOLVING: usize = 0;
    const IDX_MAIN: usize = 1;

    use super::*;

    // A purple Digimon in the trash (the play-from-trash target).
    static PURPLE5: CardDef = CardDef {
        number: "T-P5",
        name: "Purple5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_line() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(5) && r.cost == 4)
        );
    }

    // [When Digivolving] (effect index 0): the SAME [Once Per Turn] body off a real Purple Lv.5
    // digivolution, trashing 0 so the discount is the base -3 (cost 6 → paid 3).
    #[test]
    fn when_digivolving_trashes_zero_and_plays_purple_with_base_discount() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-P5"])); // the Purple Lv.5 digivolve source
        g.players[0].hand = vec!["EX5-062".into()];
        g.players[0].trash = vec!["T-P5".into()]; // the play-from-trash target (cost 6)
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Indices(vec![]),  // "up to 3" — trash none
                Answer::Indices(vec![0]), // the purple Digimon in the trash
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P5")),
            "the purple Digimon was played from the trash"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            10 - 4 - 3,
            "digivolution cost 4, then cost 6 at the base -3 = 3"
        );
    }

    /// Round 5: the two timings are ONE [Once Per Turn] (`shared_use_groups`), enforced by
    /// the engine's `at_cap`. [When Digivolving] spent → [Main] is not offered; [Main] spent →
    /// digivolving into this card asks nothing. Revert proof: delete the `shared_use_groups` line →
    /// `ActivateMain` is offered and the digivolution pauses on the "up to 3" pick → red.
    #[test]
    fn the_two_timings_share_one_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-P5", "EX5-062"]));
        g.players[0].trash = vec!["T-P5".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "control: the [Main] half is offered while neither timing has fired"
        );
        g.set_top_use_count(1, IDX_WHEN_DIGIVOLVING, 1);
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the [When Digivolving] half spent the shared [Once Per Turn]: [Main] is not offered"
        );
        let mut same = g;
        same.set_top_use_count(1, IDX_WHEN_DIGIVOLVING, 0);
        same.set_top_use_count(1, IDX_MAIN, 1);
        assert_eq!(
            crate::Board::full(&same, 0).top_use_count(&reg, 1, IDX_WHEN_DIGIVOLVING),
            1,
            "both timings consume the same copy's allowance"
        );
    }

    // [Main]: trash 2 hand cards → play a purple Digimon from the trash with the play cost reduced by
    // 3 + 2 = 5 (cost 6 → paid 1). Revert-proof for the "+1 per trashed": with 2 trashed the discount
    // is 5 (not 3), so a cost-6 Digimon costs 1, not 3.
    #[test]
    fn main_trashes_two_then_plays_purple_with_discount_five() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &FILLER, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-062"]));
        // Two junk hand cards to trash + the play target already in the trash.
        g.players[0].hand = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-P5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        // An opponent lv4 Digimon so the [Your Turn] box (fired by the play-by-effect) deletes it.
        g.players[1].battle.push(inst(9, &["T-O4"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // The mass trash pick (indices 0 and 1) then the play pick and the delete pick.
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P5")),
            "the purple Digimon was played from the trash"
        );
        assert_eq!(c.memory, before - 1, "cost 6 reduced by 3+2=5 → paid 1");
        // Q3665: the play-by-effect fired the [Your Turn] box, which deleted the opp lv4 Digimon.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the [Your Turn] box deleted the opp lv4"
        );
    }

    // [Main]: trash 0 → play a purple Digimon from the trash with the base -3 (cost 6 → paid 3).
    #[test]
    fn main_trashes_zero_uses_base_discount_three() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-062"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].trash = vec!["T-P5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // for the [Your Turn] no-target Draw 1
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                } // trash 0
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play pick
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P5")),
            "played the purple Digimon"
        );
        assert_eq!(
            c.memory,
            before - 3,
            "cost 6 reduced by 3 (0 trashed) → paid 3"
        );
    }

    // [Your Turn]: an effect plays one of your Digimon and the opponent has ONLY a lv6 (above the ≤5
    // cap) → nothing to delete → ＜Draw 1＞ instead.
    #[test]
    fn your_turn_draws_when_no_deletable_target() {
        // An Option that plays a Digimon from the trash by effect (the WhenPlayedByEffect trigger).
        fn summon(ctx: &Ctx) -> RunResult {
            let p = ctx.controller;
            match ctx.game.trash(p).iter().position(|c| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| d.printed_card_type() == CardType::Digimon)
            }) {
                Some(i) => Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayCardFromZone {
                        player: p,
                        zone: Zone::Trash,
                        index: i,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    },
                ])),
                None => Ok(crate::OutcomeData::Nothing),
            }
        }
        static SUMMON: CardDef = CardDef {
            number: "T-SUMMON",
            name: "Summoner",
            card_type: CardType::Option,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| summon(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILLER, &SUMMON, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX5-062"])); // Anubismon reactor
        g.players[0].hand = vec!["T-SUMMON".into()];
        g.players[0].trash = vec!["T-FILL".into()]; // a Digimon to play by effect
        g.players[0].deck = vec!["T-P5".into()]; // the Draw-1 target
        g.players[1].battle.push(inst(9, &["T-O6"])); // lv6 opponent — above the ≤5 cap
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the lv6 opp was NOT deletable (above ≤5)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-P5"),
            "no delete → ＜Draw 1＞ drew the deck card"
        );
    }

    // Q3661/Q3662: "for each card trashed by this effect" — the discount follows the number the
    // trash reported, not the number picked.
    #[test]
    fn the_discount_follows_the_cards_that_were_really_trashed() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX5-062"]));
        g.players[0].hand = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-P5".into()];
        let answers = [Answer::Indices(vec![0, 1]), Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX5-062".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { then, .. } =
            trash_up_to_three_then_play(&ctx).expect("no pause")
        else {
            panic!("expected the two-step trash-then-play shape");
        };
        let outcome = then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::counted(
                CountSubject::Cards,
                1,
                false,
            )]),
        )
        .expect("no pause");
        assert!(
            matches!(
                outcome,
                crate::OutcomeData::Sequence(ref ops)
                    if matches!(ops.as_slice(), [crate::OpData::PlayCardFromZone { payment: Payment::PrintedCost { discount: 4 }, .. }])
            ),
            "two picked, one trashed ⇒ 3 + 1 = 4, got {outcome:?}"
        );
    }

    #[test]
    fn main_can_trash_nonpurple_cards_without_a_play_target() {
        let reg = Registry::new(vec![&CARD, &OPP4]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &[CARD.number]));
        g.players[0].hand = vec![OPP4.number.into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut chose_trash = false;
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { min: 0, .. } => {
                    chose_trash = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert!(chose_trash);
        assert_eq!(r, StepResult::Idle);
        assert!(e.committed().players[0].hand.is_empty());
        assert_eq!(e.committed().players[0].trash, [OPP4.number]);
    }

    #[test]
    fn prevented_deletion_draws_but_successful_deletion_does_not() {
        static EVADER: CardDef = CardDef {
            number: "T-EVADER",
            name: "Evader",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            properties: &[Property::Evade],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP4, &EVADER]);
        for evade in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 5;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &[CARD.number]));
            g.players[0].hand = vec![OPP4.number.into()];
            g.players[0].trash = vec![FILLER.number.into()];
            g.players[0].deck = vec![FILLER.number.into()];
            g.players[1].battle.push(inst(9, &[EVADER.number]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 1 });
            for _ in 0..30 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        e.answer_choice(Answer::Indices(vec![]))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(evade))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected question: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(c.players[1].battle.iter().any(|i| i.iid == 9), evade);
            assert_eq!(
                c.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == &FILLER.number.to_string()),
                evade
            );
            assert_eq!(c.players[0].deck.len(), usize::from(!evade));
        }
    }
}
