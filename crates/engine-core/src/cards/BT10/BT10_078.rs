//! BT10-078 GulusGammamon（グルスガンマモン） — Purple Digimon, Lv.4, DP 6000, play cost 6, Champion, Virus,
//! [Dragonkin].
//! Digivolve: Purple Lv.3: cost 3.  [Special Digivolution Condition] [Digivolve] 2 from [Gammamon].
//! Effect: [All Turns] While a card with [Gammamon] in its name is in this Digimon's digivolution
//!         cards, this Digimon gains ＜Retaliation＞.
//!         [On Deletion] You may play 1 [Gammamon] from your trash suspended without paying its play
//!         cost.
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt10_078 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_078::PLAY_GAMMAMON_GATE;
use crate::decision::prompt::catalog::bt10_078::PLAY_GAMMAMON_PICK;

fn is_gammamon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_GAMMAMON.matches(&d)
}

/// `[All Turns]` ＜Retaliation＞ while a [Gammamon]-name card is among the carrier's OWN digivolution
/// cards. A `Scope::This` persistent — `self_iid` is the carrier; scan its stack below the top.
fn retaliation_while_gammamon_under_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance().is_some_and(|inst| {
        inst.under_cards(pctx.registry)
            .map(|(_, d)| d)
            .any(|d| query::NAME_CONTAINS_GAMMAMON.matches(&d))
    })
}

/// `[On Deletion]`: you may play 1 [Gammamon] from your trash SUSPENDED for free.
fn on_deletion_play_gammamon_suspended(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_gammamon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GAMMAMON_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_GAMMAMON_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.get(pos).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: true,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-078",
    name: "グルスガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 2 from [Gammamon] (bare-name, any colour/level).
        DigivolveReq {
            cost: 2,
            name_exact: Some("ガンマモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Gammamon] from your trash suspended without paying its play cost.",
                "【消滅時】自分のトラッシュから、「ガンマモン」1枚をコストを支払わずにレスト状態で登場できる。",
                "【消滅時】從我方廢卡區中，1張「伽馬獸」不需耗費消耗值即可以休息狀態登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用以休息状态登场1张“伽马兽”。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "upper-passive",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] While a card with [Gammamon] in its name is in this Digimon's digivolution cards, this Digimon gains ＜Retaliation＞. (When this Digimon is deleted in battle, delete the Digimon it battled.)",
                "【お互いのターン】このデジモンの進化元に名称に「ガンマモン」を含むカードがある間、このデジモンは≪道連れ≫（バトルでこのデジモンだけが消滅したとき、バトルした相手のデジモンを消滅させる）を得る。",
                "【雙方回合】此數碼寶貝的進化元有名稱包含「伽馬獸」的卡片時，此數碼寶貝獲得《同行》（在戰鬥中只有此數碼寶貝消滅時，也消滅對方與其戰鬥的數碼寶貝）。",
                "【双方的回合】此数码宝贝进化源中存在名称中包含“伽马兽”的卡牌期间，此数码宝贝获得《同归于尽》（当在战斗中仅有此数码宝贝被消灭时，同时消灭参与战斗的对方数码宝贝）效果。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_play_gammamon_suspended(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: retaliation_while_gammamon_under_condition,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GAMMAMON: CardDef = CardDef {
        number: "T-GAM",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns]: ＜Retaliation＞ while a [Gammamon] under-card is present; absent → no keyword.
    #[test]
    fn retaliation_while_gammamon_under() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(stack(1, &["T-GAM", "BT10-078"])); // Gammamon under
        g.players[0].battle.push(stack(2, &["T-OTH", "BT10-078"])); // no Gammamon under
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Retaliation,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "[Gammamon] under → ＜Retaliation＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Retaliation),
            "no [Gammamon] under → none"
        );
    }

    // [On Deletion]: play 1 [Gammamon] from trash SUSPENDED, free.
    #[test]
    fn on_deletion_plays_gammamon_suspended() {
        // A p1 deleter to drive the deletion through the Engine.
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GAMMAMON, &DEL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn so p1 can ActivateMain
        g.phase = Phase::Main;
        // Memory is tracked from p0's view (+ = p0's side). On p1's turn it must sit on p1's side
        // (negative); positive memory would make the turn end + flip to p0, whose unsuspend step
        // would clear the freshly-played Gammamon's suspended flag before the assert.
        g.memory = -5;
        g.next_iid = 50;
        g.players[0].battle.push(stack(1, &["BT10-078"]));
        g.players[0].trash = vec!["T-GAM".into()];
        g.players[1].battle.push(stack(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let gam = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-GAM"));
        assert!(gam.is_some(), "[Gammamon] was played from trash");
        assert!(gam.unwrap().suspended, "it entered suspended");
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-GAM"),
            "it left the trash"
        );
    }
}
