//! Q2004: one replacement covers the entire simultaneous digivolution-card trash.
//! Q2005–Q2006: its controller chooses the sources; a fixed cost still needs its full count.

use crate::cards::prelude::*;

// The count is deliberately absent: §15-10-2-1 fixes it at as many as possible, so a board with
// only 1 legal card still performs the effect. Naming "2" here reads as a requirement and makes a
// player decline a gate they would have taken. The pick window states the real count.
use crate::decision::prompt::catalog::bt10_084::CHOOSE_PROMPT;
use crate::decision::prompt::catalog::bt10_084::PLAY_GATE;
use crate::decision::prompt::catalog::bt10_084::PLAY_PROMPT;
use crate::decision::prompt::catalog::bt10_084::REDIRECT_GATE;
/// "level 4 or lower [Bagra Army]-trait Digimon".
fn bagra_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt10_084::TRAIT_EXACT_1.matches(&d)
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(bagra_le4))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        // §15-9-2-2 puts the "may" on the WHOLE processing, and §15-10-2-1 then fixes the count at as
        // many as possible: with 2 legal cards you play 2 or none, never 1 (Q2111). Only "up to X /
        // X体まで" (§15-10-2-2) lets the player choose the count. The pick is over TRASH indices.
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        let cap = cands.len().min(2) as u8;
        let chosen = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, cap, cap, &PLAY_PROMPT),
        )?;
        if chosen.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let indices: Vec<usize> = chosen
            .iter()
            .filter_map(|&pos| cands.get(pos).copied())
            .collect();
        let grant = (Kw::Blocker, until_their_turn_end(ctx));
        let ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
            sources: indices
                .into_iter()
                .map(|index| PlaySource::Zone {
                    player: p,
                    zone: Zone::Trash,
                    index,
                })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: Some(grant),
        }
        .into_ops();
        Ok(Outcome::Sequence(ops))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn would_trash_digivolution(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    // §15-7 optional opt-in.
    if !ctx.activation_gate(&REDIRECT_GATE)? {
        return Ok(Outcome::Nothing);
    }
    ctx.redirect_digivolution_trash_to_self(&CHOOSE_PROMPT)
}

