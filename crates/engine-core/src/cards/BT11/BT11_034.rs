//! BT11-034 Cutemon（キュートモン） — Yellow Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Fairy]/[Xros Heart], Vaccine.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from Lv.2 w/[Xros Heart] in traits
//!         [On Play] Place 1 Digimon card with [Xros Heart] in its traits from your trash under 1 of
//!           your Tamers. If you have a Digimon with [Dorulumon] in its name or with [Dorulumon] in its
//!           digivolution cards, place up to 2 Digimon cards with [Xros Heart] in their traits from your
//!           trash under 1 of your Tamers instead.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve lines: printed Yellow Lv.2 cost 0 PLUS the [Special Digivolution Condition]
//!   "[Digivolve] 0 from Lv.2 w/[Xros Heart] in traits" (colour-agnostic, Lv.2, trait line).
//! - effect[0] `[On Play]`: place from trash UNDER a Tamer (`Op::PlaceTrashCardUnderTamer` — public
//!   face-up DigiXros material, the BT10-107 precedent). The base clause places exactly 1; the
//!   ＜Dorulumon＞ branch (a controlled Digimon with [Dorulumon] in its NAME or in its digivolution
//!   cards) raises the cap to "up to 2". "Place 1 … under 1 of your Tamers" — the mandatory base
//!   count is read as a mass pick (1 if no Dorulumon, up to 2 if Dorulumon), then one Tamer pick. No
//!   trash candidate OR no Tamer → the clause is skipped.

use crate::card_query::catalog::bt11_034 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_034::TAMER_PICK;
use crate::decision::prompt::catalog::bt11_034::UNDER_PICK_ONE;
use crate::decision::prompt::catalog::bt11_034::UNDER_PICK_TWO;

/// "a Digimon card with [Xros Heart] in its traits" — the place-under candidate (rule-trait aware).
fn xros_heart_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt11_034::TRAIT_EXACT_1.matches(&d)
}

/// Whether the controller has a Digimon with [Dorulumon] in its NAME or among its digivolution cards
/// (the active top OR any under-card whose name contains "Dorulumon"; alias-aware).
fn controls_dorulumon(ctx: &Ctx) -> bool {
    let p = ctx.controller;
    ctx.game.battle(p).any(|inst| {
        // is it a field Digimon at all?
        let is_digi =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon());
        if !is_digi {
            return false;
        }
        // Two reads in one sentence: §2-3-1-2 exact for the digivolution card, §2-3-1-3
        // containment for the NAME as the board reads it now.
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_1.matches(&d))
            || top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_2))
    })
}

