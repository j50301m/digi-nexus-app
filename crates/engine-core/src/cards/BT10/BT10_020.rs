//! BT10-020 Deckerdramon（デッカードラモン） — Blue Digimon, Lv.4, DP 5000, play cost 5, Champion, Virus, [Cyborg]/[Blue Flare].
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [On Play] ＜Draw 1＞. Then, for each Digimon your opponent has in play, ＜Draw 1＞.
//!         [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! Inherited: [All Turns] While your opponent has 2 or more Digimon in play, this Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

fn on_play_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _| {
            let n = ctx.all_digimons(Filter::opponent_digimon()).len() as u8;
            if n == 0 {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n,
            }]))
        },
    ))
}

fn inherited_opp_two_dp_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    let count = pctx
        .game
        .battle(opp)
        .filter(|i| top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .count();
    count >= 2
}

pub static CARD: CardDef = CardDef {
    number: "BT10-020",
    prints_save: true,
    name: "デッカードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::BLUE_FLARE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
        EffectText {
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
                "[On Play] ＜Draw 1＞. (Draw 1 card from your deck.) Then, for each Digimon your opponent has in play, ＜Draw 1＞.",
                "【登場時】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、相手のデジモン1体ごとに、≪1ドロー≫。",
                "【登場時】《1抽》（從我方的卡組中抽取1張卡片）。之後，對方每有1隻數碼寶貝，《1抽》。",
                "【登场时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）此后，对方的场上每存在1只数码宝贝，《抽1张卡》。",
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
                run: |ctx| on_play_draw(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_opp_two_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: 1 + opponent's 2 field Digimon = draw 3 (§4-3-1, [On Play] fires on play from
    // hand — NOT on digivolution, §8-1).
    #[test]
    fn on_play_draws_one_plus_opponent_count() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT10-020".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        // [On Play] draws 1 + 2 opp = 3 → hand has 3.
        assert_eq!(
            e.committed().players[0].hand.len(),
            3,
            "(1 + 2 opp) = 3 in hand"
        );
    }

    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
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

    // [On Deletion] ＜Save＞: when deleted, place this card under a chosen own Tamer.
    #[test]
    fn on_deletion_save_places_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT10-020"]));
        g.players[0].battle.push(inst(2, &["T-TMR"]));
        g.players[0].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer on field");
        assert_eq!(
            tamer.stack_bottom().map(String::as_str),
            Some("BT10-020"),
            "saved under the Tamer (bottom)"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT10-020"),
            "left the trash"
        );
    }

    #[test]
    fn inherited_plus_1000_while_opp_has_two() {
        let reg = Registry::new(vec![&CARD, &OPP, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        // Deckerdramon buried so the inherited box is live, under a blue Lv.3.
        g.players[0].battle.push(inst(1, &["BT10-020", "T-B3"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let reg2 = &reg;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, reg2, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, reg2, 1),
            4000,
            "B3 3000 + inherited 1000 (opp has 2)"
        );
        // Drop opponent to 1 Digimon → no bonus.
        g.players[1].battle.pop();
        crate::persistent_test_support::assert_dp_zero_boundary(&g, reg2, 1, 3000);
        assert_eq!(
            crate::effective_dp(&g, reg2, 1),
            3000,
            "no bonus when opp has only 1"
        );
    }
}
