//! BT11-019 Shoutmon X7（シャウトモンX7） — Red/White Digimon, Lv.6, DP 13000, play cost 14, Mega,
//!         [Composite]/[Xros Heart]/[Blue Flare], Data.
//! Digivolve: Red Lv.5: Cost 6 / Blue Lv.6: Cost 4.
//! Effect: ＜Rush＞ (This Digimon may attack the turn it was played.)
//!         ＜Material Save 4＞ (When this Digimon would be deleted, you may place 4 cards in this
//!           Digimon's DigiXros requirements from this Digimon's digivolution cards under 1 of your
//!           Tamers.)
//!         [On Play] Delete 1 of your opponent's Digimon with DP less than or equal to this Digimon's
//!           DP.
//!         [All Turns] For every 2 cards in this Digimon's digivolution cards, it gets +1000 DP.
//!         [Special Play Condition] DigiXros -2: [OmniShoutmon] × [ZeigGreymon] × [Ballistamon] ×
//!           [Dorulumon] × [Starmons] × [Sparrowmon]
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

// §16-21 activation gate. The keyword's number is part of the keyword's printed name, not a
// promise about the board: the pick that follows is locked to min(x, matching), so a stack
// holding fewer still saves what it has.
use crate::decision::prompt::catalog::bt11_019::DELETE_PICK;
use crate::decision::prompt::catalog::bt11_019::MAT_SAVE_GATE;
use crate::decision::prompt::catalog::bt11_019::MAT_SAVE_PROMPT;

fn material_save_4(ctx: &ActivationCtx) -> RunResult {
    material_save(ctx, 4, &MAT_SAVE_GATE, &MAT_SAVE_PROMPT)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "with DP less than or equal to THIS Digimon's DP" — live effective DP (incl. the [All Turns]
    // digivolution-card bonus).
    let cap = ctx.dp(&me);
    let Some(victim) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
}
pub static CARD: CardDef = CardDef {
    number: "BT11-019",
    name: "シャウトモンX7",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::White],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::COMPOSITE,
        crate::TypeTrait::XROS_HEART,
        crate::TypeTrait::BLUE_FLARE,
    ],
    properties: &[Property::Rush, Property::MaterialSave(4)],
    // DigiXros -2: six named max-1 slots.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["オメガシャウトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ジークグレイモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["バリスタモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ドルルモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スターモンズ"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スパロウモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Delete 1 of your opponent's Digimon with DP less than or equal to this Digimon's DP.",
                "【登場時】このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【登場時】消滅對方1隻DP值低於此數碼寶貝的數碼寶貝。",
                "【登场时】消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Material Save 4＞ (When this Digimon would be deleted, you may place 4 cards in this Digimon's DigiXros requirements from this Digimon's digivolution cards under 1 of your Tamers.)",
                "≪マテリアルセーブ4≫（このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカード4枚を自分のテイマー1体の下に置ける）",
                "《儲存資料4》（此數碼寶貝將消滅時，可將在此數碼寶貝的數碼合體條件中的4張進化元卡放置在我方1隻馴獸師下面）",
                "《素材保存4》（当此数码宝贝将要被消灭时，可以将此数码宝贝的数码合体条件中的4张进化源卡牌置于我方1张驯兽师的下方）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| material_save_4(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.digivolution_count(pctx.self_iid.as_ref()?)
                    .pairs()
                    .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "オメガシャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns]: +1000 DP per 2 digivolution cards. With 4 under-cards → +2000.
    #[test]
    fn per_two_digivolution_card_dp() {
        let reg = Registry::new(vec![&CARD, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // X7 over 4 under-cards → base 13000 + (4/2)*1000 = 15000.
        g.players[0]
            .battle
            .push(inst(1, &["T-U", "T-U", "T-U", "T-U", "BT11-019"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            15000,
            "13000 + 2×1000 (4 dig cards)"
        );
        // 3 under-cards → only 1 pair → +1000.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.next_iid = 30;
        g2.players[0]
            .battle
            .push(inst(1, &["T-U", "T-U", "T-U", "BT11-019"]));
        assert_eq!(
            crate::effective_dp(&g2, &reg, 1),
            14000,
            "13000 + 1×1000 (3 dig cards → 1 pair)"
        );
        // [All Turns]: also on the opponent's turn.
        g2.turn = 1;
        assert_eq!(
            crate::effective_dp(&g2, &reg, 1),
            14000,
            "[All Turns] persists on opponent's turn"
        );
    }

    // [On Play]: deletes an opponent whose DP ≤ X7's effective DP (here 13000, opponent at 13000).
    #[test]
    fn on_play_deletes_opponent_up_to_own_dp() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 14;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-019".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // DP 13000 ≤ X7's 13000 (hard play, 0 pairs)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().all(|i| i.iid != 10),
            "opponent (≤ own DP) deleted"
        );
    }

    static ZEIG19: CardDef = CardDef {
        number: "T-ZEIG19",
        name: "ジークグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static TAMER19: CardDef = CardDef {
        number: "T-TM19B",
        name: "Tamermon19B",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DELETER19: CardDef = CardDef {
        number: "T-DEL19B",
        name: "Deletermon19B",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    // <Material Save 4>: WouldBeDeletedSelf — with DigiXros materials underneath and a Tamer in
    // play, deleting this Digimon offers saving them under the Tamer.
    #[test]
    fn material_save_places_digixros_materials_under_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC5, &ZEIG19, &TAMER19, &DELETER19]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-S5", "T-ZEIG19", "BT11-019"]));
        g.players[0].battle.push(inst(2, &["T-TM19B"]));
        g.players[0].battle.push(inst(3, &["T-DEL19B"]));
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-S5")
                && tamer.stack().iter().any(|x| x == "T-ZEIG19"),
            "both DigiXros materials saved under the Tamer"
        );
    }
}
