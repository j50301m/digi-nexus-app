//! BT10-012 Shoutmon X4B（シャウトモンX4B） — Red/Purple Digimon, Lv.5, DP 9000, play cost 9, Ultimate,
//! [Composite]/[Xros Heart], Data.
//! Digivolve: Red Lv.4: Cost 3 / Purple Lv.4: Cost 3.
//! Effect: ＜Armor Purge＞
//!         [On Play][When Digivolving] You may place 1 Digimon card with [Xros Heart] in its traits
//!           from your hand or from under one of your Tamers under this Digimon as its bottom
//!           digivolution card. Then, if [Beelzemon] is in this Digimon's digivolution cards, return
//!           2 cards with [Xros Heart] in their traits from your trash to your hand.
//!         [Special Play Condition] DigiXros -2: [Shoutmon X4] × [Beelzemon]
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: 2-colour line = TWO single-colour OR lines (Red Lv.4 cost 3 / Purple Lv.4 cost 3).
//!
//! - DigiXros -2: [Shoutmon X4] × [Beelzemon] (two named max-1 slots).

use crate::card_query::catalog::bt10_012 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_012::PLACE_GATE;
use crate::decision::prompt::catalog::bt10_012::PLACE_PICK;
use crate::decision::prompt::catalog::bt10_012::RETURN_PICK;

fn xros_heart(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt10_012::TRAIT_EXACT_1.matches(&d)
}

/// Whether the instance `me`'s stack currently contains a [Beelzemon]-named digivolution card.
fn has_beelzemon_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_BEELZEMON.matches(&d))
    })
}

fn place_then_return(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let ops = gated_place_under_as_digivolution(ctx, me, xros_heart, &PLACE_GATE, &PLACE_PICK)?;
    if ops.is_empty() {
        return return_from_actual_stack(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        return_from_actual_stack(ctx)
    }))
}

fn return_from_actual_stack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let mut ops = Vec::new();
    if has_beelzemon_under(ctx, me) {
        let trash_cands: Vec<usize> = ctx
            .game
            .trash(p)
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(xros_heart))
            .map(|(i, _)| i)
            .collect();
        if !trash_cands.is_empty() {
            let opts: Vec<CardId> = trash_cands
                .iter()
                .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                .collect();
            // "return 2 cards" — mandatory as possible (no "you may"): return min(available, 2).
            let cap = (trash_cands.len().min(2)) as u8;
            let chosen = ctx.pick_from_cards_prompt(opts, cap, cap, &RETURN_PICK)?;
            let indices: Vec<usize> = chosen
                .iter()
                .filter_map(|&pos| trash_cands.get(pos).copied())
                .collect();
            if !indices.is_empty() {
                ops.push(Op::MoveToHand {
                    player: p,
                    zone: CardZone::Trash,
                    indices,
                });
            }
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-012",
    name: "シャウトモンX4B",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COMPOSITE, crate::TypeTrait::XROS_HEART],
    properties: &[Property::ArmorPurge],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["シャウトモンX4"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ベルゼブモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[EffectText {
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
            "[On Play][When Digivolving] You may place 1 Digimon card with [Xros Heart] in its traits from your hand or from under one of your Tamers under this Digimon as its bottom digivolution card. Then, if [Beelzemon] is in this Digimon's digivolution cards, return 2 cards with [Xros Heart] in their traits from your trash to your hand.",
            "【登場時】【進化時】自分の手札かテイマーの下から、特徴に「クロスハート」を持つデジモンカード1枚をこのデジモンの進化元の下に置ける。その後、このデジモンの進化元に「ベルゼブモン」があるとき、自分のトラッシュから、特徴に「クロスハート」を持つカード2枚を手札に戻す。",
            "【登場時】【進化時】從我方手牌中或馴獸師下面，可將1張擁有「Xros Heart」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面。之後，此數碼寶貝的進化元中有「墮天地獄獸」時，從我方廢卡區中，將2張擁有「Xros Heart」特徵的卡片放回手牌。",
            "【登场时】【进化时】可以从我方的手牌或驯兽师下方，将1张拥有“Xros Heart”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方。此后，当此数码宝贝的进化源中存在“别西卜兽”时，从我方的废弃区中，将2张拥有“Xros Heart”特征的卡牌放回到手牌中。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_then_return(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_then_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XH_DIGI: CardDef = CardDef {
        number: "T-XHD",
        name: "XHDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static BEELZE: CardDef = CardDef {
        number: "T-BEEL",
        name: "ベルゼブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static XH_CARD: CardDef = CardDef {
        number: "T-XHC",
        name: "XHCard",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place an [Xros Heart] Digimon from hand under as the bottom digivolution card. No
    // Beelzemon under → no trash return.
    #[test]
    fn on_play_places_hand_card_under() {
        let reg = Registry::new(vec![&CARD, &XH_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT10-012".into(), "T-XHD".into()];
        g.players[0].deck = vec!["T-XHD".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let x4b = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(|x| x.as_str()) == Some("BT10-012"))
            .expect("X4B on field");
        assert!(
            x4b.stack().iter().any(|x| x == "T-XHD"),
            "[Xros Heart] hand card placed under"
        );
        assert_eq!(
            x4b.stack_bottom().map(String::as_str),
            Some("T-XHD"),
            "placed at the bottom"
        );
    }

    // M9d: the place source may be an [Xros Heart] card stored UNDER one of your Tamers — it moves
    // from under the Tamer to under X4B as its bottom digivolution card.
    #[test]
    fn on_play_places_under_tamer_card_under() {
        let reg = Registry::new(vec![&CARD, &XH_DIGI, &TAMER, &BASE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        // A Lv.4 base to digivolve X4B onto, and a Tamer storing an [Xros Heart] card (T-XHD) under it.
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].battle.push(inst(2, &["T-XHD", "T-TAM"]));
        g.players[0].hand = vec!["BT10-012".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // sole candidate = the under-Tamer T-XHD.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let x4b = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(|x| x.as_str()) == Some("BT10-012"))
            .expect("X4B on field");
        assert_eq!(
            x4b.stack_bottom().map(String::as_str),
            Some("T-XHD"),
            "under-Tamer card placed at the bottom"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-TAM".to_string()],
            "stored card removed from under the Tamer"
        );
    }

    // With a [Beelzemon] digivolution card already under, the place clause may be declined, and the
    // Beelzemon-gated return brings back 2 [Xros Heart] cards from the trash.
    #[test]
    fn beelzemon_under_returns_two_from_trash() {
        let reg = Registry::new(vec![&CARD, &XH_DIGI, &BEELZE, &XH_CARD, &BASE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        // X4B digivolves onto a Lv.4 Red base (matching its Red Lv.4 line) that already has a
        // [Beelzemon] buried in its digivolution cards → the Beelzemon-gated return fires.
        g.players[0].battle.push(inst(1, &["T-BEEL", "T-B4"]));
        g.players[0].hand = vec!["BT10-012".into()];
        g.players[0].deck = vec!["T-XHD".into()];
        g.players[0].trash = vec!["T-XHC".into(), "T-XHC".into(), "T-XHD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                // decline the optional place (no [Xros Heart] Digimon in hand anyway)
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // return pick: take 2 [Xros Heart] cards from trash (offsets 0,1).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // 2 cards returned from trash to hand (trash had 3 → 1 left).
        assert_eq!(
            c.players[0].trash.len(),
            1,
            "2 [Xros Heart] returned from trash"
        );
    }
}
