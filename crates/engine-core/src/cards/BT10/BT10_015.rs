//! BT10-015 Shoutmon X5B（シャウトモンX5B） — Red/Purple Digimon, Lv.6, DP 12000, play cost 11, Mega,
//! [Composite]/[Xros Heart], Data.
//! Digivolve: Red Lv.5: Cost 4 / Purple Lv.5: Cost 4.
//! Effect: ＜Blocker＞ ＜Armor Purge＞
//!         [On Play][When Digivolving] You may place 1 Digimon card with [Xros Heart] in its traits
//!           from your hand or from under one of your Tamers under this Digimon as its bottom
//!           digivolution card. Then, if [Beelzemon] is in this Digimon's digivolution cards, you may
//!           play 1 level 4 or lower Digimon card with [Xros Heart] in its traits from your trash
//!           without paying its play cost.
//!         [Special Play Condition] DigiXros -2: [Shoutmon X5] × [Beelzemon]
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: 2-colour line = TWO single-colour OR lines (Red Lv.5 cost 4 / Purple Lv.5 cost 4).
//!
//! - DigiXros -2: [Shoutmon X5] × [Beelzemon] (two named max-1 slots).

use crate::card_query::catalog::bt10_015 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_015::PLACE_GATE;
use crate::decision::prompt::catalog::bt10_015::PLACE_PICK;

use crate::decision::prompt::catalog::bt10_015::PLAY_PICK;

fn xros_heart(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt10_015::TRAIT_EXACT_1.matches(&d)
}

fn has_beelzemon_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_BEELZEMON.matches(&d))
    })
}

fn place_then_play(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let ops = gated_place_under_as_digivolution(ctx, me, xros_heart, &PLACE_GATE, &PLACE_PICK)?;
    if ops.is_empty() {
        return play_from_actual_stack(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        play_from_actual_stack(ctx)
    }))
}

fn play_from_actual_stack(ctx: &Ctx) -> RunResult {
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
            .filter(|(_, c)| {
                ctx.registry.get(c).is_some_and(|d| {
                    d.printed_card_type() == CardType::Digimon
                        && d.printed_level().matches(|l| l <= 4)
                        && xros_heart(d)
                })
            })
            .map(|(i, _)| i)
            .collect();
        if !trash_cands.is_empty() {
            let opts: Vec<CardId> = trash_cands
                .iter()
                .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                .collect();
            if let Some(&pos) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Trash,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
                && let Some(&index) = trash_cands.get(pos)
            {
                ops.push(Op::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    player: p,
                    zone: Zone::Trash,
                    index,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                });
            }
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-015",
    name: "シャウトモンX5B",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
    ],
    traits: &[crate::TypeTrait::COMPOSITE, crate::TypeTrait::XROS_HEART],
    properties: &[Property::Blocker, Property::ArmorPurge],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["シャウトモンX5"]),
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
            "[On Play][When Digivolving] You may place 1 Digimon card with [Xros Heart] in its traits from your hand or from under one of your Tamers under this Digimon as its bottom digivolution card. Then, if [Beelzemon] is in this Digimon's digivolution cards, you may play 1 level 4 or lower Digimon card with [Xros Heart] in its traits from your trash without paying its play cost.",
            "【登場時】【進化時】自分の手札かテイマーの下から、特徴に「クロスハート」を持つデジモンカード1枚をこのデジモンの進化元の下に置ける。その後、このデジモンの進化元に「ベルゼブモン」があるとき、自分のトラッシュから、特徴に「クロスハート」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
            "【登場時】【進化時】從我方手牌中或馴獸師下面，可將1張擁有「Xros Heart」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面。之後，此數碼寶貝的進化元中有「墮天地獄獸」時，從我方廢卡區中，1張擁有「Xros Heart」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
            "【登场时】【进化时】可以从我方的手牌或驯兽师下方，将1张拥有“Xros Heart”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方。此后，当此数码宝贝的进化源中存在“别西卜兽”时，可以从我方的废弃区中不支付费用登场1张拥有“Xros Heart”特征且等级不高于Lv.4的数码宝贝卡牌。",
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
                run: |ctx| place_then_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_then_play(ctx),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };

    #[test]
    fn keywords_present() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT10-015"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "＜Blocker＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::ArmorPurge),
            "＜Armor Purge＞"
        );
    }

    // M9d: the place source may be an [Xros Heart] card stored UNDER one of your Tamers.
    #[test]
    fn place_under_tamer_card_under() {
        let reg = Registry::new(vec![&CARD, &XH_DIGI, &TAMER, &BASE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B5"])); // a Lv.5 base to digivolve X5B onto
        g.players[0].battle.push(inst(2, &["T-XHD", "T-TAM"])); // [Xros Heart] card stored under a Tamer
        g.players[0].hand = vec!["BT10-015".into()];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let x5b = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-015"))
            .expect("X5B on field");
        assert_eq!(
            x5b.stack_bottom().map(String::as_str),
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

    // [On Play] place a [Xros Heart] Digimon from hand under; with [Beelzemon] under, play a
    // Lv.4-or-lower [Xros Heart] Digimon from trash free.
    #[test]
    fn place_then_play_from_trash_with_beelzemon() {
        let reg = Registry::new(vec![&CARD, &XH_DIGI, &BEELZE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT10-015".into(), "T-BEEL".into()];
        g.players[0].deck = vec!["T-XHD".into(); 2];
        g.players[0].trash = vec!["T-XHD".into()]; // Lv.3 [Xros Heart] in trash to free-play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&PLAY_PICK) {
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().map(String::as_str) == Some(CARD.number)
                            && i.stack_bottom().map(String::as_str) == Some(BEELZE.number)),
                    "the placement must land before the independent play question"
                );
                assert!(!e.game().players[0].hand.iter().any(|c| c == BEELZE.number));
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // place gate yes → pick the [Beelzemon] (hand idx, now sole [Xros Heart] Digimon).
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Beelzemon placed under X5B; the Lv.3 [Xros Heart] played from trash to the field.
        let x5b = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(|x| x.as_str()) == Some("BT10-015"))
            .expect("X5B");
        assert!(
            x5b.stack().iter().any(|x| x == "T-BEEL"),
            "[Beelzemon] placed under"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-XHD").count(),
            0,
            "trash card was played"
        );
    }
}
