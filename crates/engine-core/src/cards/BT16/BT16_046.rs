//! BT16-046 GranKuwagamon ACE（グランクワガーモンACE） — Digimon / Green,Purple / Lv.6 / DP 12000 / play 7 / Mega / Free /
//!   [Insectoid].
//! Digivolve: Green,Purple Lv.5: Cost 4 (a 2-color card = two single-color OR lines).
//! Special Digivolution Condition: [Digivolve] [Dinobeemon] or Lv.5 w/[Insectoid] trait: Cost 3.
//! Effect: {Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card
//!           without paying the cost.)
//!         [On Play] [When Digivolving] Suspend 2 of your opponent's Digimon or Tamers. Cards this
//!           effect suspended can't unsuspend during your opponent's next unsuspend phase. Then,
//!           delete 1 of their suspended Tamers.
//!         [Your Turn] [Once Per Turn] When this Digimon becomes suspended, 1 of your Digimon gains
//!           ＜Security A. +1＞ for the turn.
//!         [Special Rule] ＜Overflow (-4)＞.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2638 — the [On Play]/[When Digivolving] effect may suspend 1 each of an opponent's Digimon
//!   and Tamers (the "2 of your opponent's Digimon or Tamers" set mixes both card types freely).
//!
//! - effect[0] `{Hand}[Counter]` ＜Blast Digivolve＞ (§16-26): blast a legal source into THIS ACE free.
//!
//! References: §15-15-5, §15-8-3-7, §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_046::DELETE_TAMER_PICK;
use crate::decision::prompt::catalog::bt16_046::SECA_PICK;
use crate::decision::prompt::catalog::bt16_046::SUSPEND_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT16-046");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// The opponent's battle-area Digimon AND Tamers (the suspend candidate set). Tamers have no `Filter`
/// constructor, so build the iid list by hand (the BT15-026 idiom).
fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    let mut targets: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon());
    let opp = 1 - ctx.controller;
    {
        targets.extend(
            ctx.game
                .battle(opp)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                })
                .map(|i| i.iid()),
        );
    }
    targets
}

/// Whether the battle-area instance `iid` is an opponent Tamer.
fn is_opponent_tamer(ctx: &Ctx, iid: Iid) -> bool {
    let opp = 1 - ctx.controller;
    crate::find_instance(ctx.game, &iid).is_some_and(|(p, _)| {
        p == opp && top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.is_tamer())
    })
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    // "Suspend 2 of your opponent's Digimon or Tamers" — mass pick of UP TO 2 (suspend as many as
    // possible up to 2; label only, no gate).
    let cands = opponent_digimon_or_tamers(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let n = u8::try_from(cands.len().min(2)).unwrap_or(2);
    let chosen = ctx.pick_from_iids_prompt(cands, n, n, &SUSPEND_PICK)?;
    let suspends: Vec<Op> = Simultaneous::Suspend {
        targets: chosen.clone(),
    }
    .into_ops();
    if suspends.is_empty() {
        return delete_one_suspended_tamer(ctx);
    }
    Ok(Outcome::then_sequence(suspends, move |ctx, applied| {
        // Complete all suspends before locking only the instances this batch actually suspended.
        let locks: Vec<Op> = chosen
            .iter()
            .enumerate()
            .filter(|(index, _)| applied.members(0).get(*index).is_some_and(OpReport::took))
            .map(|(_, iid)| Op::SkipNextUnsuspend { iid: iid.clone() })
            .collect();
        if locks.is_empty() {
            return delete_one_suspended_tamer(ctx);
        }
        Ok(Outcome::then_sequence(locks, |ctx, _applied| {
            delete_one_suspended_tamer(ctx)
        }))
    }))
}

