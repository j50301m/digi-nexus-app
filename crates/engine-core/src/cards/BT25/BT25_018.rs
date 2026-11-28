//! BT25-018 Apollomon（アポロモン） — Digimon / Red·Yellow / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Shaman]/[Olympos XII]/[Iliad]/[TS].
//! Digivolve: Red Lv.5: Cost 4 / Yellow Lv.5: Cost 4.
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[TS] trait: Cost 3.
//! [Effect]
//!   When this card would be played, if your opponent has a Digimon with 12000 DP or more, reduce
//!     the cost by 5.
//!   [On Play] [When Digivolving] For the turn, all of your opponent's Digimon get -2000 DP for
//!     each of your Digimon. Then, delete 1 of their Digimon with as much DP as this Digimon or
//!     less.
//!   [End of Your Turn] 2 of your Digimon may DNA digivolve into [GraceNovamon] in the hand.
//!     Then, 1 of your Digimon may attack.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with as much DP as this
//!     Digimon or less.
//! [Security] (none)
//! Q&A: Q6267 — a debuff to 0 DP does not delete mid-effect; the §17 rule check after the whole
//!   effect resolves deletes every 0-DP Digimon simultaneously. Q6268 — the DNA
//!   result CAN be the `[End of Your Turn]` attacker (the merged instance keeps a source's iid,
//!   pickable at the attacker step). Q6269 — declining the DNA half still allows the attack half
//!   (the two gates are independent).

use crate::card_query::catalog::bt25_018 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_018::DELETE_PICK;

use crate::decision::prompt::catalog::bt25_018::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt25_018::DNA_SET_PROMPT;

/// `When::WouldBePlayed`: −5 while the opponent has a ≥12000 (effective) DP Digimon (mandatory).
fn would_be_played_discount(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != CARD.number {
        return Ok(Outcome::Nothing);
    }
    if ctx
        .all_digimons(Filter::opponent_digimon().min_dp(12000))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

/// `[On Play]`/`[When Digivolving]`: −2000·(your Digimon) to ALL opponent Digimon for the turn,
/// then delete 1 of them with (post-debuff) DP ≤ this Digimon's DP.
fn debuff_then_delete(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "for each of your Digimon" — YOUR field Digimon count at resolution, Apollomon included.
    let n = ctx.all_digimons(Filter::your_digimon()).len() as i32;
    let delta = -2000 * n;
    let ops: Vec<Op> = vec![Op::AddTimedDigimonAura {
        controller: ctx.controller,
        dp: delta,
        restriction: None,
        max_digivolution_cards: None,
        max_level: None,
        suspended: None,
        side: AuraSide::Opponent,
        duration: Duration::ThisTurn,
    }];
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        then_delete_at_or_below_own_dp(ctx, me)
    }))
}

/// "Then, delete 1 of their Digimon with as much DP as this Digimon or less" — read on the board
/// the −DP left (§15-8-3-7): a Digimon the reduction could not touch keeps its real DP.
fn then_delete_at_or_below_own_dp(ctx: &Ctx, me: Iid) -> RunResult {
    let my_dp = ctx.dp(&me);
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| ctx.dp(iid) <= my_dp)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    Ok(Outcome::Sequence(
        ctx.pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
            .map(|t| vec![Op::Delete { iid: t.clone() }])
            .unwrap_or_default(),
    ))
}

/// `[End of Your Turn]`: 2 of your Digimon may DNA digivolve into [GraceNovamon] in the hand;
/// then 1 of your Digimon may attack.
fn end_of_turn_dna_then_attack(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "End of YOUR Turn"
    }
    let yours = ctx.all_digimons(Filter::your_digimon());
    // DNA half: needs 2 of your Digimon + a DNA-capable [GraceNovamon] hand card.
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && !d.dna().is_empty()
                    && query::NAME_EXACT_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if yours.len() < 2 || hand_cands.is_empty() {
        return then_may_attack(ctx);
    }
    let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
        DnaTargetSlot {
            zone: CardZone::Hand,
            candidates: hand_cands,
        },
        DnaSourceSlots::optional_pool(yours),
        None,
        &DNA_SET_PROMPT,
    )?
    else {
        return then_may_attack(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DnaDigivolve {
            hand_idx,
            sources,
            then: None,
        }],
        |ctx, _applied| then_may_attack(ctx),
    ))
}

