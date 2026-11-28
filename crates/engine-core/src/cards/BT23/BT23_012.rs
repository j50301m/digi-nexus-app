//! BT23-012 Garudamon（ガルダモン） — Digimon / Red / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Birdkin]/[CS].
//! Digivolve: Red Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your Digimon gains ＜Raid＞ for the turn.
//!   [On Deletion] You may play 1 level 4 or lower Digimon card with the [CS] trait or [Avian],
//!     [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits from
//!     your hand without paying the cost.
//! [Inherited]
//!   [On Deletion] You may play 1 level 4 or lower Digimon card with the [CS] trait or [Avian],
//!     [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits from
//!     your hand without paying the cost.
//! [Security] (none)
//! Q&A: Q5220/Q5221 — the playable pool is "1 level 4 or lower Digimon card with [Avian], [Bird],
//!   [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits OR 1 level 4 or
//!   lower Digimon card with the [CS] trait" (same pool for the printed and the inherited box).
//!
//! - digivolve: printed Red Lv.4 cost-3 line PLUS the special colourless "Lv.4 w/[CS] trait" cost-3
//!   line.
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (same body): a MANDATORY pick of 1 of your
//!   Digimon → `Op::GrantKeyword { Raid, ThisTurn }`.
//! - effect[2] printed `[On Deletion]` (Top) + effect[3] inherited `[On Deletion]` (Inherited), SAME
//!   text (a single instance is either top or buried, so no double-fire):
//!   `common::play_one_card_from_zones_gated` from hand, pred = 「Lv.4以下の、特徴に「鳥」/「獣」を
//!   含むか特徴に「CS」を持つデジモンカード」. 水棲哺乳類型 contains neither fragment, which is what
//!   the English "other than [Sea Animal]" spells out (Q5220/Q5221).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_012::PLAY_GATE;
use crate::decision::prompt::catalog::bt23_012::RAID_PICK;

/// Q5220/Q5221 pool: 「Lv.4以下の、特徴に「鳥」/「獣」を含むか特徴に「CS」を持つデジモンカード」.
fn playable_on_deletion(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt23_012::TRAIT_CONTAINS_1.matches(&d)
            || crate::card_query::catalog::bt23_012::TRAIT_CONTAINS_2.matches(&d)
            || crate::card_query::catalog::bt23_012::TRAIT_EXACT_1.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: 1 of your Digimon gains ＜Raid＞ for the turn (mandatory pick —
/// this Garudamon itself is always a legal target).
fn grant_raid(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &RAID_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Raid,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[On Deletion]` (printed AND inherited, same text): you may play 1 eligible Lv.≤4 Digimon from
/// your hand for free.
fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], playable_on_deletion, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT23-012",
    name: "ガルダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BIRDKIN, crate::TypeTrait::CS],
    effect_texts: &[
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
                "[On Play] [When Digivolving] 1 of your Digimon gains ＜Raid＞ for the turn.",
                "【登場時】【進化時】ターン終了まで、自分のデジモン1体は≪突進≫を得る。",
                "【登場時】【進化時】在回合結束前，我方1隻數碼寶貝獲得《突進》。",
                "【登场时】【进化时】直到回合结束为止，我方的1只数码宝贝获得《突进》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower Digimon card with the [CS] trait or [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits from your hand without paying the cost.",
                "【消滅時】自分の手札から、Lv.4以下の、特徴に「鳥」/「獣」を含むか特徴に「CS」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張Lv.4以下、含有「鳥」/「獸」特徵或擁有「CS」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张等级不高于Lv.4，且特征中包含“鸟”/“兽”或拥有“CS”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower Digimon card with the [CS] trait or [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits from your hand without paying the cost.",
                "【消滅時】自分の手札から、Lv.4以下の、特徴に「鳥」/「獣」を含むか特徴に「CS」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張Lv.4以下、含有「鳥」/「獸」特徵或擁有「CS」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张等级不高于Lv.4，且特征中包含“鸟”/“兽”或拥有“CS”特征的数码宝贝卡牌。",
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
                run: |ctx| grant_raid(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_raid(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIRD4: CardDef = CardDef {
        number: "T-BIRD",
        name: "Birdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BIRD],
        ..CardDef::EMPTY
    };
    // A [Sea Animal]-only Digimon — excluded ("other than [Sea Animal]", exact trait equality).
    static SEA3: CardDef = CardDef {
        number: "T-SEA",
        name: "Seamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    static CS3: CardDef = CardDef {
        number: "T-CS3",
        name: "Csmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static BEAST5: CardDef = CardDef {
        number: "T-BST5",
        name: "Beast5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q5220/Q5221: CS ≤Lv.4 in / family-trait ≤Lv.4 in / Sea-Animal-only out / Lv.5 out.
    #[test]
    fn on_deletion_pool_pred() {
        assert!(
            playable_on_deletion(LiveCard::loose(&BIRD4)),
            "[Bird] Lv.4 eligible"
        );
        assert!(
            playable_on_deletion(LiveCard::loose(&CS3)),
            "[CS] Lv.3 eligible"
        );
        assert!(
            !playable_on_deletion(LiveCard::loose(&SEA3)),
            "[Sea Animal] does NOT satisfy [Animal]/[Beast]"
        );
        assert!(
            !playable_on_deletion(LiveCard::loose(&BEAST5)),
            "Lv.5 is over the level cap"
        );
    }

    // [On Play]: the picked Digimon gains ＜Raid＞ for the turn.
    #[test]
    fn on_play_grants_raid() {
        let reg = Registry::new(vec![&CARD, &BIRD4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BIRD"]));
        g.players[0].hand = vec!["BT23-012".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&1), "your own Digimon are legal targets");
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let reg2 = Registry::new(vec![&CARD, &BIRD4]);
        assert!(
            crate::has_keyword(c, &reg2, 1, Property::Raid),
            "the picked Digimon gained ＜Raid＞ for the turn"
        );
    }

    // [When Digivolving]: the identical ＜Raid＞ grant, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_grants_raid() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT23-012".into()];
        g.players[0].deck = vec!["T-SRC4".into(); 3]; // §8-1-3 digivolve draw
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Raid),
            "digivolving granted ＜Raid＞"
        );
    }

    // Inherited [On Deletion]: the buried carrier is deleted → play an eligible Lv.≤4 from hand free.
    #[test]
    fn inherited_on_deletion_plays_eligible_from_hand() {
        let reg = Registry::new(vec![&CARD, &BIRD4, &SEA3, &BEAST5, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-012", "T-BST5"])); // Garudamon buried under BEAST5
        g.players[0].hand = vec!["T-SEA".into(), "T-BIRD".into()];
        g.players[1].battle.push(inst(10, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier (Garudamon buried inside) was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BIRD")),
            "the [Bird] Lv.4 was played from hand for free"
        );
    }

    // Printed [On Deletion]: Garudamon (top) is deleted → play an eligible Lv.≤4 from hand for free;
    // the [Sea Animal]-only card is never offered.
    #[test]
    fn on_deletion_plays_eligible_from_hand() {
        let reg = Registry::new(vec![&CARD, &BIRD4, &SEA3, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-012"]));
        g.players[0].hand = vec!["T-SEA".into(), "T-BIRD".into()];
        g.players[1].battle.push(inst(10, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options.len(),
                        1,
                        "only the [Bird] Lv.4 offered (Sea Animal excluded)"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Garudamon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BIRD")),
            "the [Bird] Lv.4 was played from hand for free"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SEA".to_string()),
            "the Sea Animal card stayed in hand"
        );
    }
}