/// "Then, delete 1 of their suspended Tamers." The pool is every opponent Tamer that IS suspended on
/// the board step 1 produced (§15-8-3-7 state at processing time) — which is exactly "already
/// suspended, or suspended by this effect" once the suspends have run, without assuming any of them
/// landed. A Tamer immune to the effect (§15-15-5: choosable, unaffected) stands unsuspended and is
/// therefore not one of "their suspended Tamers".
fn delete_one_suspended_tamer(ctx: &Ctx) -> RunResult {
    let tamer_cands: Vec<Iid> = opponent_digimon_or_tamers(ctx)
        .into_iter()
        .filter(|iid| is_opponent_tamer(ctx, iid.clone()) && is_suspended(ctx.game, iid))
        .collect();
    if tamer_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(victim) = ctx
        .pick_from_iids_prompt(tamer_cands, 1, 1, &DELETE_TAMER_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
}

/// `[Your Turn][Once Per Turn]` (`When::WhenSuspended`, self): when THIS Digimon becomes suspended, 1
/// of your Digimon gains ＜Security A. +1＞ for the turn.
fn on_self_suspended(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Digimon becomes suspended"
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &SECA_PICK)? {
            Some(target) => Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![target],
                keyword: Kw::SecurityAttack(1),
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT16-046",
    name: "グランクワガーモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Free,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Dinobeemon]: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("ディノビーモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[Insectoid] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["昆虫型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID],
    also_named: &["グランクワガーモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手札］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手札］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 2 of your opponent's Digimon or Tamers. Cards this effect suspended can't unsuspend during your opponent's next unsuspend phase. Then, delete 1 of their suspended Tamers.",
                "【登場時】【進化時】相手のデジモン/テイマー2体をレストさせる。この効果でレストしたカードは次の相手のアクティブフェイズではアクティブにならない。その後、レスト状態の相手のテイマー1体を消滅させる。",
                "【登場時】【進化時】使對方2隻數碼寶貝/馴獸師休息。以此效果休息的卡片在對方下一個活動階段無法為活動狀態。之後，消滅對方1隻休息狀態的馴獸師。",
                "【登场时】【进化时】将对方的2只数码宝贝/驯兽师转换为休息状态。因此效果转换为休息状态的卡牌在下个对方的激活阶段中无法转换为活跃状态。此后，消灭对方1张休息状态的驯兽师。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon becomes suspended, 1 of your Digimon gains ＜Security A. +1＞ for the turn.",
                "【自分のターン】[ターンに1回]このデジモンがレストしたとき、ターン終了まで、自分のデジモン1体は≪Sアタック+1≫を得る。",
                "【我方回合】［每回合1次］此數碼寶貝休息時，在回合結束前，我方1隻數碼寶貝獲得《S攻擊+1》。",
                "【我方的回合】[每回合1次]当此数码宝贝转换为休息状态时，直到回合结束为止，我方的1只数码宝贝获得《安防攻击+1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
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
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_self_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // An opponent Tamer that "isn't affected by the effects of your opponent's Digimon" (§15-1-3 /
    // §15-15-5): it can still be CHOSEN by the suspend pick, but `Op::Suspend` reports no transition,
    // so it never becomes one of "their suspended Tamers".
    static OPP_TAMER_IMMUNE: CardDef = CardDef {
        number: "T-OTI",
        name: "OppTamerImmune",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_pctx| {
                vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn icons_and_ace_alias() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-046"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(crate::test_name_is(&CARD, "グランクワガーモン"));
    }

    // [When Digivolving]: suspend an opponent Digimon + Tamer (Q2638), skip-unsuspend them, then
    // delete the now-suspended Tamer.
    #[test]
    fn suspends_two_then_deletes_suspended_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_D, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false)); // a Lv.5 [Insectoid] source
        g.players[0].hand = vec!["BT16-046".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OD"], false)); // opp Digimon
        g.players[1].battle.push(inst(20, &["T-OT"], false)); // opp Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                // T-SRC5 satisfies the Green Lv.5 (cost 4) AND the Lv.5 [Insectoid] (cost 3) lines —
                // two distinct costs → the digivolve raises a line-choice ChooseMode first.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&SUSPEND_PICK) => {
                    e.answer_choice(Answer::Iids(vec![10, 20])) // suspend the Digimon + the Tamer
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&DELETE_TAMER_PICK) =>
                {
                    assert_eq!(
                        options,
                        vec![20],
                        "only the suspended Tamer is a delete candidate"
                    );
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "the opp Digimon suspended"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the suspended opp Tamer deleted"
        );
    }

    // Blocked step 1: the chosen Tamer is immune to opponent Digimon effects, so the suspend
    // does not land and the "Then, delete 1 of their suspended Tamers" pool is EMPTY — no delete pick
    // is raised at all. The old run put every chosen Tamer into the pool on the strength of having
    // asked for the suspend, and offered an unsuspended Tamer for deletion.
    #[test]
    fn an_immune_tamer_never_becomes_a_suspended_delete_candidate() {
        let reg = Registry::new(vec![&CARD, &OPP_D, &OPP_TAMER_IMMUNE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 7;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT16-046".into()];
        g.players[1].battle.push(inst(10, &["T-OD"], false)); // opp Digimon (suspends normally)
        g.players[1].battle.push(inst(20, &["T-OTI"], false)); // opp Tamer, immune to the suspend
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_delete_pick = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            if label.as_ref() == Some(&DELETE_TAMER_PICK) {
                saw_delete_pick = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&SUSPEND_PICK) => {
                    e.answer_choice(Answer::Iids(vec![10, 20])) // §15-15-5: the immune Tamer is choosable
                }
                DecisionKind::ChooseDigimon { .. }
                    if label.as_ref() == Some(&DELETE_TAMER_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[1].battle.iter().find(|i| i.iid == 20);
        assert!(
            tamer.is_some_and(|i| !i.suspended),
            "the immune Tamer was never suspended — otherwise the premise is wrong"
        );
        assert!(
            !saw_delete_pick,
            "an unsuspended Tamer is not one of 'their suspended Tamers', so no delete pick is raised"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the non-immune opp Digimon still suspended"
        );
    }

    // [Your Turn][OPT]: when GranKuwagamon becomes suspended (e.g. by attacking), grant a Digimon
    // ＜Security A. +1＞.
    #[test]
    fn self_suspend_grants_security_attack() {
        let reg = Registry::new(vec![&CARD, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT16-046"], false)); // attacks → becomes suspended
        g.players[1].battle.push(inst(10, &["T-OD"], true)); // a suspended target to attack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // grant SecA+1 to self
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "GranKuwagamon gained ＜Security A. +1＞ on becoming suspended"
        );
    }

    // box0 {Hand}[Counter] ＜Blast Digivolve＞: while the opponent attacks the player, GranKuwagamon
    // ACE blast-digivolves out of hand onto a matching source for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_D]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["BT16-046".into()];
        g.players[0].security = vec![SecCard::down("T-SRC5".into())]; // 1 check → 1 window
        g.players[1].battle.push(inst(20, &["T-OD"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        let DecisionKind::ChooseMode { labels, .. } = &decision.kind else {
            panic!("expected the printed digivolution conditions");
        };
        let selected = labels
            .iter()
            .position(|label| label.en.contains("Insectoid"))
            .expect("the original Insectoid condition is offered");
        assert_eq!(
            e.answer_choice(Answer::Number(selected as i32)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT16-046"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // box1 [On Play]: playing GranKuwagamon ACE from hand also suspends 2 opponent Digimon/Tamers.
    #[test]
    fn on_play_suspends_two_then_deletes_suspended_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP_D, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 7;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT16-046".into()];
        g.players[1].battle.push(inst(10, &["T-OD"], false)); // opp Digimon
        g.players[1].battle.push(inst(20, &["T-OT"], false)); // opp Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&SUSPEND_PICK) => {
                    e.answer_choice(Answer::Iids(vec![10, 20]))
                }
                DecisionKind::ChooseDigimon { .. }
                    if label.as_ref() == Some(&DELETE_TAMER_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "the opp Digimon suspended"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the suspended opp Tamer deleted"
        );
    }
    #[test]
    fn only_the_card_actually_suspended_receives_the_unsuspend_lock() {
        let reg = Registry::new(vec![&CARD, &OPP_D, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 7;
        g.next_iid = 40;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle.push(inst(10, &[OPP_D.number], true));
        g.players[1]
            .battle
            .push(inst(20, &[OPP_TAMER.number], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(SUSPEND_PICK.text())
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 20])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(DELETE_TAMER_PICK.text())
        );
        let field = &e.game().players[1].battle;
        let already = field.iter().find(|i| i.iid == 10).unwrap();
        let newly = field.iter().find(|i| i.iid == 20).unwrap();
        assert!(already.suspended && newly.suspended);
        assert!(
            !already
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend)),
            "selecting an already suspended card did not suspend it again"
        );
        assert!(
            newly
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend))
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 20));
    }
}
