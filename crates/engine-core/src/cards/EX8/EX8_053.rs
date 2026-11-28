//! EX8-053 BanchoGolemon（バンチョーゴーレモン） — Digimon / Black / Lv.6 / DP 11000 / play 11 / Mega / Virus /
//!   [Mineral]/[Boss].
//! Digivolve: Black Lv.5: Cost 3.
//! [Effect]
//!   ＜Blocker＞
//!   [All Turns] While your opponent has a Digimon with 13000 DP or more, this Digimon gets +5000 DP.
//!   [On Deletion] Reveal the top 3 cards of your deck. You may play 1 [Mineral] or [Rock] trait
//!     Digimon card with a play cost of 8 or less among them without paying the cost. Trash the rest.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: [Q3936] the [On Deletion] can play 1 [Mineral]-trait OR 1 [Rock]-trait Digimon, play cost ≤8.

use crate::cards::prelude::*;

/// "1 [Mineral] or [Rock] trait Digimon card with a play cost of 8 or less" (Q3936).
fn mineral_rock_digimon_le8(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && d.is_play_cost_at_most(8)
        && (crate::card_query::catalog::ex8_053::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex8_053::TRAIT_EXACT_2.matches(&d))
}

/// `[All Turns]` `Scope::This`: while the opponent has a Digimon with 13000 DP or more (CURRENT
/// DP, §2-5), +5000 DP.
fn plus5000_while_opp_has_big_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.battle(opp).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid())
            .map_or(CardNumber::ABSENT, |d| d.dp())
            .matches(|dp| dp >= 13000)
    })
}

/// `[On Deletion]`: reveal top 3, you may play 1 [Mineral]/[Rock] Digimon ≤8 free, trash the rest.
fn on_deletion_reveal_play(ctx: &Ctx) -> RunResult {
    // "You may play 1 …" — optional; "Trash the rest." routes what the play step left.
    reveal_then_play_one(
        ctx,
        3,
        RevealRest::Trash,
        false,
        mineral_rock_digimon_le8,
        |_| Ok(Outcome::Sequence(Vec::new())),
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX8-053",
    name: "バンチョーゴーレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINERAL, crate::TypeTrait::BOSS],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Reveal the top 3 cards of your deck. You may play 1 [Mineral] or [Rock] trait Digimon card with a play cost of 8 or less among them without paying the cost. Trash the rest.",
            "【消滅時】自分のデッキの上から3枚オープンする。その中の特徴に「鉱物型」/「鉱石型」を持つ登場コスト8以下のデジモンカード1枚をコストを支払わずに登場できる。残りは破棄する。",
            "【消滅時】從我方卡組最上面翻開3張卡片。其中1張擁有「礦物型」/「礦石型」特徵登場消耗值8以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。",
            "【消灭时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“矿物型”/“矿石型”特征且登场费用不高于8的数码宝贝卡牌。剩余的卡牌丢弃。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_reveal_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: plus5000_while_opp_has_big_condition,
            grants: &[Modifier::Dp(5000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A playable [Mineral] Digimon with play cost ≤8 (the On-Deletion candidate).
    static MIN8: CardDef = CardDef {
        number: "T-MIN8",
        name: "Min8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    // A non-[Mineral]/[Rock] card (never a candidate → trashed).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A 13000-DP opponent Digimon (triggers the +5000 DP persistent).
    static BIG13: CardDef = CardDef {
        number: "T-BIG13",
        name: "Big13mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A 12000-DP opponent Digimon (below threshold → no buff).
    static SMALL12: CardDef = CardDef {
        number: "T-SM12",
        name: "Small12mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter that deletes iid 1 (Cause::Effect → fires [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns]: +5000 DP while the opponent has a ≥13000-DP Digimon; nothing at 12000.
    #[test]
    fn plus5000_only_when_opp_has_13000() {
        let reg = Registry::new(vec![&CARD, &BIG13, &SMALL12]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX8-053"]));
        // Opponent has a 13000 → +5000 → 16000.
        g.players[1].battle.push(inst(10, &["T-BIG13"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 16000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            16000,
            "+5000 while opp has ≥13000"
        );
        // Swap to a 12000 → below threshold → base 11000.
        g.players[1].battle.clear();
        g.players[1].battle.push(inst(11, &["T-SM12"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 11000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000, "no buff at 12000");
    }

    // Regression: "a Digimon with 13000 DP or more" reads the opponent's CURRENT DP
    // (§2-5). A printed-12000 foe under a +1000 buff has 13000 NOW ⇒ +5000. (The printed read
    // saw 12000 and withheld it.)
    #[test]
    fn plus5000_when_opp_reaches_13000_only_by_a_buff() {
        let reg = Registry::new(vec![&CARD, &SMALL12]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX8-053"]));
        let mut foe = inst(11, &["T-SM12"]); // printed 12000
        foe.buffs_mut().push(Buff::rule(
            BuffKind::Dp(1000),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(foe);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 16000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            16000,
            "the foe has 12000 + 1000 = 13000 NOW ⇒ +5000"
        );
    }

    // [On Deletion]: BanchoGolemon deleted by an effect → reveal top 3, play the [Mineral] ≤8 free,
    // trash the rest. Revert-sensitive: without the body the [Mineral] stays in deck / doesn't enter.
    #[test]
    fn on_deletion_plays_mineral_free_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &MIN8, &PLAIN, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn so p1 activates the deleter
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-053"]));
        // Deck top-of-3: MIN8 (playable), then two PLAIN (trashed). Top = Vec tail.
        g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-MIN8".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    e.answer_choice(Answer::Indices(if options.is_empty() {
                        vec![]
                    } else {
                        vec![0]
                    }))
                }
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MIN8")),
            "the [Mineral] ≤8 was played free from the revealed top 3"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLAIN"),
            "the rest were trashed"
        );
    }
}
