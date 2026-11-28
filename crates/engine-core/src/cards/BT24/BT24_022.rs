//! BT24-022 Ikkakumon（イッカクモン） — Digimon / Blue / Lv.4 / DP 6000 / play 6 / Champion / Vaccine /
//!   [Sea Beast]/[Iliad]/[TS].
//! Digivolve: Blue Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   ＜Jamming＞
//!   [On Play] [When Digivolving] Trash the top 2 digivolution cards of 1 of your opponent's
//!     Digimon. Then, 1 of their Digimon with as many or fewer digivolution cards as this Digimon
//!     can't suspend until their turn ends.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When this Digimon unsuspends, if you have 7 or fewer cards in
//!     your hand, ＜Draw 1＞.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_022::NO_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt24_022::TRASH_PICK;

/// `[On Play]`/`[When Digivolving]`: trash the top 2 digivolution cards of 1 opponent Digimon;
/// then 1 of their Digimon with (post-trash) as many or fewer digivolution cards as this Digimon
/// can't suspend until their turn ends.
fn trash_then_lock_suspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
    if opp_digimon.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(trash_target) = ctx
        .pick_from_iids_prompt(opp_digimon.clone(), 1, 1, &TRASH_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let ops = vec![Op::TrashTopDigivolution {
        iid: trash_target,
        count: 2,
    }];
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        let mut ops = Vec::new();
        let my_count = digivolution_card_count(ctx.game, me);
        let candidates: Vec<Iid> = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|iid| digivolution_card_count(ctx.game, iid) <= my_count)
            .collect();
        if !candidates.is_empty()
            && let Some(lock) = ctx
                .pick_from_iids_prompt(candidates, 1, 1, &NO_SUSPEND_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::Restrict {
                iid: lock,
                restriction: Restriction::Suspend,
                duration: until_their_turn_end(ctx),
            });
        }
        Ok(Outcome::Sequence(ops))
    }))
}

/// Inherited `[Your Turn][OPT]`: when THIS Digimon unsuspends, if hand ≤ 7 → ＜Draw 1＞.
fn inherited_unsuspend_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|member| Some(member.iid.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing); // "this Digimon"
    }
    let hand_len = ctx.game.hand_len(ctx.controller);
    if hand_len > 7 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-022",
    name: "イッカクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SEA_BEAST,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Jamming],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon unsuspends, if you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【自分のターン】[ターンに1回]このデジモンがアクティブになったとき、自分の手札が7枚以下なら、≪1ドロー≫。",
                "【我方回合】［每回合1次］此數碼寶貝為活動狀態時，若我方手牌在7張卡片以下，《1抽》。",
                "【我方的回合】[每回合1次]当此数码宝贝转换为活跃状态时，若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash the top 2 digivolution cards of 1 of your opponent's Digimon. Then, 1 of their Digimon with as many or fewer digivolution cards as this Digimon can't suspend until their turn ends.",
                "【登場時】【進化時】相手のデジモン1体の進化元を上から2枚破棄する。その後、相手のターン終了まで、このデジモンの進化元枚数以下の相手のデジモン1体はレストできない。",
                "【登場時】【進化時】從最上面廢除對方1隻數碼寶貝的進化元卡2張。之後，在對方回合結束前，對方1隻進化元卡張數少於等於此數碼寶貝的數碼寶貝無法休息。",
                "【登场时】【进化时】丢弃对方1只数码宝贝最上方的2张进化源。此后，直到对方的回合结束为止，对方1只进化源张数不多于此数码宝贝进化源张数的数码宝贝无法转换为休息状态。",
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
                run: |ctx| trash_then_lock_suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_then_lock_suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_unsuspend_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The Lv.3 blue digivolve target (accepts Ikkakumon's cost-2 blue line).
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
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

    // [On Play]: trash 2 digivolution cards from the picked opponent; the same Digimon (now at
    // 1 dv card > this Digimon's 0) is NOT a legal "Then" candidate — the bare one is.
    #[test]
    fn on_play_trashes_two_and_locks_suspend_post_trash_counts() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        // Opponent A: 3 digivolution cards (post-trash 1); opponent B: none (post-trash 0).
        g.players[1]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "T-FILL", "T-OPP4"]));
        g.players[1].battle.push(inst(2, &["T-OPP3"]));
        g.players[0].hand = vec!["BT24-022".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut lock_options: Vec<crate::Iid> = Vec::new();
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if label.as_ref() == Some(&TRASH_PICK) {
                        e.answer_choice(Answer::Iids(vec![1])) // trash from the stacked one
                    } else {
                        assert_eq!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 1)
                                .expect("target")
                                .stack()
                                .len(),
                            2
                        );
                        assert_eq!(e.game().players[1].trash.len(), 2);
                        lock_options = options.clone();
                        e.answer_choice(Answer::Iids(vec![2])) // lock the bare one
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let a = c.players[1].battle.iter().find(|i| i.iid == 1).expect("A");
        assert_eq!(
            a.stack().len(),
            2,
            "2 digivolution cards trashed (4 → 2 cards)"
        );
        assert_eq!(
            c.players[1].trash.len(),
            2,
            "the trashed cards reached the trash"
        );
        // Post-trash A has 1 dv card > Ikkakumon's 0 → NOT offered; only the bare B was.
        assert_eq!(
            lock_options,
            vec![2],
            "only the 0-dv-card Digimon is a legal candidate"
        );
        assert!(
            crate::state::restriction_active(c, &reg, 2, Restriction::Suspend),
            "the picked Digimon can't suspend"
        );
        assert!(
            !crate::state::restriction_active(c, &reg, 1, Restriction::Suspend),
            "the other Digimon is unrestricted"
        );
    }

    // Inherited [Your Turn][OPT]: unsuspend in the controller's unsuspend phase draws 1 (hand ≤ 7).
    #[test]
    fn inherited_draws_on_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OPP4, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn; passing runs p0's unsuspend phase
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -1;
        g.next_iid = 30;
        g.players[0].battle.push({
            let mut i = inst(1, &["BT24-022", "T-OPP4"]); // Ikkakumon buried
            i.suspended = true;
            i
        });
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "turn draw + inherited ＜Draw 1＞"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Ikkakumon trashes the opponent's top 2 digivolution cards and locks a matching Digimon.
    #[test]
    fn when_digivolving_trashes_two_and_locks_suspend() {
        let reg = Registry::new(vec![&CARD, &HOST3, &OPP4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST3"]));
        g.players[0].hand = vec!["BT24-022".into()];
        // Opponent: 2 digivolution cards under the top → post-trash count 0 (≤ Ikkakumon's 1).
        g.players[1]
            .battle
            .push(inst(2, &["T-FILL", "T-FILL", "T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let target = c.players[1].battle.iter().find(|i| i.iid == 2).expect("t");
        assert_eq!(target.stack().len(), 1, "2 digivolution cards trashed");
        assert!(
            crate::state::restriction_active(c, &reg, 2, Restriction::Suspend),
            "the picked Digimon can't suspend"
        );
    }
}