/// "Then, 1 of your Digimon may attack." — the attacker is chosen on the board the DNA
/// digivolution left (Q6268: the new Digimon may attack; Q6269: declining the DNA still
/// allows the attack); skipped while inside an attack (Q2698 idiom).
fn then_may_attack(ctx: &Ctx) -> RunResult {
    let yours = ctx.all_digimons(Filter::your_digimon());
    if yours.is_empty() || ctx.game.current_attack().is_some() {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    Ok(Outcome::Sequence(
        ctx.pick_from_iids_prompt(yours, 0, 1, &ATTACKER_PICK)?
            .first()
            .map(|attacker| {
                vec![Op::EndOfTurnAttack {
                    attacker: attacker.clone(),
                    suspend: true,
                }]
            })
            .unwrap_or_default(),
    ))
}

/// Inherited `[When Attacking][OPT]`: delete 1 opponent Digimon with DP ≤ the carrier's DP.
fn inherited_attack_delete(ctx: &Ctx) -> RunResult {
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing); // the carrier of this inherited box is the attacker
    }
    let my_dp = ctx.dp(&iid);
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(my_dp),
            false,
            &DELETE_PICK,
        )? {
            Some(t) => Outcome::Sequence(vec![Op::Delete { iid: t }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT25-018",
    name: "アポロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with as much DP as this Digimon or less.",
                "【アタック時】[ターン1回]このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【攻击时】[每回合1次]消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] For the turn, all of your opponent's Digimon get -2000 DP for each of your Digimon. Then, delete 1 of their Digimon with as much DP as this Digimon or less.",
                "【登場時】【進化時】ターン終了まで、相手のデジモン全てを自分のデジモン1体ごとに、DP-2000。その後、このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】在回合結束前，我方每有1隻數碼寶貝，對方全數數碼寶貝的DP值-2000。之後，消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【登场时】【进化时】直到回合结束为止，我方的场上每存在1只数码宝贝，对方的所有数码宝贝DP-2000。此后，消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] 2 of your Digimon may DNA digivolve into [GraceNovamon] in the hand. Then, 1 of your Digimon may attack.",
                "【自分のターン終了時】自分のデジモン2体で手札の「グレイスノヴァモン」にジョグレス進化できる。その後、自分のデジモン1体でアタックできる。",
                "【我方回合結束時】可將我方2隻數碼寶貝合體進化成手牌中的「優雅新星獸」。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合结束时】可以将我方2只数码宝贝合步进化成手牌中的“优雅新星兽”。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if your opponent has a Digimon with 12000 DP or more, reduce the cost by 5.",
                "このカードが登場するとき、DP12000以上の相手のデジモンがいるなら、支払うコスト-5。",
                "這張卡片登場時，若場上存在對方DP值12000以上的數碼寶貝，耗費的消耗值-5。",
                "当此卡牌将要登场时，若对方场上存在DP为12000或更高的数码宝贝，则需支付的费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_discount(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_then_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_then_delete(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_dna_then_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP12K: CardDef = CardDef {
        number: "T-O12",
        name: "Opp12kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP13K: CardDef = CardDef {
        number: "T-O13",
        name: "Opp13kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13500),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static OPP16K: CardDef = CardDef {
        number: "T-O16",
        name: "Opp16kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(16000),
        play_cost: CardNumber::new(16),
        ..CardDef::EMPTY
    };
    // A [GraceNovamon]-named DNA-capable Lv.7.
    static GRACE: CardDef = CardDef {
        number: "T-GRACE",
        name: "グレイスノヴァモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Yellow],
        level: CardNumber::new(7),
        dp: CardNumber::new(16000),
        play_cost: CardNumber::new(20),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // A yellow Lv.6 partner for the DNA pair.
    static YEL6: CardDef = CardDef {
        number: "T-Y6",
        name: "Yel6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // WouldBePlayed: an opponent ≥12000 Digimon on the field → played at 12 − 5 = 7 (memory 10→3).
    // The [On Play] then debuffs it (−2000·1) to 10000 ≤ 12000 and deletes it.
    #[test]
    fn discounted_play_then_debuff_and_delete() {
        let reg = Registry::new(vec![&CARD, &OPP12K]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-018".into()];
        g.players[1].battle.push(inst(10, &["T-O12"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 3, "the −5 discount: 10 − (12 − 5) = 3");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "12000 − 2000 = 10000 ≤ 12000 → deleted"
        );
    }

    // The delete threshold reads the POST-debuff DP: with 2 of your Digimon (−4000) the 16000
    // lands at exactly 12000 (≤ 12000 → in range) and the 13500 at 9500 — BOTH are candidates.
    // The surviving one keeps the −4000 turn debuff. (The ≥12000 opponents also grant the
    // WouldBePlayed −5.)
    #[test]
    fn post_debuff_threshold_and_mass_debuff() {
        let reg = Registry::new(vec![&CARD, &OPP13K, &OPP16K, &FILL]);
        let mut g = base();
        g.memory = 12;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // a 2nd friendly → n = 2 after the play
        g.players[0].hand = vec!["BT25-018".into()];
        g.players[1].battle.push(inst(10, &["T-O13"]));
        g.players[1].battle.push(inst(11, &["T-O16"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Both are post-debuff candidates (9500 and 12000 ≤ 12000): delete the 13500.
                    assert!(options.contains(&10) && options.contains(&11));
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.memory, 5,
            "≥12000 opponents → −5 discount: 12 − (12 − 5) = 5"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the picked one died"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            12000,
            "the survivor keeps the −2000·2 turn debuff"
        );
    }

    // [When Digivolving] (effect index 2): digivolving into Apollomon also debuffs and deletes.
    #[test]
    fn when_digivolving_debuffs_and_deletes() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP13K]);
        let mut g = base();
        g.memory = 12;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT25-018".into()];
        g.players[1].battle.push(inst(10, &["T-O13"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the debuffed-down opponent Digimon died"
        );
    }

    // [End of Your Turn]: DNA into [GraceNovamon] (Apollomon + the yellow Lv.6), the attack
    // declined.
    #[test]
    fn end_of_turn_dna_into_gracenovamon() {
        let reg = Registry::new(vec![&CARD, &GRACE, &YEL6, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-018"]));
        g.players[0].battle.push(inst(2, &["T-Y6"]));
        g.players[0].hand = vec!["T-GRACE".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-2 draw
        g.players[1].deck = vec!["T-FILL".into(); 2]; // p1's turn draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut dna_gated = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                // The one DNA window: the hand [GraceNovamon] + Apollomon + the yellow Lv.6.
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => {
                    dna_gated = true;
                    e.answer_choice(dna_grouped_answer(
                        &options,
                        &groups,
                        "T-GRACE",
                        &["BT25-018", "T-Y6"],
                    ))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(dna_gated, "the DNA gate was offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-GRACE")),
            "the pair DNA digivolved into [GraceNovamon]"
        );
    }

    // Inherited [When Attacking][OPT]: Apollomon BURIED (the inherited box is live only as a
    // digivolution card) under a 12000 top — the carrier deletes an opponent Digimon at or
    // under the carrier's own 12000 DP.
    #[test]
    fn inherited_attack_deletes_up_to_own_dp() {
        static TOP12: CardDef = CardDef {
            number: "T-T12",
            name: "Top12mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP12, &OPP12K, &OPP16K, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-018", "T-T12"]));
        g.players[1].battle.push(inst(10, &["T-O12"]));
        g.players[1].battle.push(inst(11, &["T-O16"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the ≤12000 Digimon is a candidate");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤own-DP Digimon died"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 16000 one stayed"
        );
    }

    // "Then, delete 1 … with as much DP as this Digimon or less" reads the DP the reduction
    // really left: an opponent Digimon immune to your Digimon effects keeps its DP and is not
    // offered, even though the forecast "13000 − 2000 ≤ 12000" would have listed it.
    #[test]
    fn delete_candidates_read_the_real_post_debuff_dp() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(12),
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
        let reg = Registry::new(vec![&CARD, &IMMUNE, &OPP16K, &FILL]);
        let mut g = base();
        g.memory = 12;
        g.players[0].hand = vec!["BT25-018".into()];
        g.players[1].battle.push(inst(10, &["T-IMM"]));
        g.players[1].battle.push(inst(11, &["T-O16"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let label = e.decision().and_then(|d| d.prompt.label.clone());
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&DELETE_PICK) => {
                    panic!("no opponent Digimon is at or below 12000 on the real board");
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[1].battle.len(), 2, "nothing was deleted");
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            13000,
            "the immune one kept its DP"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            14000,
            "the other took −2000"
        );
    }

    // "Then, 1 of your Digimon may attack." is chosen on the board the DNA digivolution left:
    // the new [GraceNovamon] is offered (Q6268) and the two consumed sources are not.
    #[test]
    fn attacker_is_chosen_after_the_dna_digivolution() {
        let reg = Registry::new(vec![&CARD, &GRACE, &YEL6, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-018"]));
        g.players[0].battle.push(inst(2, &["T-Y6"]));
        g.players[0].hand = vec!["T-GRACE".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut checked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-GRACE",
                    &["BT25-018", "T-Y6"],
                )),
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&ATTACKER_PICK) =>
                {
                    assert!(
                        !options.contains(&1) && !options.contains(&2),
                        "the sources are gone"
                    );
                    assert_eq!(options.len(), 1, "only the new Digimon can attack");
                    checked = true;
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseMode { decline, .. } => {
                    e.answer_choice(Answer::Number(if decline == Some(0) { 1 } else { 0 }))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(checked, "the attacker pick came after the DNA digivolution");
    }
}
