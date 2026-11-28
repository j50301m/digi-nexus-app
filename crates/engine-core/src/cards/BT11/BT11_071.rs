//! BT11-071 MusouKnightmon（ムソーナイトモン） — Black/Purple Digimon, Lv.5, DP 8000, play cost 10, Ultimate,
//! [Enhancement]/[Bagra Army]/[Twilight], Virus.
//! Digivolve: Black Lv.5: Cost 2 / Purple Lv.4: Cost 4.
//! (Rule) Name: also treated as [DarkKnightmon] and [Tuwarmon].
//! Effect: [On Play][When Digivolving] You may place 1 Digimon card with [Knightmon] in its name or
//!           [Bagra Army] in its traits from your hand or trash under this Digimon as its top
//!           digivolution card. Then, if [Tuwarmon] is in this Digimon's digivolution cards,
//!           ＜De-Digivolve 1＞ 3 of your opponent's Digimon.
//!         [On Deletion] You may return up to 2 black and/or purple Digimon cards from your Trash to
//!           your hand.
//! Special Play Condition: DigiXros -2: [DarkKnightmon] × [Tuwarmon].
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: the two SEPARATE printed lines (Black Lv.5 cost 2 / Purple Lv.4 cost 4) — distinct
//!   level+cost, authored as two lines (NOT a single 2-colour AND; the levels differ).
//!
//! - digixros (M9): DigiXros -2 over two name slots [DarkKnightmon] × [Tuwarmon].
//!
//! - effect[2] `[On Deletion]`: OPTIONALLY return ≤2 black and/or purple Digimon cards from trash to
//!   hand (a 0..2 mass pick over the matching trash cards).
//!
//! References: Q2099.

use crate::card_query::catalog::bt11_071 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_071::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt11_071::PLACE_PICK;
use crate::decision::prompt::catalog::bt11_071::RETURN_PICK;

/// "a Digimon card with [Knightmon] in its name or [Bagra Army] in its traits" — the place candidate.
fn knightmon_or_bagra(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_CONTAINS_KNIGHTMON.matches(&d)
            || crate::card_query::catalog::bt11_071::TRAIT_EXACT_1.matches(&d))
}

/// "a black and/or purple Digimon card" — the [On Deletion] return candidate.
fn black_or_purple_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (d.printed_colors().contains(&Color::Black)
            || d.printed_colors().contains(&Color::Purple))
}

fn reveal_body(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // (a) OPTIONAL "you may place 1 …" from hand OR trash → TOP digivolution card.
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(knightmon_or_bagra) {
                cands.push((Zone::Hand, i, c.clone()));
            }
        }
        for (i, c) in ctx.game.trash(p).iter().enumerate() {
            if ctx.registry.get(c).is_some_and(knightmon_or_bagra) {
                cands.push((Zone::Trash, i, c.clone()));
            }
        }
    }
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let zones: Vec<CardZone> = cands
            .iter()
            .map(|(z, _, _)| match z {
                Zone::Hand => CardZone::Hand,
                _ => CardZone::Trash,
            })
            .collect();
        if let Some(&j) = ctx
            .pick_from_cards_zoned_prompt(opts, zones, 0, 1, &PLACE_PICK)?
            .first()
            && let Some((zone, index, _)) = cands.get(j).cloned()
        {
            match zone {
                Zone::Hand => ops.push(Op::PlaceHandCardUnderAsDigivolution {
                    host: me.clone(),
                    hand_index: index,
                    bottom: false, // false = directly BELOW the active top (the TOP digivolution card)
                }),
                Zone::Trash => ops.push(Op::PlaceTrashCardsUnder {
                    order: PlacementOrder::Choose,
                    player: p,
                    host: me.clone(),
                    indices: vec![index],
                    below_top: true, // true = directly BELOW the active top (the TOP digivolution card)
                }),
                _ => {}
            }
        }
    }
    if ops.is_empty() {
        return dedigivolve_after_placement(ctx, me);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        dedigivolve_after_placement(ctx, me)
    }))
}

