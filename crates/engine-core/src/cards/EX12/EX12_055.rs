//! EX12-055 Andromon（アンドロモン） — Digimon / Black·Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Cyborg]/[ME].
//! Digivolve (standard): Black·Yellow Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.4 w/[Machine]/[ME] trait: Cost 3 (two trait OR lines)
//!   [DNA Digivolve] Black/purple Lv.4 + red/yellow Lv.4: Cost 0 (2×2 = 4 `DnaReq` lines).
//! [Effect]
//!   [On Play] [When Digivolving] Reveal the top 3 cards of your deck. You may play 1 play cost 5
//!     or lower [Machine], [Cyborg] or [ME] trait card among them without paying the cost. Trash
//!     the rest.
//!   [Counter] [Once Per Turn] 1 of your other Digimon may digivolve into a level 6 or lower [ME]
//!     trait Digimon card in the hand without paying the cost.
//! [Inherited Effect]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may
//!     change the attack target to this Digimon.
//! [Security] (none)
//!
//! References: Q6850, §11-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_055::COUNTER_CARD_PICK;
use crate::decision::prompt::catalog::ex12_055::COUNTER_GATE;
use crate::decision::prompt::catalog::ex12_055::COUNTER_HOST_PICK;
use crate::decision::prompt::catalog::ex12_055::PLAY_FREE_PICK;
use crate::decision::prompt::catalog::ex12_055::RETARGET_GATE;

/// A play-cost ≤5 [Machine]/[Cyborg]/[ME]-trait PLAYABLE card (Digimon or Tamer).
fn machine_cyborg_me_le5(d: &impl CardTraits) -> bool {
    (d.is_digimon_card() || d.is_tamer_card())
        && d.is_play_cost_at_most(5)
        && (crate::card_query::catalog::ex12_055::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_055::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::ex12_055::TRAIT_EXACT_3.matches(&d))
}

