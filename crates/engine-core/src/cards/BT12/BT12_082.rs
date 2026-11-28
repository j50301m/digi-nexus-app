//! BT12-082 Baalmon (X Antibody)（バアルモンX抗体） — Digimon / Purple / Lv.5 / DP 8000 / play 8
//! digivolve: Purple Lv.4: cost 3 · [Special Digivolution Condition] [Digivolve] 0 from [Baalmon]
//! Form: Ultimate · Attribute: Free · Traits: [Wizard]/[X-Antibody]
//! [Effect] [When Digivolving] Return 1 [X Antibody] from your trash to your hand.
//!          [When Digivolving] Trash the top 3 cards of your deck. If this Digimon has [Baalmon] or
//!          [X Antibody] in its digivolution cards, delete 1 of your opponent's level 4 or lower
//!          Digimon instead.
//! [Inherited] [Your Turn] While this Digimon has the [Wizard] or [Demon Lord] trait, it gets +2000 DP.
//! [Security] (none)

use crate::card_query::catalog::bt12_082 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_082::DELETE_PICK;
use crate::decision::prompt::catalog::bt12_082::RETURN_PICK;

/// "1 [X Antibody]" — a card whose NAME is exactly [X Antibody] (the BT9-046 Option; NOT the trait).
fn x_antibody_named(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

fn return_x_antibody(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(x_antibody_named))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing); // "Return 1 …" — nothing to return
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&sel) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&(idx, _)) = cands.get(sel) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

/// Whether the field instance `iid` has an under-card NAMED [Baalmon] or [X Antibody].
fn qualifying_under_card(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| query::NAME_EXACT_BAALMON.matches(&d) || query::PRINTED_1.matches(&d))
}

fn mill_or_delete(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if qualifying_under_card(ctx, me) {
        // "delete 1 of your opponent's level 4 or lower Digimon instead" (no mill).
        let target =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE_PICK)?;
        Ok(match target {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing, // no valid target → the "instead" simply does nothing
        })
    } else {
        Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
            player: ctx.controller,
            n: 3,
        }]))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT12-082",
    name: "バアルモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Baalmon] (bare name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("バアルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Return 1 [X Antibody] from your trash to your hand.",
                "【進化時】自分のトラッシュから、「X抗体」1枚を手札に戻す。",
                "【進化時】從我方廢卡區中，1張「X抗體」放回手牌。",
                "【进化时】从我方的废弃区中，将1张“X抗体”放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Trash the top 3 cards of your deck. If this Digimon has [Baalmon] or [X Antibody] in its digivolution cards, delete 1 of your opponent's level 4 or lower Digimon instead.",
                "【進化時】自分のデッキの上から3枚破棄する。このデジモンの進化元に「バアルモン」か「X抗体」があるとき、代わりにLv.4以下の相手のデジモン1体を消滅させる。",
                "【進化時】從我方卡組最上面廢除3張卡片。此數碼寶貝的進化元中有「巴爾獸」或「X抗體」時，則替換成消滅對方1隻Lv.4以下的數碼寶貝。",
                "【进化时】丢弃我方卡组最上方的3张卡牌。当此数码宝贝的进化源中存在“巴力兽”或“X抗体”时，则效果改为消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_x_antibody(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mill_or_delete(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |argument_0| {
                inherited_wizard_dl_condition(
                    argument_0,
                    &crate::card_query::catalog::bt12_082::TRAIT_EXACT_1,
                    &crate::card_query::catalog::bt12_082::TRAIT_EXACT_2,
                )
            },
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BAALMON4: CardDef = CardDef {
        number: "T-BAAL",
        name: "バアルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WIZARD],
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static X_ANTIBODY_OPT: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Demonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DEMON_LORD],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_digivolve_and_xantibody_trait() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("バアルモン") && r.cost == 0)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // [When Digivolving] from [Baalmon]: return the [X Antibody] from trash AND (qualifier under-card)
    // delete an opp Lv≤4 instead of milling.
    #[test]
    fn when_digivolving_returns_xantibody_and_deletes_opp_le4() {
        let reg = Registry::new(vec![&CARD, &BAALMON4, &X_ANTIBODY_OPT, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BAAL"])); // [Baalmon] Lv.4 source → qualifier under-card
        g.players[0].hand = vec!["BT12-082".into()];
        g.players[0].trash = vec!["T-XAB".into()]; // an [X Antibody] in trash to return
        g.players[0].deck = vec!["D1".into(), "D2".into(), "D3".into(), "D4".into()];
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // T-BAAL matches both digivolve lines (Purple Lv.4 cost 3 / from [Baalmon] cost 0) →
                // the engine asks which cost line; pick line 0.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // return X Antibody
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])), // delete the opp Lv.4
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-XAB"),
            "[X Antibody] returned to hand"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "opp Lv.4 deleted (instead of mill)"
        );
        // No mill (delete-instead): only the §8-1-3 draw moved a deck card; trash has just the OPP top.
        assert!(
            !c.players[0].trash.iter().any(|x| x.starts_with('D')),
            "no mill when deleting instead"
        );
    }

    // [When Digivolving] without a qualifier under-card → mill 3 (and still return the [X Antibody]).
    #[test]
    fn when_digivolving_no_qualifier_mills_3() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &X_ANTIBODY_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P4"])); // not a qualifier
        g.players[0].hand = vec!["BT12-082".into()];
        g.players[0].trash = vec!["T-XAB".into()];
        g.players[0].deck = vec!["D1".into(), "D2".into(), "D3".into(), "D4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| x.starts_with('D'))
                .count(),
            3,
            "milled 3"
        );
    }

    // Inherited [Your Turn] +2000 DP while [Wizard]/[Demon Lord] top.
    #[test]
    fn inherited_dp_while_wizard_or_demon_lord() {
        let reg = Registry::new(vec![&CARD, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.players[0].battle.push(inst(1, &["BT12-082", "T-TOP6"])); // [Demon Lord] top
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 11000 + 2000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000 + 2000);
    }
}
