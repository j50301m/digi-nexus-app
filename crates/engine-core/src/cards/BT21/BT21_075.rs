//! BT21-075 SkullGreymon（スカルグレイモン） — Purple/Red Digimon, Lv.5, DP 8000, play cost 8, Ultimate, Virus,
//! [Undead]/[ADVENTURE].
//! Digivolve: Purple/Red Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Greymon] in name or w/[ADVENTURE]
//!           trait: Cost 3
//!         [On Play] [When Digivolving] 1 of your Digimon gains ＜Raid＞ and ＜Retaliation＞ until your
//!           opponent's turn ends.
//!         [On Deletion] You may play 1 [ADVENTURE] trait card with a play cost of 4 or less from your
//!           trash without paying the cost.
//! Inherited: [On Deletion] You may play 1 [ADVENTURE] trait card with a play cost 4 or less from your
//!           trash without paying the cost.
//! Security: (none)
//!
//! - dual-colour Lv.4 cost-4 printed line → TWO single-colour OR-lines (§4-24): Purple Lv.4 / Red Lv.4,
//!   each cost 4. PLUS the `[Special Digivolution Condition]` two colour-agnostic OR-lines — "Lv.4
//!   w/[Greymon] in name" and "Lv.4 w/[ADVENTURE] trait", each cost 3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_075::GRANT_PICK;
use crate::decision::prompt::catalog::bt21_075::PLAY_GATE;

/// "[ADVENTURE] trait card with a play cost of 4 or less" (any card type).
fn adventure_le4(d: LiveCard<'_>) -> bool {
    d.is_play_cost_at_most(4) && crate::card_query::catalog::bt21_075::TRAIT_EXACT_1.matches(&d)
}

fn grant_raid_retaliation(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Raid,
            duration: dur.clone(),
        },
        Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Retaliation,
            duration: dur,
        },
    ]))
}

fn on_deletion_play_adventure(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], adventure_le4, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT21-075",
    name: "スカルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Greymon] in name: Cost 3 (any colour).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[ADVENTURE] trait: Cost 3 (any colour).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["アドベンチャー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::ADVENTURE],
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
                "[On Play] [When Digivolving] 1 of your Digimon gains ＜Raid＞ and ＜Retaliation＞ until your opponent's turn ends.",
                "【登場時】【進化時】相手のターン終了まで、自分のデジモン1体は≪突進≫と≪道連れ≫を得る。",
                "【登場時】【進化時】在對方回合結束前，我方1隻數碼寶貝獲得《突進》和《同行》。",
                "【登场时】【进化时】直到对方的回合结束为止，我方的1只数码宝贝获得《突进》和《同归于尽》效果。",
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
                "[On Deletion] You may play 1 [ADVENTURE] trait card with a play cost of 4 or less from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「アドベンチャー」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「大冒險」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“大冒险”特征且登场费用不高于4的卡牌。",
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
                "[On Deletion] You may play 1 [ADVENTURE] trait card with a play cost 4 or less from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「アドベンチャー」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「大冒險」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“大冒险”特征且登场费用不高于4的卡牌。",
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
                run: |ctx| grant_raid_retaliation(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_raid_retaliation(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_adventure(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_adventure(ctx),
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

    static ADV4: CardDef = CardDef {
        number: "T-A4",
        name: "Adv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &ADV4, &DELETER])
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.digivolve.len(), 4);
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert_eq!(CARD.digivolve[2].name, Some("グレイモン"));
        assert_eq!(CARD.digivolve[3].traits, &["アドベンチャー"]);
    }

    // [On Play]: SkullGreymon itself gains ＜Raid＞ + ＜Retaliation＞.
    #[test]
    fn on_play_grants_raid_retaliation() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT21-075".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut me = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    me = options[0];
                    e.answer_choice(Answer::Iids(vec![me]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, me, Property::Raid),
            "gained ＜Raid＞"
        );
        assert!(
            crate::has_keyword(c, &reg, me, Property::Retaliation),
            "gained ＜Retaliation＞"
        );
    }

    // [When Digivolving]: 1 of your Digimon gains ＜Raid＞ + ＜Retaliation＞ (separate effect slot from
    // [On Play]'s identical body).
    #[test]
    fn when_digivolving_grants_raid_retaliation() {
        static SRC4: CardDef = CardDef {
            number: "T-S4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT21-075".into()];
        g.players[0].deck = vec!["T-S4".into()]; // §8-1-3 digivolve draw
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
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Raid),
            "gained ＜Raid＞ on digivolve"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Retaliation),
            "gained ＜Retaliation＞ on digivolve"
        );
    }

    // inherited [On Deletion]: a buried SkullGreymon's own OnDeletion box also plays an [ADVENTURE]
    // ≤4 card from the trash when its CARRIER is deleted.
    #[test]
    fn inherited_on_deletion_plays_adventure_from_trash() {
        static CARRIER75: CardDef = CardDef {
            number: "T-CAR75",
            name: "Carrier75mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER75, &ADV4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-075", "T-CAR75"])); // SkullGreymon buried under a carrier
        g.players[0].trash = vec!["T-A4".into()];
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-A4")),
            "[ADVENTURE] played from trash when the carrier was deleted (inherited box)"
        );
    }

    // [On Deletion]: play an [ADVENTURE] ≤4 card from the trash for free.
    #[test]
    fn on_deletion_plays_adventure_from_trash() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-075"]));
        g.players[0].trash = vec!["T-A4".into()];
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-A4")),
            "[ADVENTURE] played from trash"
        );
    }
}