fn on_play_place_xros_heart(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Trash candidates: every [Xros Heart] Digimon in the controller's trash (by trash index).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(xros_heart_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if cands.is_empty() || tamers.is_empty() {
        return Ok(Outcome::Nothing); // nothing to place / nowhere to place
    }
    // Dorulumon present → "up to 2" (a labeled mass pick); otherwise exactly 1.
    let (min, max, prompt): (u8, u8, &PromptRef) = if controls_dorulumon(ctx) {
        (0, 2, &UNDER_PICK_TWO)
    } else {
        // "Place 1" — mandatory single (clamped to what's available; ≥1 candidate guaranteed here).
        (1, 1, &UNDER_PICK_ONE)
    };
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((picked, tamer)) = ctx.for_ordered_placement(
        ctx.choose_cards_and_host(
            opts,
            vec![CardZone::Trash; cands.len()],
            (min.max(1), max),
            &tamers,
            min == 0,
            prompt,
            &TAMER_PICK,
        ),
        &[CardZone::Battle],
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    let trash_indices: Vec<usize> = picked
        .iter()
        .filter_map(|&pos| cands.get(pos).map(|(i, _)| *i))
        .collect();
    let ops = Simultaneous::PlaceCardsUnder {
        order: PlacementOrder::Selected,
        host: tamer,
        cards: trash_indices
            .into_iter()
            .map(|index| UnderCardPlacement::Trash {
                player: p,
                index,
                bottom: true,
            })
            .collect(),
    }
    .into_ops();
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-034",
    name: "キュートモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from Lv.2 w/[Xros Heart] in traits
        // (colour-agnostic, level 2, trait line).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FAIRY, crate::TypeTrait::XROS_HEART],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Place 1 Digimon card with [Xros Heart] in its traits from your trash under 1 of your Tamers. If you have a Digimon with [Dorulumon] in its name or with [Dorulumon] in its digivolution cards, place up to 2 Digimon cards with [Xros Heart] in their traits from your trash under 1 of your Tamers instead.",
            "【登場時】自分のトラッシュから、特徴に「クロスハート」を持つデジモンカード1枚を自分のテイマーの下に置く。名称に「ドルルモン」を含むか進化元に「ドルルモン」を持つ自分のデジモンがいるとき、代わりに自分のトラッシュから、特徴に「クロスハート」を持つデジモンカード2枚までを自分のテイマー1体の下に置く。",
            "【登場時】從我方廢卡區中，將1張擁有「Xros Heart」特徵的數碼寶貝卡放置在我方1隻馴獸師下面。場上存在我方名稱包含「多路路獸」或進化元中持有「多路路獸」的數碼寶貝時，則從我方廢卡區中，將至多2張擁有「Xros Heart」特徵的數碼寶貝卡放置在我方1隻馴獸師下面。",
            "【登场时】从我方的废弃区中，将1张拥有“Xros Heart”特征的数码宝贝卡牌置于我方驯兽师的下方。当我方的场上存在名称中包含“多鲁路兽”或进化源中持有“多鲁路兽”的数码宝贝时，则效果改为从我方的废弃区中，将最多2张拥有“Xros Heart”特征的数码宝贝卡牌置于我方1张驯兽师的下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_place_xros_heart(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Some Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        ..CardDef::EMPTY
    };
    // A [Xros Heart] Digimon in the trash (place-under candidate).
    static XH: CardDef = CardDef {
        number: "T-XH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static XH2: CardDef = CardDef {
        number: "T-XH2",
        name: "バリスタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    // A controlled Digimon with [Dorulumon] in its name → raises the cap to 2.
    static DORU: CardDef = CardDef {
        number: "T-DORU",
        name: "ドルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [On Play] base case: place exactly 1 [Xros Heart] Digimon from trash under the (sole) Tamer.
    #[test]
    fn on_play_places_one_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &XH, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-034".into()];
        g.players[0].battle.push(inst(2, "T-TAM"));
        g.players[0].trash = vec!["T-OTH".into(), "T-XH".into()]; // one [Xros Heart] candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-XH").expect("candidate");
                    e.answer_choice(Answer::Indices(vec![idx, options.len() - 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer alive");
        assert!(
            tamer.stack().iter().any(|x| x == "T-XH"),
            "[Xros Heart] Digimon placed under the Tamer"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-XH"),
            "left the trash"
        );
    }

    // [On Play] Dorulumon branch: with a controlled [Dorulumon], place UP TO 2 from trash.
    #[test]
    fn on_play_places_two_with_dorulumon() {
        let reg = Registry::new(vec![&CARD, &TAMER, &XH, &XH2, &DORU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-034".into()];
        g.players[0].battle.push(inst(2, "T-TAM"));
        g.players[0].battle.push(inst(3, "T-DORU")); // [Dorulumon] in name → cap 2
        g.players[0].trash = vec!["T-XH".into(), "T-XH2".into()]; // two candidates
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseGrouped { options, .. } => {
                    // choose BOTH [Xros Heart] candidates.
                    let idxs: Vec<usize> = (0..options.len()).collect();
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(idxs))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer alive");
        assert!(tamer.stack().iter().any(|x| x == "T-XH"), "first placed");
        assert!(
            tamer.stack().iter().any(|x| x == "T-XH2"),
            "second placed (Dorulumon cap = 2)"
        );
        assert!(c.players[0].trash.is_empty(), "both left the trash");
    }

    // No Tamer in play → the clause is skipped (no panic, no placement).
    #[test]
    fn on_play_no_tamer_skips() {
        let reg = Registry::new(vec![&CARD, &XH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-034".into()];
        g.players[0].trash = vec!["T-XH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        // ClearAgumon-less: the [Xros Heart] card stays in the trash (no Tamer to receive it).
        assert!(e.committed().players[0].trash.iter().any(|x| x == "T-XH"));
    }

    // The trait digivolve line is present (Lv.2, [Xros Heart], cost 0, colour-agnostic).
    #[test]
    fn trait_digivolve_line() {
        assert!(CARD.digivolve.iter().any(|r| {
            r.traits == ["クロスハート"] && r.level == Some(2) && r.cost == 0 && r.colors.is_empty()
        }));
    }
}