pub static CARD: CardDef = CardDef {
    number: "BT10-084",
    name: "タクティモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::BAGRA_ARMY],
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
                "[On Play] You may play 2 level 4 or lower Digimon cards with [Bagra Army] in their traits from your trash without paying their play costs. The Digimon played by this effect gain ＜Blocker＞ until the end of your opponent's turn.",
                "【登場時】自分のトラッシュから、特徴に「バグラ軍」を持つLv.4以下のデジモンカード2枚をコストを支払わずに登場できる。次の相手ターン終了まで、この効果で登場したデジモン全ては≪ブロッカー≫を得る。",
                "【登場時】從我方廢卡區中，2張擁有「巴古拉軍」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。在下一個對方回合結束前，以此效果登場的數碼寶貝全體獲得《格擋》。",
                "【登场时】可以从我方的废弃区中，不支付费用登场2张拥有“巴格拉军”特征且等级不高于Lv.4的数码宝贝卡牌。直到下个对方的回合结束为止，通过此效果登场的所有数码宝贝获得《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an effect would trash one of your other Digimon's digivolution cards, you may trash this Digimon's digivolution cards instead.",
                "【相手のターン】効果で他の自分のデジモンの進化元を破棄するとき、代わりにこのデジモンの進化元を破棄できる。",
                "【對方回合】我方其他數碼寶貝的進化元因效果而廢除時，可以替換成廢除此數碼寶貝的進化元。",
                "【对方的回合】当因效果将要丢弃我方其它数码宝贝的进化源时，可以改为丢弃此数码宝贝的进化源。",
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
        Effect::new(
            When::WouldTrashDigivolution,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_trash_digivolution(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BAGRA4: CardDef = CardDef {
        number: "T-BAG4",
        name: "Bagra4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static NONBAGRA: CardDef = CardDef {
        number: "T-NB",
        name: "Nonバグラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static VICTIM: CardDef = CardDef {
        number: "T-VIC",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A p1 [Main] trashing the bottom digivolution card of a chosen p0 Digimon.
    static OPP_TRASHER: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTrasher",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx
                            .pick_digimon(crate::FilterData::any_digimon().max_level(5), false)?
                        {
                            Some(iid) => crate::OutcomeData::Sequence(vec![
                                crate::OpData::TrashBottomDigivolution {
                                    iid: ctx.game.test_reference(iid),
                                    count: Declared::Fixed(1),
                                },
                            ]),
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    /// A p1 `[Main]` naming three digivolution POSITIONS on a chosen p0 Digimon (the payload
    /// shape that arrives already chosen). Its redirect count is the size of that named set, cut
    /// only to the positions the pile actually has.
    static OPP_NAMED_TRASHER: CardDef = CardDef {
        number: "T-OPPN",
        name: "OppNamer",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx
                            .pick_digimon(crate::FilterData::any_digimon().max_level(5), false)?
                        {
                            Some(iid) => crate::OutcomeData::Sequence(vec![
                                crate::OpData::TrashDigivolutionAt {
                                    iid: ctx.game.test_reference(iid),
                                    stack_indices: vec![0, 1, 2]
                                        .into_iter()
                                        .map(|position| {
                                            crate::SelectedUnderCardData::test_selected(
                                                ctx.game.test_reference(iid),
                                                position,
                                            )
                                        })
                                        .collect(),
                                    count: None,
                                },
                            ]),
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        stack_of(iid, &[card])
    }
    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn on_play_plays_two_bagra_with_blocker() {
        let reg = Registry::new(vec![&CARD, &BAGRA4, &NONBAGRA]);
        let mut g = game();
        g.players[0].hand = vec!["BT10-084".into()];
        g.players[0].trash = vec!["T-BAG4".into(), "T-BAG4".into(), "T-NB".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { options, max, .. } => {
                    let take = (max as usize).min(options.len());
                    e.answer_choice(Answer::Indices((0..take).collect()))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the "you may"
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let played: Vec<&Instance> = c.players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some("T-BAG4"))
            .collect();
        assert_eq!(played.len(), 2, "two Bagra Army Digimon played from trash");
        for inst in played {
            assert!(
                crate::has_keyword(c, &reg, inst.iid, Property::Blocker),
                "each played Digimon has ＜Blocker＞"
            );
        }
    }

    /// §15-9-2-2 + §15-10-2-1 (Q2111): the "you may" is ONE gate over the whole processing, and
    /// past it the count is fixed at as many as possible. Not a free 0..2 — with 2+ legal cards
    /// the player plays 2 or none, and the only 0 on offer is the gate's "no".
    #[test]
    fn optional_play_gates_once_then_forces_the_maximum() {
        for (trash, want) in [
            (vec!["T-BAG4", "T-BAG4", "T-BAG4"], 2u8),
            (vec!["T-BAG4"], 1u8),
        ] {
            let reg = Registry::new(vec![&CARD, &BAGRA4, &NONBAGRA]);
            let mut g = game();
            g.players[0].hand = vec!["BT10-084".into()];
            g.players[0].trash = trash
                .iter()
                .map(|c| (*c).to_string())
                .map(Into::into)
                .collect();
            let mut e = Engine::new(g, &reg);
            let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            assert_eq!(r, StepResult::AwaitDecision, "the gate is asked");
            let d = e.decision().expect("gate").clone();
            assert!(
                matches!(d.kind, DecisionKind::Optional { .. }),
                "the whole processing is gated once: {:?}",
                d.kind
            );
            assert_eq!(
                d.prompt.intent,
                PickIntent::MayActivate,
                "an activation gate, asked first"
            );
            let kind = e.decision().expect("pick").kind.selection_kind().clone();
            let DecisionKind::ChooseCards {
                options, min, max, ..
            } = kind
            else {
                panic!("expected a card pick, got {kind:?}");
            };
            assert_eq!(
                options.len(),
                trash.len(),
                "every [Bagra Army] card offered"
            );
            assert_eq!(
                (min, max),
                (want, want),
                "the count is fixed at as many as possible"
            );
        }
    }

    /// The gate's "no" is the ONLY zero: declining plays nothing at all.
    #[test]
    fn declining_the_gate_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &BAGRA4, &NONBAGRA]);
        let mut g = game();
        g.players[0].hand = vec!["BT10-084".into()];
        g.players[0].trash = vec!["T-BAG4".into(), "T-BAG4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.len(),
            2,
            "both cards stayed in the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| i.stack_top().map(String::as_str) != Some("T-BAG4")),
            "nothing was played"
        );
    }

    #[test]
    fn redirect_protects_other_digimon() {
        // p1's effect would trash the victim's bottom digivolution card; Tactimon opts in → its own
        // bottom card is trashed instead, the victim keeps its under-card.
        let reg = Registry::new(vec![&CARD, &UNDER, &VICTIM, &OPP_TRASHER]);
        let mut g = game();
        g.turn = 1; // p1's turn → Tactimon (p0) is on [Opponent's Turn]
        g.players[1].battle.push(on_field(10, "T-OPPT"));
        g.players[0].battle.push(stack_of(1, &["T-UND", "T-VIC"])); // p0 victim
        g.players[0]
            .battle
            .push(stack_of(2, &["T-UND", "T-UND", "BT10-084"])); // p0 Tactimon, 2 under-cards
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&1) { 1 } else { options[0] };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // Tactimon redirects
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(2),
            "victim kept its under-card (redirected)"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(2),
            "Tactimon lost a bottom under-card"
        );
    }

    /// A 「選んで」 trash aimed at the victim, so the redirect can be asked about the printing
    /// whose candidates are not narrowed by a guard.
    static OPP_CHOSEN_TRASHER: CardDef = CardDef {
        number: "T-OPPC",
        name: "OppChooser",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx
                            .pick_digimon(crate::FilterData::any_digimon().max_level(5), false)?
                        {
                            Some(iid) => crate::OutcomeData::Sequence(vec![
                                crate::OpData::TrashChosenDigivolution {
                                    iid: ctx.game.test_reference(iid),
                                    count: Declared::Fixed(1),
                                    digiburst: false,
                                    selected: None,
                                },
                            ]),
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    /// The board every case below shares: p1 activates a 「選んで」 trash on p0's victim while p0
    /// holds Tactimon. `victim` / `tactimon` are the two stacks, bottom-first.
    fn redirect_board(victim: &[&str], tactimon: &[&str]) -> Game {
        let mut g = game();
        g.turn = 1; // p1's turn → Tactimon (p0) is on [Opponent's Turn]
        g.players[1].battle.push(on_field(10, "T-OPPC"));
        g.players[0].battle.push(stack_of(1, victim));
        g.players[0].battle.push(stack_of(2, tactimon));
        g
    }

    /// Run p1's 「選んで」 trash, answering every yes/no with `opt_in`, and report how many were
    /// asked (0 = the redirect window never opened).
    fn run_redirect(reg: &Registry, g: Game, opt_in: bool) -> (Game, usize) {
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut yesno = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&1) { 1 } else { options[0] };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yesno += 1;
                    e.answer_choice(Answer::Bool(opt_in))
                }
                DecisionKind::ChooseCards { options, max, .. } => {
                    let take = (max as usize).min(options.len());
                    e.answer_choice(Answer::Indices((0..take).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        (e.committed().clone(), yesno)
    }

    /// An "up to 2" 「選んで」 trash aimed at the victim.
    static OPP_UPTO_TRASHER: CardDef = CardDef {
        number: "T-OPPU",
        name: "OppUpToChooser",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx
                            .pick_digimon(crate::FilterData::any_digimon().max_level(5), false)?
                        {
                            Some(iid) => crate::OutcomeData::Sequence(vec![
                                crate::OpData::TrashChosenDigivolution {
                                    iid: ctx.game.test_reference(iid),
                                    count: Declared::UpTo(2),
                                    digiburst: false,
                                    selected: None,
                                },
                            ]),
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Ruling 92: the replacement carries the number the original asked for. An "up to 2" aimed
    // at the victim becomes exactly 2 of Tactimon's cards — the redirecting player is not handed
    // a fresh "up to" they could answer with none.
    #[test]
    fn an_up_to_trash_redirected_keeps_its_number() {
        let reg = Registry::new(vec![&CARD, &UNDER, &VICTIM, &OPP_UPTO_TRASHER]);
        let mut g = game();
        g.turn = 1;
        g.players[1].battle.push(on_field(10, "T-OPPU"));
        g.players[0].battle.push(stack_of(1, &["T-UND", "T-VIC"]));
        g.players[0]
            .battle
            .push(stack_of(2, &["T-UND", "T-UND", "T-UND", "BT10-084"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut bounds: Vec<(u8, u8)> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, max, .. } => {
                    bounds.push((min, max));
                    e.answer_choice(Answer::Indices((0..max as usize).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(bounds, vec![(2, 2)], "exactly 2, not 0..=2");
        let c = e.committed();
        assert_eq!(
            stack_of_iid(c, 2),
            vec!["T-UND".to_string(), "BT10-084".to_string()],
            "Tactimon paid 2"
        );
        assert_eq!(
            stack_of_iid(c, 1),
            vec!["T-UND".to_string(), "T-VIC".to_string()],
            "the victim kept its card"
        );
    }

    fn stack_of_iid(g: &Game, iid: crate::Iid) -> Vec<String> {
        g.players[0]
            .battle
            .iter()
            .find(|i| i.iid == iid)
            .map(|i| i.stack().to_vec())
            .unwrap_or_default()
    }

    // Q2007/Q2008: the replacement holds even when the Digimon whose digivolution cards would be
    // trashed has none to lose — so a victim whose whole pile a guard holds, which can lose none
    // either, still opens the window. Tactimon opts in and pays from its own stack.
    #[test]
    fn a_target_whose_pile_the_guard_holds_still_opens_the_redirect() {
        let reg = Registry::new(vec![
            &CARD,
            &UNDER,
            &VICTIM,
            &OPP_CHOSEN_TRASHER,
            &crate::cards::card_bt9_109::CARD,
        ]);
        let g = redirect_board(
            &["BT9-109", "T-VIC"], // the victim's only digivolution card is guarded
            &["T-UND", "T-UND", "BT10-084"],
        );
        let (c, yesno) = run_redirect(&reg, g, true);
        assert_eq!(yesno, 1, "the replacement was offered");
        assert_eq!(
            stack_of_iid(&c, 2),
            vec!["T-UND".to_string(), "BT10-084".to_string()],
            "Tactimon paid one of its own digivolution cards"
        );
        assert_eq!(
            stack_of_iid(&c, 1),
            vec!["BT9-109".to_string(), "T-VIC".to_string()],
            "the guarded card stayed where it was"
        );
    }

    // Q2007/Q2008 verbatim: the victim holds no digivolution cards at all, and the window opens
    // anyway.
    #[test]
    fn a_target_with_no_digivolution_cards_still_opens_the_redirect() {
        let reg = Registry::new(vec![&CARD, &UNDER, &VICTIM, &OPP_CHOSEN_TRASHER]);
        let g = redirect_board(&["T-VIC"], &["T-UND", "T-UND", "BT10-084"]);
        let (c, yesno) = run_redirect(&reg, g, true);
        assert_eq!(yesno, 1, "the replacement was offered");
        assert_eq!(
            stack_of_iid(&c, 2),
            vec!["T-UND".to_string(), "BT10-084".to_string()],
            "Tactimon paid one of its own digivolution cards"
        );
    }

    // Declining puts both boards back where they were: the original trash proceeds to the result
    // it would have had — nothing, on a pile with nothing it may take.
    #[test]
    fn declining_the_redirect_leaves_the_original_trash_where_it_was_aimed() {
        let reg = Registry::new(vec![
            &CARD,
            &UNDER,
            &VICTIM,
            &OPP_CHOSEN_TRASHER,
            &crate::cards::card_bt9_109::CARD,
        ]);
        for (victim, label) in [
            (vec!["BT9-109", "T-VIC"], "wholly guarded"),
            (vec!["T-VIC"], "no digivolution cards"),
        ] {
            let want = victim.iter().map(|c| (*c).to_string()).collect::<Vec<_>>();
            let g = redirect_board(&victim, &["T-UND", "T-UND", "BT10-084"]);
            let (c, yesno) = run_redirect(&reg, g, false);
            assert_eq!(yesno, 1, "{label}: the replacement was offered");
            assert_eq!(
                stack_of_iid(&c, 1),
                want,
                "{label}: the victim is unchanged"
            );
            assert_eq!(
                stack_of_iid(&c, 2).len(),
                3,
                "{label}: a declined replacement costs Tactimon nothing"
            );
        }
    }

    // Q2002/Q2004 from the responder's side: the replacement holds whatever Tactimon can supply.
    // Its whole pile is [X Antibody], so it pays nothing at all — and the victim still keeps its
    // card, because the trash was replaced rather than performed.
    #[test]
    fn the_replacement_holds_when_the_guard_covers_tactimons_whole_pile() {
        let reg = Registry::new(vec![
            &CARD,
            &UNDER,
            &VICTIM,
            &OPP_CHOSEN_TRASHER,
            &crate::cards::card_bt9_109::CARD,
        ]);
        let g = redirect_board(
            &["T-UND", "T-VIC"],
            &["BT9-109", "BT9-109", "BT10-084"], // every card Tactimon could pay with is guarded
        );
        let (c, yesno) = run_redirect(&reg, g, true);
        assert_eq!(yesno, 1, "the replacement was offered");
        assert_eq!(
            stack_of_iid(&c, 2),
            vec![
                "BT9-109".to_string(),
                "BT9-109".to_string(),
                "BT10-084".to_string()
            ],
            "the guard held every card, so the replacement paid 0"
        );
        assert_eq!(
            stack_of_iid(&c, 1),
            vec!["T-UND".to_string(), "T-VIC".to_string()],
            "Q2002: opting in replaces the trash whatever the responder supplies"
        );
    }

    /// The §15-15-5 line a guarded redirect owes the player. Tactimon opts in, but the bottom card
    /// of its OWN stack is [X Antibody]: the guard holds the payment, and Q2002 lets the
    /// replacement resolve anyway, so NO card moves on either stack. The line is the only thing
    /// that tells the player why — and it has to name the guarded card, because the host is also
    /// the effect's source here and would read as "BT10-084 isn't affected by BT10-084".
    #[test]
    fn a_redirect_the_guard_refuses_names_the_guarded_card() {
        let reg = Registry::new(vec![
            &CARD,
            &UNDER,
            &VICTIM,
            &OPP_TRASHER,
            &crate::cards::card_bt9_109::CARD,
        ]);
        let mut g = game();
        g.turn = 1; // p1's turn → Tactimon (p0) is on [Opponent's Turn]
        g.players[1].battle.push(on_field(10, "T-OPPT"));
        g.players[0].battle.push(stack_of(1, &["T-UND", "T-VIC"]));
        g.players[0]
            .battle
            .push(stack_of(2, &["BT9-109", "T-UND", "BT10-084"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&1) { 1 } else { options[0] };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // Tactimon redirects
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.events()
                .iter()
                .filter(|ev| matches!(ev, ClientEvent::EffectUnaffected { .. }))
                .cloned()
                .collect::<Vec<_>>(),
            vec![ClientEvent::EffectUnaffected {
                card: CardRef::named("BT9-109".to_string()),
                source: CardRef::named("BT10-084".to_string()),
            }],
            "the [X Antibody] under Tactimon is what stayed, against Tactimon's own effect"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(3),
            "the guard held the payment, so Tactimon lost nothing"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(2),
            "Q2002: opting in replaces the trash whatever the responder can supply, so the \
             victim keeps its card and nothing moved anywhere"
        );
    }

    #[test]
    fn redirect_declined_trashes_victim() {
        let reg = Registry::new(vec![&CARD, &UNDER, &VICTIM, &OPP_TRASHER]);
        let mut g = game();
        g.turn = 1;
        g.players[1].battle.push(on_field(10, "T-OPPT"));
        g.players[0].battle.push(stack_of(1, &["T-UND", "T-VIC"]));
        g.players[0]
            .battle
            .push(stack_of(2, &["T-UND", "T-UND", "BT10-084"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&1) { 1 } else { options[0] };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "declined → victim's under-card trashed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(3),
            "Tactimon untouched"
        );
    }

    /// The three cases below share p1's NAMED-SET trash and p0's Tactimon.
    fn named_set_registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &UNDER,
            &VICTIM,
            &OPP_NAMED_TRASHER,
            &crate::cards::card_bt9_109::CARD,
        ])
    }

    fn named_set_board(victim: &[&str], tactimon: &[&str]) -> Game {
        let mut g = game();
        g.turn = 1; // p1's turn → Tactimon (p0) is on [Opponent's Turn]
        g.players[1].battle.push(on_field(10, "T-OPPN"));
        g.players[0].battle.push(stack_of(1, victim));
        g.players[0].battle.push(stack_of(2, tactimon));
        g
    }

    // Q1922: a guard changes how many cards actually go, never how many the effect ASKED for. The
    // op names three positions, one of them an [X Antibody], and the replacement is still asked
    // for three — which Tactimon, holding three clean cards, pays in full.
    #[test]
    fn a_guarded_position_does_not_shrink_what_the_replacement_is_asked_for() {
        let reg = named_set_registry();
        let g = named_set_board(
            &["BT9-109", "T-UND", "T-UND", "T-VIC"], // position 0 is guarded
            &["T-UND", "T-UND", "T-UND", "BT10-084"],
        );
        let (c, yesno) = run_redirect(&reg, g, true);
        assert_eq!(yesno, 1, "the replacement was offered");
        assert_eq!(
            stack_of_iid(&c, 2),
            vec!["BT10-084".to_string()],
            "the replacement carried the named set's own size — all 3, not the 2 the guard left"
        );
        assert_eq!(
            stack_of_iid(&c, 1),
            vec![
                "BT9-109".to_string(),
                "T-UND".to_string(),
                "T-UND".to_string(),
                "T-VIC".to_string()
            ],
            "the trash moved, so the victim keeps every card"
        );
    }

    // Q2004/Q2005: the replacement copies the ORIGINAL's amount even where the original could not
    // have taken a single card. Both named positions are [X Antibody], and the third index names
    // no digivolution card at all (§4-3-2), so the request is 2 — and Tactimon pays 2.
    #[test]
    fn a_wholly_guarded_named_set_still_asks_the_replacement_for_its_full_size() {
        let reg = named_set_registry();
        let g = named_set_board(
            &["BT9-109", "BT9-109", "T-VIC"], // both digivolution positions guarded
            &["T-UND", "T-UND", "BT10-084"],
        );
        let (c, yesno) = run_redirect(&reg, g, true);
        assert_eq!(yesno, 1, "the replacement was offered");
        assert_eq!(
            stack_of_iid(&c, 2),
            vec!["BT10-084".to_string()],
            "asked for the 2 the op named, not the 0 the guard would have left"
        );
        assert_eq!(
            stack_of_iid(&c, 1),
            vec![
                "BT9-109".to_string(),
                "BT9-109".to_string(),
                "T-VIC".to_string()
            ],
            "the victim keeps both guarded cards"
        );
    }

    // Declining hands the op back to its own per-card guard: §15-15-5 names each card that stayed
    // and the refusal is recorded against the Digimon whose stack kept them.
    #[test]
    fn a_declined_replacement_leaves_the_guard_to_refuse_the_original() {
        let reg = named_set_registry();
        let g = named_set_board(&["BT9-109", "BT9-109", "T-VIC"], &["T-UND", "BT10-084"]);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&1) { 1 } else { options[0] };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // Tactimon declines
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.events()
                .iter()
                .filter(|ev| matches!(ev, ClientEvent::EffectUnaffected { .. }))
                .cloned()
                .collect::<Vec<_>>(),
            vec![
                ClientEvent::EffectUnaffected {
                    card: CardRef::named("BT9-109".to_string()),
                    source: CardRef::named("T-OPPN".to_string()),
                },
                ClientEvent::EffectUnaffected {
                    card: CardRef::named("BT9-109".to_string()),
                    source: CardRef::named("T-OPPN".to_string()),
                },
            ],
            "one line per card the guard held, against the effect that reached for them"
        );
        assert!(
            e.refusals()
                .contains(&Refusal::new(Some(1), FailReason::Immune)),
            "the guard refused the original op: {:?}",
            e.refusals()
        );
        let c = e.committed();
        assert_eq!(
            stack_of_iid(c, 1).len(),
            3,
            "the victim keeps both guarded cards"
        );
        assert_eq!(
            stack_of_iid(c, 2).len(),
            2,
            "a declined replacement costs Tactimon nothing"
        );
    }

    // Q2002 is what keeps the "nothing to choose" arm alive: a Tactimon holding no digivolution
    // cards is asked nothing, takes the replacement anyway, and nothing moves on either stack.
    #[test]
    fn a_replacement_with_nothing_to_pay_with_is_still_taken() {
        let reg = named_set_registry();
        let g = named_set_board(&["BT9-109", "T-UND", "T-VIC"], &["BT10-084"]);
        let (c, yesno) = run_redirect(&reg, g, true);
        assert_eq!(yesno, 1, "the replacement was offered");
        assert_eq!(
            stack_of_iid(&c, 2),
            vec!["BT10-084".to_string()],
            "there was nothing to pay with"
        );
        assert_eq!(
            stack_of_iid(&c, 1).len(),
            3,
            "the trash moved, so the victim keeps every card"
        );
    }
}
