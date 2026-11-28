//! BT21-007 Agumon（アグモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine / [Reptile].
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [On Play] You may return 1 Digimon card with the [Reptile] or [Dragonkin] trait from your
//!         trash to the hand.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_007::RETURN_GATE;
use crate::decision::prompt::catalog::bt21_007::RETURN_PICK;

fn reptile_or_dragonkin(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_007::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_007::TRAIT_EXACT_2.matches(&d))
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(reptile_or_dragonkin))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&trash_idx) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![trash_idx],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-007",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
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
            "[On Play] You may return 1 Digimon card with the [Reptile] or [Dragonkin] trait from your trash to the hand.",
            "【登場時】自分のトラッシュから、特徴に「爬虫類型」/「竜人型」を持つデジモンカード1枚を手札に戻せる。",
            "【登場時】從我方廢卡區中，可將1張擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝卡放回手牌。",
            "【登场时】可以从我方的废弃区中，将1张拥有“爬虫类型”/“龙人型”特征的数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DRAGON: CardDef = CardDef {
        number: "T-DR",
        name: "Dragonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DRAGONKIN],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_returns_dragonkin_from_trash() {
        let reg = Registry::new(vec![&CARD, &DRAGON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-007".into()];
        g.players[0].trash = vec!["T-PL".into(), "T-DR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DR"),
            "[Dragonkin] returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-DR"),
            "left the trash"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PL"),
            "the non-Reptile/Dragonkin stays"
        );
    }

    #[test]
    fn inherited_plus_2000_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-007", "T-CAR"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 2000,
            "[Your Turn] +2000"
        );
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "no buff on opponent's turn"
        );
    }
}