fn dedigivolve_after_placement(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops = Vec::new();
    let tuwarmon_under = ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_TUWARMON.matches(&d))
    });
    if tuwarmon_under {
        // "3 of your opponent's Digimon" carries no "may": §15-1-5 mandatory, §1-3-2 as many as
        // possible — forced at 3, fewer only when fewer exist.
        let targets = ctx.pick_digimons_prompt(Filter::opponent_digimon(), 3, 3, &DEDIGI_PICK)?;
        ops.extend(Simultaneous::DeDigivolve { targets, max: 1 }.into_ops());
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "return up to 2 black and/or purple Digimon cards from your Trash to your hand" — a 0..2 mass pick.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(black_or_purple_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let cap = 2u8.min(cands.len() as u8);
    let chosen = ctx.pick_from_cards_prompt(opts, 0, cap, &RETURN_PICK)?;
    if chosen.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let indices: Vec<usize> = chosen
        .iter()
        .filter_map(|&j| cands.get(j).map(|(i, _)| *i))
        .collect();
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-071",
    name: "ムソーナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(10),
    also_named: &["ダークナイトモン", "ツワーモン"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ENHANCEMENT,
        crate::TypeTrait::BAGRA_ARMY,
        crate::TypeTrait::TWILIGHT,
    ],
    // DigiXros -2: [DarkKnightmon] × [Tuwarmon] (two name slots, each max 1).
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ダークナイトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ツワーモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] You may place 1 Digimon card with [Knightmon] in its name or [Bagra Army] in its traits from your hand or trash under this Digimon as its top digivolution card. Then, if [Tuwarmon] is in this Digimon's digivolution cards, ＜De-Digivolve 1＞ 3 of your opponent's Digimon.",
                "【登場時】【進化時】自分の手札かトラッシュから、名称に「ナイトモン」を含むか、特徴に「バグラ軍」を持つデジモンカード1枚をこのデジモンの進化元の1番上に置ける。その後、このデジモンの進化元に「ツワーモン」があるとき、相手のデジモン3体を≪退化1≫。",
                "【登場時】【進化時】從我方的手牌或廢卡區中，可將1張名稱包含「騎士獸」、或擁有「巴古拉軍」特徵的數碼寶貝卡放在此數碼寶貝的進化元最上面。之後，此數碼寶貝的進化元中有「強者獸」時，將對方3隻數碼寶貝《退化1》。",
                "【登场时】【进化时】可以从我方的手牌或废弃区中，将1张名称中包含“骑士兽”或拥有“巴格拉军”特征的数码宝贝卡牌置于此数码宝贝的进化源最上方。此后，当此数码宝贝的进化源中存在“强者兽”时，将对方的3只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may return up to 2 black and/or purple Digimon cards from your Trash to your hand.",
                "【消滅時】自分のトラッシュから、黒か紫のデジモンカード2枚までを手札に戻せる。",
                "【消滅時】從我方廢卡區中，可將至多2張黑色或紫色的數碼寶貝卡放回手牌。",
                "【消灭时】可以从我方的废弃区中，将最多2张黑色或紫色数码宝贝卡牌放回到手牌中。",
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
                run: |ctx| reveal_body(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_body(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KNIGHT: CardDef = CardDef {
        number: "T-KN",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TUWAR: CardDef = CardDef {
        number: "T-TW",
        name: "ツワーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static PURPLE_TRASH: CardDef = CardDef {
        number: "T-PT",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn rule_alias_and_digixros_shape() {
        assert!(test_name_is(&CARD, "ダークナイトモン"));
        assert!(test_name_is(&CARD, "ツワーモン"));
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
        assert_eq!(CARD.digixros[0].materials.len(), 2);
        // Two separate single-colour lines (distinct level+cost), NOT a 2-colour AND.
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(5) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(4) && r.cost == 4)
        );
    }

    // [When Digivolving]: digivolve MusouKnightmon onto a source that already carries a [Tuwarmon]
    // digivolution card, place a [Knightmon] from hand under self (top); the "Then" [Tuwarmon] gate
    // passes → ＜De-Digivolve 1＞ on the opponent's Digimon. (Same `reveal_body` as [On Play].)
    #[test]
    fn digivolving_places_knightmon_then_dedigivolves_with_tuwarmon() {
        let reg = Registry::new(vec![&CARD, &KNIGHT, &TUWAR, &SRC5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        // A Black Lv.5 source (T-S5) carrying a [Tuwarmon] as a digivolution card, so after the
        // digivolve [Tuwarmon] is one of MusouKnightmon's digivolution cards and the "Then" gate passes.
        g.players[0].battle.push(inst(1, &["T-TW", "T-S5"]));
        g.players[0].hand = vec!["BT11-071".into(), "T-KN".into()]; // hand: the card to play + Knightmon
        // opponent Digimon with a stack to de-digivolve.
        g.players[1].battle.push(inst(10, &["T-FOE", "T-FOE"]));
        g.players[0].deck = vec!["T-FOE".into(); 3]; // §8-1-3 draw filler
        let mut e = Engine::new(g, &reg);
        // Digivolve onto the Lv.5 source (Black Lv.5 line, cost 2). Triggers [When Digivolving].
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Place pick: the Knightmon (now hand index 0 after the played card left the hand).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .stack()
                            .iter()
                            .any(|c| c == "T-KN"),
                        "the placement must finish before the de-digivolve question"
                    );
                    // de-digivolve target: the opponent (up to 3 — here just iid 10).
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // MusouKnightmon (the digivolved iid 1) has the Knightmon as a digivolution card.
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT11-071"),
            "MusouKnightmon on top"
        );
        assert!(
            me.stack().iter().any(|x| x == "T-KN"),
            "Knightmon placed under self"
        );
        // The opponent's stack was de-digivolved (2 → 1 card).
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(opp.stack().len(), 1, "opponent de-digivolved by 1");
    }

    // A Lv.3 top card — §16-12's floor, so a stack wearing it gives up nothing. Deliberately
    // neither [Knightmon]-named nor [Bagra Army], so it is never a place candidate.
    static FOE3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // The ＜De-Digivolve 1＞ window has to MARK the targets that picking would waste. The
    // marker comes from a dry run that answers the pick and reads the refusal the resulting op
    // recorded, so it exists only while nothing stands between this pick and its ops — which is the
    // shape this body already has (the placement finishes before the continuation selects de-digivolution
    // targets). Any question raised after this pick would blind the dry run instead.
    #[test]
    fn dedigivolve_window_marks_the_targets_it_cannot_affect() {
        let reg = Registry::new(vec![&CARD, &TUWAR, &SRC5, &FOE, &FOE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-TW", "T-S5"])); // [Tuwarmon] already under → "Then" holds
        g.players[0].hand = vec!["BT11-071".into()];
        g.players[0].deck = vec!["T-FOE".into(); 3]; // §8-1-3 draw — no place candidate in it
        g.players[1].battle.push(inst(10, &["T-FOE"])); // one card → nothing to peel
        g.players[1].battle.push(inst(11, &["T-FOE", "T-F3"])); // Lv.3 on top → §16-12 floor
        g.players[1].battle.push(inst(12, &["T-FOE", "T-FOE"])); // really loses a card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while let Some(DecisionKind::ChoosePendingEffect { options }) =
            e.decision().map(|d| d.kind.selection_kind().clone())
        {
            r = e.answer_choice(Answer::Number(options.len() as i32));
        }
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().map(|d| d.kind.selection_kind().clone()),
            Some(DecisionKind::ChooseDigimon {
                options: vec![10, 11, 12],
                min: 3,
                max: 3,
                allow_none: false,
            }),
            "hand and trash hold no place candidate, so this pick is the body's first question"
        );
        assert_eq!(
            probe_reasons(&e),
            vec![
                Some(NoEffectReason::NothingToPeel),
                Some(NoEffectReason::BelowFloor),
                None,
            ],
        );
    }

    // effects[0] [On Play] (a direct hand play, not a digivolution): places a [Knightmon] under
    // itself; without a [Tuwarmon] under-card the "Then" gate is skipped.
    #[test]
    fn on_play_from_hand_places_knightmon() {
        let reg = Registry::new(vec![&CARD, &KNIGHT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT11-071".into(), "T-KN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT11-071"))
            .expect("on field");
        assert!(
            me.stack().iter().any(|x| x == "T-KN"),
            "Knightmon placed under self via the direct-play [On Play] box"
        );
    }

    // [On Deletion]: return ≤2 black/purple Digimon from trash to hand.
    #[test]
    fn on_deletion_returns_black_purple_from_trash() {
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 deletes p0's MusouKnightmon
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        // §11-2-7-1: a Digimon attack target must be SUSPENDED — iid 1 (the deleted MusouKnightmon)
        // must be suspended for p1's attack to be legal.
        let mut mk = inst(1, &["BT11-071"]);
        mk.suspended = true;
        g.players[0].battle.push(mk);
        g.players[0].trash = vec!["T-KN".into(), "T-PT".into()]; // a black + a purple Digimon
        // a big p1 attacker to delete the 8000 MusouKnightmon.
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KNIGHT, &PURPLE_TRASH, &SRC5, &FOE, &BIG]);
        g.players[1].battle.push(inst(10, &["T-BIG"]));
        g.players[1].deck = vec!["T-FOE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The trash now also holds the just-deleted MusouKnightmon (a black/purple Digimon),
                // so the candidate list can exceed the "up to 2" cap — pick exactly the two pre-existing
                // trash Digimon (T-KN, T-PT) by their option positions.
                DecisionKind::ChooseCards { options, .. } => {
                    let chosen: Vec<usize> = options
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| *c == "T-KN" || *c == "T-PT")
                        .map(|(i, _)| i)
                        .collect();
                    e.answer_choice(Answer::Indices(chosen))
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
            c.players[0].hand.iter().any(|x| x == "T-KN"),
            "black Digimon returned to hand"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PT"),
            "purple Digimon returned to hand"
        );
    }
    #[test]
    fn newly_placed_tuwarmon_enables_dedigivolution_but_declining_does_not() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &TUWAR, &FOE]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].hand = vec!["BT11-071".into(), "T-TW".into()];
            for iid in 10..14 {
                g.players[1].battle.push(inst(iid, &["T-FOE", "T-FOE"]));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut asked = false;
            for _ in 0..20 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseCards {
                        options, min: 0, ..
                    } => {
                        assert_eq!(options, vec!["T-TW".to_string()]);
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        assert_eq!(options, vec![10, 11, 12, 13]);
                        asked = true;
                        assert!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .any(|i| i.stack() == ["T-TW", "BT11-071"])
                        );
                        e.answer_choice(Answer::Iids(vec![10, 11, 12]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(asked, accept);
            assert_eq!(
                e.committed().players[1].battle[0].stack().len(),
                if accept { 1 } else { 2 }
            );
            assert_eq!(e.committed().players[1].battle[3].stack().len(), 2);
            assert_eq!(
                e.committed().players[0].hand.iter().any(|c| c == "T-TW"),
                !accept
            );
        }
    }
}