/// A Lv.≤6 [ME]-trait DIGIMON card — the [Counter] digivolve-into spec.
fn me_digimon_le6(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && d.is_level_at_most(6)
        && crate::card_query::catalog::ex12_055::TRAIT_EXACT_3.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: reveal 3, optionally play 1 matching ≤5 free, trash the rest.
fn reveal_play_trash_rest(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let play = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Deck,
                    pick_cards_from_revealed_where(
                        ctx,
                        &reveal,
                        machine_cyborg_me_le5,
                        0,
                        1,
                        &PLAY_FREE_PICK,
                    ),
                )?
                .first()
                .copied();
            let mut ops = Vec::new();
            if let Some(offset) = play {
                ops.push(Op::PlayRevealedCard {
                    batch: batch.clone(),
                    offset,
                    trigger_on_play: true,
                    enters_suspended: false,
                });
            }
            ops.push(Op::TrashRevealed { batch });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

/// `[Counter][OPT]`: 1 of your OTHER Digimon may digivolve into a Lv.≤6 [ME] hand Digimon card
/// free (the printed digivolution requirements still bind).
fn counter_free_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Only hosts a Lv.≤6 [ME] hand card actually accepts — free is not a requirement waiver.
    let hosts: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().exclude(Some(me)))
        .into_iter()
        .filter(|h| !eligible_hand_slots(ctx, h.clone()).is_empty())
        .collect();
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&COUNTER_GATE, |ctx| {
        let pairs: Vec<_> = hosts
            .iter()
            .flat_map(|host| {
                eligible_hand_slots(ctx, host.clone())
                    .into_iter()
                    .map(move |index| (index, host.clone()))
            })
            .collect();
        let Some((hand_index, host)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &COUNTER_CARD_PICK,
            &COUNTER_HOST_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::ex12_055::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// The hand slots `host` may digivolve into: a Lv.≤6 [ME] Digimon card whose printed line accepts
/// it.
fn eligible_hand_slots(ctx: &Ctx, host: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex12_055::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| me_digimon_le6(&d),
    )
}

/// inherited `[Opponent's Turn][OPT]`: an opponent Digimon attacks → may retarget to the host.
fn inherited_retarget(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Pointless (and confusing) to offer when the host is already the target.
    if ctx
        .game
        .current_attack()
        .as_ref()
        .is_none_or(|a| matches!(&a.target, AttackTarget::Digimon(t) if t == &me))
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&RETARGET_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
        target: AttackTarget::Digimon(me),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-055",
    name: "アンドロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::ME],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Machine]/[ME] trait: Cost 3 (one line per
        // trait alternative).
        DigivolveReq {
            traits: &["マシーン型"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["ME"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            cost: 0,
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターン1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to this Digimon.",
                "【相手のターン】[ターン1回]相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】［每回合1次］對方數碼寶貝攻擊時，可將攻擊對象變更為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为此数码宝贝。",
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
                "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. You may play 1 play cost 5 or lower [Machine], [Cyborg] or [ME] trait card among them without paying the cost. Trash the rest.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の特徴「マシーン型」/「サイボーグ型」/「ME」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。残りは破棄する。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。其中1張擁有「機械型」/「生化型」/「ME」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。廢除其餘卡片。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“机械型”/“改造型”/“ME”特征且登场费用不高于5的卡牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Counter] [Once Per Turn]",
                "【カウンター】[ターン1回]",
                "【反擊】［每回合1次］",
                "【反击】[每回合1次]",
            )),
            text: PromptText::new(
                "[Counter] [Once Per Turn] 1 of your other Digimon may digivolve into a level 6 or lower [ME] trait Digimon card in the hand without paying the cost.",
                "【カウンター】[ターン1回]他の自分のデジモン1体を手札の特徴「ME」を持つLv.6以下のデジモンカードにコストを支払わず進化できる。",
                "【反擊】［每回合1次］我方1隻其他的數碼寶貝不需耗費消耗值即可進化成手牌中擁有「ME」特徵Lv.6以下的數碼寶貝卡。",
                "【反击】[每回合1次]可以不支付费用将我方另1只数码宝贝进化成手牌中拥有“ME”特征且等级不高于Lv.6的数码宝贝卡牌。",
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
                run: |ctx| reveal_play_trash_rest(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_play_trash_rest(ctx),
            },
        ),
        Effect::new(
            When::Counter,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| counter_free_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_retarget(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    // A cost-4 [ME] Lv.4 — the reveal-play target; its line accepts a black Lv.3 for 2.
    static ME4: CardDef = CardDef {
        number: "T-ME455",
        name: "T-ME455",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ME],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A black Lv.3 — the [Counter] digivolve host.
    static BLK3: CardDef = CardDef {
        number: "T-BLK355",
        name: "T-BLK355",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL55",
        name: "T-FILL55",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK55",
        name: "T-ATK55",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BASE4: CardDef = CardDef {
        number: "T-BASE55",
        name: "T-BASE55",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST55",
        name: "T-HOST55",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &ME4, &BLK3, &FILL, &ATTACKER, &HOST, &BASE4])
    }

    #[test]
    fn on_play_reveals_three_plays_one_free_and_trashes_rest() {
        let reg = registry();
        let mut g = game();
        g.memory = 8;
        g.players[0].hand = vec!["EX12-055".into()];
        // deck top (last) = the matching ME4 (offset 0), then two non-matching fillers.
        g.players[0].deck = vec!["T-FILL55".into(), "T-FILL55".into(), "T-ME455".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        let d = e.decision().expect("the owned reveal's play choice");
        assert_eq!(
            d.prompt.revealed.len(),
            3,
            "the live reveal batch holds all three cards"
        );
        assert!(
            e.game().players[0].deck.is_empty(),
            "the batch has removed its cards from deck"
        );
        assert!(
            e.game().players[0].hand.is_empty(),
            "no revealed card reached hand before the choice"
        );
        assert!(
            e.game().players[0].trash.is_empty(),
            "no revealed card was trashed before the choice"
        );
        r = e.answer_choice(Answer::Indices(vec![0])); // play the sole ≤5 M/C/ME candidate
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-ME455")),
            "the revealed [ME] card was played free"
        );
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|t| *t == "T-FILL55")
                .count(),
            2,
            "the rest were TRASHED (not bottomed)"
        );
        assert!(c.players[0].deck.is_empty());
        assert_eq!(c.memory, 8 - 7, "only the hard play cost 7 was paid");
    }

    #[test]
    fn on_play_declining_the_revealed_card_trashes_the_owned_batch() {
        let reg = registry();
        let mut g = game();
        g.memory = 8;
        g.players[0].hand = vec!["EX12-055".into()];
        g.players[0].deck = vec!["T-FILL55".into(), "T-FILL55".into(), "T-ME455".into()];
        let mut e = Engine::new(g, &reg);

        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("the optional revealed-card play");
        assert_eq!(
            d.prompt.revealed.len(),
            3,
            "all three remain in the owned batch on decline"
        );
        assert!(
            e.game().players[0].trash.is_empty(),
            "the rest are not trashed before the answer"
        );

        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].deck.is_empty());
        assert!(c.players[0].hand.is_empty());
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-ME455")),
            "declining the optional play leaves the candidate unplayed"
        );
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|t| *t == "T-FILL55" || *t == "T-ME455")
                .count(),
            3,
            "the entire owned batch is trashed after the declined play"
        );
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card reveals 3, plays 1 matching free, trashes the rest.
    #[test]
    fn when_digivolving_reveals_plays_one_free_and_trashes_rest() {
        let reg = registry();
        let mut g = game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-BASE55"])); // Black Lv.4 — matches the digivolve req
        g.players[0].hand = vec!["EX12-055".into()];
        // The §8-1-3 digivolve draw eats the top card first — an extra filler at the very top
        // absorbs that draw, leaving the same [FILL, FILL, ME4] top-3 for this box's own reveal.
        g.players[0].deck = vec![
            "T-FILL55".into(),
            "T-FILL55".into(),
            "T-ME455".into(),
            "T-FILL55".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Indices(vec![0])); // play the sole ≤5 M/C/ME candidate
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-ME455")),
            "the revealed [ME] card was played free"
        );
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|t| *t == "T-FILL55")
                .count(),
            2,
            "the rest were TRASHED (not bottomed)"
        );
    }

    // [Counter][OPT]: during the opponent's attack, the OTHER Digimon digivolves into a hand
    // Lv.≤6 [ME] card free (the printed line accepts the black Lv.3 source).
    #[test]
    fn counter_digivolves_the_other_digimon_free() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["EX12-055"]));
        g.players[0].battle.push(inst(2, &["T-BLK355"]));
        g.players[0].hand = vec!["T-ME455".into()];
        g.players[0].deck = vec!["T-FILL55".into(); 2];
        g.players[0].security = vec![SecCard::down("T-FILL55".into())];
        g.players[1].battle.push(inst(10, &["T-ATK55"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision, "the counter offer pauses");
        // §11-3 counter choice: Indices[0] = activate the sole field [Counter].
        let answers = [
            Answer::Indices(vec![0]),
            Answer::Indices(vec![0, 1]), // the matching hand card and OTHER Digimon 2
        ];
        let mut i = 0;
        while r == StepResult::AwaitDecision && i < answers.len() {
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

            r = e.answer_choice(answers[i].clone());
            i += 1;
        }
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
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
            assert!(guard < 10, "unexpected decision loop");
            r = e.answer_choice(Answer::Number(0)); // any attack follow-ups
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let other = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            other.stack_top().map(String::as_str),
            Some("T-ME455"),
            "the other Digimon digivolved via the [Counter]"
        );
        assert_eq!(c.memory, 0, "the digivolve was free (cost 0)");
        assert!(c.players[0].hand.iter().all(|h| h != "T-ME455"));
    }

    // Q1740: free is not "requirements waived". An [ME] hand card whose only line wants a GREEN
    // Lv.3 refuses the black Lv.3, so no host qualifies and the counter gate is never offered.
    #[test]
    fn a_source_the_printed_line_rejects_asks_nothing() {
        static ME4_GREEN_LINE: CardDef = CardDef {
            number: "T-ME455G",
            name: "T-ME455G",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::ME],
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ME4_GREEN_LINE, &BLK3, &FILL, &ATTACKER]);
        let mut g = game();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["EX12-055"]));
        g.players[0].battle.push(inst(2, &["T-BLK355"]));
        g.players[0].hand = vec!["T-ME455G".into()];
        g.players[0].deck = vec!["T-FILL55".into(); 2];
        g.players[0].security = vec![SecCard::down("T-FILL55".into())];
        g.players[1].battle.push(inst(10, &["T-ATK55"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let answers = [Answer::Indices(vec![0]), Answer::Indices(vec![0, 1])];
        let mut kinds: Vec<String> = Vec::new();
        let mut i = 0;
        while r == StepResult::AwaitDecision && i < answers.len() {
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

            kinds.push(format!("{:?}", e.decision().expect("decision").kind));
            r = e.answer_choice(answers[i].clone());
            i += 1;
        }
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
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
            assert!(guard < 10, "unexpected decision loop");
            kinds.push(format!("{:?}", e.decision().expect("decision").kind));
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !kinds.iter().any(|k| k.starts_with("YesNo")),
            "no host a hand [ME] card accepts → the counter gate is never offered, got {kinds:?}"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-BLK355".to_string()]),
            "the stack is unchanged"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-ME455G"),
            "the card stayed in hand"
        );
        assert_eq!(c.memory, 0, "nothing was paid");
    }

    #[test]
    fn inherited_retargets_opponent_attack_to_host() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        // 055 BURIED under a big host — its inherited box is live.
        g.players[0].battle.push(inst(1, &["EX12-055", "T-HOST55"]));
        let mut decoy = inst(2, &["T-FILL55"]);
        decoy.suspended = true;
        g.players[0].battle.push(decoy);
        g.players[1].battle.push(inst(10, &["T-ATK55"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        assert_eq!(r, StepResult::AwaitDecision, "the retarget gate pauses");
        r = e.answer_choice(Answer::Bool(true));
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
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
            assert!(guard < 10, "unexpected decision loop");
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the original target survived (the attack was re-aimed at the host)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker lost the battle against the 11000-DP host"
        );
        assert_eq!(CARD.digivolve.len(), 4, "two colour + two trait SDC lines");
        assert_eq!(CARD.dna.len(), 4, "2×2 OR-colour DNA combinations");
    }
}
